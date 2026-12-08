//! Separate bounded diagnostic mesh timestamp storage. No host submission policy.
//! This module does not own list scheduling or wait behavior.
use super::{Host, HostList};
use std::sync::{Arc, Mutex};
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;



#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work { Direct([u32;3]), IndirectUpper(u32) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ticket { slot: usize, generation: u64 }

#[derive(Clone, Copy, Debug)]
struct Lease {
    generation: u64, work: Work, fence: Option<u64>,
    submissions: u32, released: bool, resolved: bool,
}
#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    direct_groups: u64, indirect_upper: u64, ticks: u64, samples: u64,
    saturated: u64, abandoned: u64, replayed: u64, lost: u64,
}
struct Pool {
    slots: Vec<Option<Lease>>, free: Vec<usize>, generation: u64,
    poisoned: bool, counts: Counts,
}
impl Pool {
    fn new(capacity: usize) -> Self {
        Self { slots: vec![None;capacity], free:(0..capacity).rev().collect(),
            generation:0, poisoned:false,counts:Counts::default() }
    }
    fn record(&mut self, work: Work) -> Option<Ticket> {
        if self.poisoned {return None;}
        let Some(slot)=self.free.pop() else {self.counts.saturated+=1;return None;};
        let Some(generation)=self.generation.checked_add(1) else {
            self.free.push(slot);self.poisoned=true;return None;
        };
        self.generation=generation;
        self.slots[slot]=Some(Lease{generation,work,fence:None,submissions:0,released:false,resolved:false});
        Some(Ticket{slot,generation})
    }
    fn get(&mut self,t:Ticket)->Option<&mut Lease>{
        self.slots.get_mut(t.slot)?.as_mut().filter(|l|l.generation==t.generation)
    }
    // caller records the actual target fence for every occurrence before the queue executes it
    fn submit(&mut self,t:Ticket,fence:u64)->bool {
        if self.poisoned || fence==0 || fence==u64::MAX{return false;}
        let Some(l)=self.get(t) else{return false;};
        if l.released || l.fence.is_some_and(|old|fence<old){return false;}
        l.fence=Some(fence);
        l.submissions=l.submissions.saturating_add(1);
        if l.submissions>1 {self.counts.replayed+=1;}
        true
    }
    fn release(&mut self,t:Ticket)->bool{
        let Some(l)=self.get(t) else{return false;};
        if l.released{return false;}
        l.released=true;
        if l.fence.is_none(){
            self.counts.abandoned+=1;
            self.slots[t.slot]=None;self.free.push(t.slot);
        }
        true
    }
    // completed must be GetCompletedValue, not frame age or a reset notification
    fn collect(&mut self, completed:u64, frequency:u64,mut read:impl FnMut(usize)->(u64,u64)){
        if completed==u64::MAX {self.poisoned=true;}
        if self.poisoned{return;}
        for (i,s) in self.slots.iter_mut().enumerate(){
            let Some(l)=s.as_mut() else {continue;};
            if !l.fence.is_some_and(|f| f<=completed){continue;}
            if !l.resolved{
                l.resolved=true;
                if l.submissions!=1 || frequency==0{
                    self.counts.lost+=1;
                }else{
                    let(a,b)=read(i);
                    if let Some(ticks)=b.checked_sub(a){
                        self.counts.samples+=1;
                        self.counts.ticks=self.counts.ticks.saturating_add(ticks);
                        match l.work{
                            Work::Direct(d)=> self.counts.direct_groups=self.counts.direct_groups.saturating_add(d.into_iter().fold(1u64,|a,n|a.saturating_mul(u64::from(n)))),
                            Work::IndirectUpper(n)=> self.counts.indirect_upper=self.counts.indirect_upper.saturating_add(u64::from(n)),
                        }
                    }else{self.counts.lost+=1;}
                }
            }
            if l.released{*s=None;self.free.push(i);}
        }
    }
}

const CAPACITY: usize = 8192;

pub(super) struct MeshTimestampPool {
    heap: ID3D12QueryHeap,
    back: ID3D12Resource,
    state: Mutex<Pool>,
}

/// A recording-local lease. The submit owner must note every occurrence
/// before execution; dropping it is not proof that the GPU has completed.
pub(super) struct MeshTimestamp {
    pool: Arc<MeshTimestampPool>,
    ticket: Ticket,
    ended: bool,
}

impl MeshTimestampPool {
    pub(super) fn new(host: &Host) -> windows::core::Result<Arc<Self>> {
        let mut heap: Option<ID3D12QueryHeap> = None;
        unsafe { host.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {
            Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: (CAPACITY*2) as u32, NodeMask: 0,
        }, &mut heap)?; }
        let heap=heap.ok_or_else(windows::core::Error::empty)?;
        let back=host.read_back_buffer((CAPACITY*16) as u64).ok_or_else(windows::core::Error::empty)?;
        Ok(Arc::new(Self {heap,back,state:Mutex::new(Pool::new(CAPACITY))}))
    }

    pub(super) fn begin(self:&Arc<Self>, list:&HostList, groups:Option<[u32;3]>, indirect_upper:u32) -> Option<MeshTimestamp> {
        let work=groups.map_or(Work::IndirectUpper(indirect_upper),Work::Direct);
        let ticket=self.state.lock().unwrap_or_else(|e|e.into_inner()).record(work)?;
        unsafe { list.list.EndQuery(&self.heap,D3D12_QUERY_TYPE_TIMESTAMP,(ticket.slot*2) as u32); }
        Some(MeshTimestamp {pool:self.clone(),ticket,ended:false})
    }

    /// The caller supplies the real queue fence completion, not a notification.
    pub(super) fn collect(&self, completed:u64, frequency:u64) -> windows::core::Result<()> {
        let mut state=self.state.lock().unwrap_or_else(|e|e.into_inner());
        if completed==u64::MAX {
            state.poisoned=true;
            return Ok(());
        }
        if state.poisoned {return Ok(());}
        let mut ptr=std::ptr::null_mut();
        unsafe {self.back.Map(0,None,Some(&mut ptr))?;}
        assert!(!ptr.is_null());
        // note_submit/collect are serialized. Read only a slot whose latest
        // submitted fence has completed, never the entire mapped allocation.
        state.collect(completed,frequency,|slot| unsafe {
            let at=ptr.cast::<u64>().add(slot*2);
            (std::ptr::read_volatile(at),std::ptr::read_volatile(at.add(1)))
        });
        unsafe {self.back.Unmap(0,None);}
        Ok(())
    }
}

impl MeshTimestamp {
    pub(super) fn end(&mut self,list:&HostList) {
        assert!(!self.ended);
        let at=(self.ticket.slot*2) as u32;
        unsafe {
            list.list.EndQuery(&self.pool.heap,D3D12_QUERY_TYPE_TIMESTAMP,at+1);
            list.list.ResolveQueryData(&self.pool.heap,D3D12_QUERY_TYPE_TIMESTAMP,at,2,&self.pool.back,u64::from(at)*8);
        }
        self.ended=true;
    }

    /// Must be called under the existing host submission lock BEFORE the
    /// queue executes the command-list occurrence, even for replay.
    pub(super) fn note_submit(&self,target:u64)->bool {
        self.ended && self.pool.state.lock().unwrap_or_else(|e|e.into_inner()).submit(self.ticket,target)
    }
}

impl Drop for MeshTimestamp {
    fn drop(&mut self) {
        self.pool.state.lock().unwrap_or_else(|e|e.into_inner()).release(self.ticket);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};

    #[test]
    #[ignore = "explicit D3D12 timestamp oracle"]
    fn b9_mesh_query_pool_actual_fence() {
        let host=crate::host::host().expect("WARP host");
        let pool=MeshTimestampPool::new(host).unwrap();
        let queue:ID3D12CommandQueue=unsafe {host.device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type:D3D12_COMMAND_LIST_TYPE_DIRECT,..Default::default()
        })}.unwrap();
        let fence:ID3D12Fence=unsafe {host.device.CreateFence(0,D3D12_FENCE_FLAG_NONE)}.unwrap();
        let frequency=unsafe {queue.GetTimestampFrequency().unwrap()};
        let event=unsafe {CreateEventW(None,false,false,None)}.unwrap();
        let (upload,ptr)=host.upload_buffer(1<<20).unwrap();
        unsafe {std::ptr::write_bytes(ptr,0x39,1<<20);}
        let dest=host.read_back_buffer(1<<20).unwrap();
        let record=|groups,upper| {
            let list=host.new_list().unwrap();
            let mut stamp=pool.begin(&list,groups,upper).unwrap();
            unsafe {list.list.CopyBufferRegion(&dest,0,&upload,0,1<<20);}
            stamp.end(&list);
            unsafe {list.list.Close().unwrap();}
            (list,stamp)
        };
        let submit=|list:&HostList,stamp:&MeshTimestamp,target:u64| {
            assert!(stamp.note_submit(target));
            unsafe {
                let cmd:ID3D12CommandList=list.list.cast().unwrap();
                queue.ExecuteCommandLists(&[Some(cmd)]);
                queue.Signal(&fence,target).unwrap();
            }
        };
        let wait=|target:u64| unsafe {
            fence.SetEventOnCompletion(target,event).unwrap();
            assert_eq!(WaitForSingleObject(event,INFINITE).0,0);
            let completed=fence.GetCompletedValue();
            assert!(completed>=target && completed!=u64::MAX);
            completed
        };
        // Abandonment frees a recording never submitted.
        let (abandoned,stamp)=record(Some([1,1,1]),0);
        let abandoned_ticket=stamp.ticket;
        drop(abandoned);drop(stamp);
        let (list,stamp)=record(Some([2,3,4]),0);
        assert_eq!(abandoned_ticket.slot,stamp.ticket.slot);
        assert_ne!(abandoned_ticket.generation,stamp.ticket.generation);
        // Hold the GPU on an independent fence so completion cannot race the
        // early-release oracle. This is diagnostic test-only, not host policy.
        let block:ID3D12Fence=unsafe {host.device.CreateFence(0,D3D12_FENCE_FLAG_NONE)}.unwrap();
        unsafe {queue.Wait(&block,1).unwrap();}
        let ticket=stamp.ticket;
        submit(&list,&stamp,1);
        drop(stamp);
        let completed=unsafe{fence.GetCompletedValue()};
        assert_eq!(completed,0);
        pool.collect(completed,frequency).unwrap();
        assert!(pool.state.lock().unwrap().slots[ticket.slot].is_some());
        unsafe {block.Signal(1).unwrap();}
        pool.collect(wait(1),frequency).unwrap();
        {
            let s=pool.state.lock().unwrap();
            assert!(s.slots[ticket.slot].is_none());
            assert_eq!(s.counts.samples,1);
            assert_eq!(s.counts.direct_groups,24);
            assert!(s.counts.ticks>0);
        }
        // Replaying the same recorded query addresses before a collection
        // cannot be attributed to both occurrences: retain until last fence.
        let (replay,stamp)=record(None,17);
        let ticket=stamp.ticket;
        submit(&replay,&stamp,2);
        // D3D12 command-list resubmission itself requires completed execution.
        wait(2);
        submit(&replay,&stamp,3);
        drop(stamp);
        pool.collect(1,frequency).unwrap();
        assert!(pool.state.lock().unwrap().slots[ticket.slot].is_some());
        pool.collect(wait(3),frequency).unwrap();
        {
            let s=pool.state.lock().unwrap();
            assert_eq!(s.counts.samples,1);
            assert_eq!(s.counts.replayed,1);
            assert_eq!(s.counts.lost,1);
            assert_eq!(s.counts.indirect_upper,0);
            assert_eq!(s.free.len(),CAPACITY);
            println!("B9_MESH_NATIVE_QUERY_EXACT capacity={CAPACITY} samples={} ticks={} replayed={} lost={} frequency={frequency}",s.counts.samples,s.counts.ticks,s.counts.replayed,s.counts.lost);
        }
        unsafe {CloseHandle(event).unwrap();}
    }
}
