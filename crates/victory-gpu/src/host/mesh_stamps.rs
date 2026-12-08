//! Separate bounded diagnostic mesh timestamp storage. No host submission policy.
//! This module does not own list scheduling or wait behavior.
use super::{Host, HostList};
use std::sync::{Arc, Mutex, OnceLock};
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
pub(crate) struct MeshTimestamp {
    pool: Arc<MeshTimestampPool>,
    ticket: Ticket,
    ended: bool,
}

static ACTIVE: OnceLock<Option<Arc<MeshTimestampPool>>> = OnceLock::new();

pub(super) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_MESH_TIMESTAMPS"))
}

pub(super) fn begin(list: &HostList, groups: Option<[u32;3]>, indirect_upper: u32) -> Option<MeshTimestamp> {
    if !enabled() { return None; }
    ACTIVE.get_or_init(|| super::host().and_then(|host| MeshTimestampPool::new(host).ok()))
        .as_ref()?.begin(list, groups, indirect_upper)
}

pub(super) fn poison() {
    if let Some(Some(pool))=ACTIVE.get() {
        pool.state.lock().unwrap_or_else(|e|e.into_inner()).poisoned=true;
    }
}

pub(super) fn collect_host(host: &Host) {
    if !enabled() { return; }
    let Some(Some(pool))=ACTIVE.get() else { return; };
    let completed=unsafe {host.fence.GetCompletedValue()};
    if completed==u64::MAX { poison(); return; }
    let frequency=unsafe {host.queue.GetTimestampFrequency()}.unwrap_or(0);
    if let Err(e)=pool.collect(completed,frequency) {
        tracing::warn!(error=%e,"mesh timestamp readback unavailable");
    }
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
        if !state.slots.iter().flatten().any(|l|l.fence.is_some_and(|f| f<=completed) && (!l.resolved || l.released)) {return Ok(());}
        let before=(state.counts.samples,state.counts.lost);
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
        if before!=(state.counts.samples,state.counts.lost) {
            tracing::info!(frequency, completed, samples=state.counts.samples,
                ticks=state.counts.ticks, direct_groups=state.counts.direct_groups,
                indirect_upper=state.counts.indirect_upper, replayed=state.counts.replayed,
                lost=state.counts.lost, saturated=state.counts.saturated,
                abandoned=state.counts.abandoned, "mesh timestamp cumulative totals");
        }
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
        let mut state=self.pool.state.lock().unwrap_or_else(|e|e.into_inner());
        let ok=self.ended && state.submit(self.ticket,target);
        if !ok {state.poisoned=true;}
        ok
    }
}

impl Drop for MeshTimestamp {
    fn drop(&mut self) {
        let mut state=self.pool.state.lock().unwrap_or_else(|e|e.into_inner());
        if !self.ended {state.poisoned=true;}
        state.release(self.ticket);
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

    #[test]
    #[ignore = "explicit production submit-hook and replay oracle"]
    fn b9_mesh_host_occurrence_hooks() {
        assert!(enabled(),"enable mesh diagnostics before process start");
        let host=crate::host::host().expect("native host");
        let record=|| {
            let list=host.new_list().unwrap();
            let stamp=list.mesh_begin(Some([2,3,4]),0);
            assert!(stamp.is_some());
            list.mesh_end(stamp);
            list.close();
            list
        };
        let pool=|| ACTIVE.get().unwrap().as_ref().unwrap();
        let same=record();
        // One queue signal target, two recorded occurrences: ambiguous samples are lost.
        host.execute(&[&same,&same]);
        {
            let s=pool().state.lock().unwrap();
            assert_eq!(s.counts.samples,0);
            assert_eq!(s.counts.replayed,1);
            assert_eq!(s.counts.lost,1);
            assert_eq!(s.free.len(),CAPACITY-1);
        }
        same.reset();
        collect_host(host);
        assert_eq!(pool().state.lock().unwrap().free.len(),CAPACITY);
        let one=record();
        host.execute(&[&one]);
        {
            let s=pool().state.lock().unwrap();
            assert_eq!(s.counts.samples,1);
            assert_eq!(s.counts.direct_groups,24);
        }
        // Replay after collection: never double-count the already attributed sample.
        host.execute(&[&one]);
        one.reset();
        collect_host(host);
        {
            let s=pool().state.lock().unwrap();
            assert_eq!(s.counts.samples,1);
            assert_eq!(s.counts.replayed,2);
            assert_eq!(s.counts.lost,1);
            assert_eq!(s.free.len(),CAPACITY);
            assert!(!s.poisoned);
        }
        // A bad occurrence registration quarantines the independent test pool.
        let other=MeshTimestampPool::new(host).unwrap();
        let abandoned=host.new_list().unwrap();
        let mut stamp=other.begin(&abandoned,None,1).unwrap();
        stamp.end(&abandoned);
        assert!(!stamp.note_submit(0));
        drop(stamp);
        other.collect(u64::MAX,0).unwrap();
        assert!(other.state.lock().unwrap().poisoned);
        assert!(other.begin(&abandoned,None,1).is_none());
        abandoned.close();
        abandoned.reset();
        println!("B9_MESH_HOST_HOOKS_EXACT same_target=2 replay_after_collection=1 quarantine=1");
    }

    #[test]
    #[ignore = "explicit combined recovered synchronous fence and mesh occurrence oracle"]
    fn b9_mesh_recovered_fence_hooks() {
        assert!(enabled());
        let host=crate::host::host().expect("native host");
        let list=host.new_list().unwrap();
        let stamp=list.mesh_begin(Some([2,3,4]),0);
        assert!(stamp.is_some());
        list.mesh_end(stamp);
        list.close();
        super::super::dr20_fence_oracle::arm_mesh_recovery(host);
        host.execute(&[&list]);
        super::super::dr20_fence_oracle::verify_mesh_recovery();
        let pool=ACTIVE.get().unwrap().as_ref().unwrap();
        {
            let state=pool.state.lock().unwrap();
            assert_eq!(state.counts.samples,1);
            assert_eq!(state.counts.direct_groups,24);
            assert_eq!(state.counts.lost,0);
            assert!(!state.poisoned);
        }
        list.reset();
        collect_host(host);
        assert_eq!(pool.state.lock().unwrap().free.len(),CAPACITY);
        println!("B9_MESH_RECOVERED_FENCE_EXACT groups=24 samples=1 released=1");
    }

    #[test]
    #[ignore = "explicit disabled diagnostic path"]
    fn b9_mesh_host_disabled_hooks() {
        assert!(!enabled());
        let host=crate::host::host().expect("native host");
        let list=host.new_list().unwrap();
        let start=std::time::Instant::now();
        for _ in 0..4096 {
            let stamp=list.mesh_begin(Some([1,1,1]),0);
            assert!(stamp.is_none());
            list.mesh_end(stamp);
        }
        list.close();
        host.execute(&[&list]);
        list.reset();
        assert!(ACTIVE.get().is_none(),"disabled path must not initialize query storage");
        println!("B9_MESH_DISABLED_EXACT attempts=4096 elapsed_ns={}",start.elapsed().as_nanos());
    }

    #[test]
    #[ignore = "explicit native direct and indirect mesh timestamp oracle"]
    fn b9_mesh_query_actual_dispatches() {
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM,DXGI_SAMPLE_DESC};
        let host=crate::host::host().expect("native host");
        let (root,pso)=crate::pipeline::host::b9_mesh_query_fixture();
        let pool=MeshTimestampPool::new(host).unwrap();
        let queue:ID3D12CommandQueue=unsafe {host.device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type:D3D12_COMMAND_LIST_TYPE_DIRECT,..Default::default()
        })}.unwrap();
        let fence:ID3D12Fence=unsafe {host.device.CreateFence(0,D3D12_FENCE_FLAG_NONE)}.unwrap();
        let hz=unsafe {queue.GetTimestampFrequency().unwrap()};
        assert!(hz>0);
        let event=unsafe {CreateEventW(None,false,false,None)}.unwrap();
        let arg=D3D12_INDIRECT_ARGUMENT_DESC {Type:D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_MESH,..Default::default()};
        let mut sig:Option<ID3D12CommandSignature>=None;
        unsafe {host.device.CreateCommandSignature(&D3D12_COMMAND_SIGNATURE_DESC {
            ByteStride:12,NumArgumentDescs:1,pArgumentDescs:&arg,NodeMask:0,
        },None::<&ID3D12RootSignature>,&mut sig).unwrap();}
        let sig=sig.unwrap();
        let (args,ptr)=host.upload_buffer(24).unwrap();
        let (count,count_ptr)=host.upload_buffer(4).unwrap();
        unsafe {
            std::ptr::copy_nonoverlapping([1u32,1,1,1,1,1].as_ptr(),ptr.cast::<u32>(),6);
            count_ptr.cast::<u32>().write(1);
        }
        let mut tex:Option<ID3D12Resource>=None;
        unsafe {host.device.CreateCommittedResource(&D3D12_HEAP_PROPERTIES {
            Type:D3D12_HEAP_TYPE_DEFAULT,..Default::default()
        },D3D12_HEAP_FLAG_NONE,&D3D12_RESOURCE_DESC {
            Dimension:D3D12_RESOURCE_DIMENSION_TEXTURE2D,Width:4,Height:4,DepthOrArraySize:1,MipLevels:1,
            Format:DXGI_FORMAT_R8G8B8A8_UNORM,SampleDesc:DXGI_SAMPLE_DESC{Count:1,Quality:0},
            Flags:D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,..Default::default()
        },D3D12_RESOURCE_STATE_RENDER_TARGET,None,&mut tex).unwrap();}
        let tex=tex.unwrap();
        let rb=host.read_back_buffer(1024).unwrap();
        for indirect in [false,true] {
            let list=host.new_list().unwrap();
            let rtv=host.rtv(Some(&tex),None);
            let l6=list.list.cast::<ID3D12GraphicsCommandList6>().unwrap();
            unsafe {
                l6.ClearRenderTargetView(rtv,&[0.0;4],None);
                l6.OMSetRenderTargets(1,Some(&rtv),false,None);
                l6.RSSetViewports(&[D3D12_VIEWPORT{TopLeftX:0.0,TopLeftY:0.0,Width:4.0,Height:4.0,MinDepth:0.0,MaxDepth:1.0}]);
                l6.RSSetScissorRects(&[windows::Win32::Foundation::RECT{left:0,top:0,right:4,bottom:4}]);
                l6.SetGraphicsRootSignature(&root);
                l6.SetPipelineState(&pso);
            }
            let mut stamp=pool.begin(&list,(!indirect).then_some([1,1,1]),if indirect {2} else {0}).unwrap();
            unsafe {
                if indirect {l6.ExecuteIndirect(&sig,2,&args,0,Some(&count),0);}
                else {l6.DispatchMesh(1,1,1);}
            }
            stamp.end(&list);
            unsafe {
                l6.ResourceBarrier(&[crate::host::transition(&tex,D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_COPY_SOURCE)]);
                let src=D3D12_TEXTURE_COPY_LOCATION{
                    pResource:std::mem::transmute_copy(&tex),Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:0}
                };
                let dst=D3D12_TEXTURE_COPY_LOCATION{
                    pResource:std::mem::transmute_copy(&rb),Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:D3D12_PLACED_SUBRESOURCE_FOOTPRINT{
                        Offset:0,Footprint:D3D12_SUBRESOURCE_FOOTPRINT{Format:DXGI_FORMAT_R8G8B8A8_UNORM,Width:4,Height:4,Depth:1,RowPitch:256}
                    }}
                };
                l6.CopyTextureRegion(&dst,0,0,0,&src,None);
                l6.ResourceBarrier(&[crate::host::transition(&tex,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_RENDER_TARGET)]);
                l6.Close().unwrap();
                let target=1+u64::from(indirect);
                assert!(stamp.note_submit(target));
                let cmd:ID3D12CommandList=l6.cast().unwrap();
                queue.ExecuteCommandLists(&[Some(cmd)]);
                queue.Signal(&fence,target).unwrap();
                fence.SetEventOnCompletion(target,event).unwrap();
                assert_eq!(WaitForSingleObject(event,INFINITE).0,0);
                assert!(fence.GetCompletedValue()>=target && fence.GetCompletedValue()!=u64::MAX);
                drop(stamp);
                pool.collect(fence.GetCompletedValue(),hz).unwrap();
                host.device.GetDeviceRemovedReason().unwrap();
                let mut ptr=std::ptr::null_mut();
                rb.Map(0,None,Some(&mut ptr)).unwrap();
                for y in 0..4 {
                    assert_eq!(std::slice::from_raw_parts(ptr.cast::<u8>().add(y*256),16), &[255u8;16]);
                }
                rb.Unmap(0,None);
            }
        }
        let s=pool.state.lock().unwrap();
        assert_eq!(s.counts.samples,2);
        assert_eq!(s.counts.direct_groups,1);
        assert_eq!(s.counts.indirect_upper,2);
        assert_eq!(s.counts.lost,0);
        assert_eq!(s.free.len(),CAPACITY);
        assert!(s.counts.ticks>0);
        println!("B9_MESH_DISPATCH_EXACT samples=2 direct_groups=1 indirect_upper=2 pixels=32 ticks={} frequency={hz}",s.counts.ticks);
        unsafe {CloseHandle(event).unwrap();}
    }

    #[test]
    #[ignore = "explicit native mesh dispatch with production submission hooks"]
    fn b9_mesh_production_hook_dispatches() {
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM,DXGI_SAMPLE_DESC};
        let host=crate::host::host().expect("native host");
        let (root,pso)=crate::pipeline::host::b9_mesh_query_fixture();
        assert!(enabled());
        let hz=unsafe {host.queue.GetTimestampFrequency().unwrap()};
        assert!(hz>0);
        let arg=D3D12_INDIRECT_ARGUMENT_DESC {Type:D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_MESH,..Default::default()};
        let mut sig:Option<ID3D12CommandSignature>=None;
        unsafe {host.device.CreateCommandSignature(&D3D12_COMMAND_SIGNATURE_DESC {
            ByteStride:12,NumArgumentDescs:1,pArgumentDescs:&arg,NodeMask:0,
        },None::<&ID3D12RootSignature>,&mut sig).unwrap();}
        let sig=sig.unwrap();
        let (args,ptr)=host.upload_buffer(24).unwrap();
        let (count,count_ptr)=host.upload_buffer(4).unwrap();
        unsafe {
            std::ptr::copy_nonoverlapping([1u32,1,1,1,1,1].as_ptr(),ptr.cast::<u32>(),6);
            count_ptr.cast::<u32>().write(1);
        }
        let mut tex:Option<ID3D12Resource>=None;
        unsafe {host.device.CreateCommittedResource(&D3D12_HEAP_PROPERTIES {
            Type:D3D12_HEAP_TYPE_DEFAULT,..Default::default()
        },D3D12_HEAP_FLAG_NONE,&D3D12_RESOURCE_DESC {
            Dimension:D3D12_RESOURCE_DIMENSION_TEXTURE2D,Width:4,Height:4,DepthOrArraySize:1,MipLevels:1,
            Format:DXGI_FORMAT_R8G8B8A8_UNORM,SampleDesc:DXGI_SAMPLE_DESC{Count:1,Quality:0},
            Flags:D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,..Default::default()
        },D3D12_RESOURCE_STATE_RENDER_TARGET,None,&mut tex).unwrap();}
        let tex=tex.unwrap();
        let rb=host.read_back_buffer(1024).unwrap();
        for indirect in [false,true] {
            let list=host.new_list().unwrap();
            let rtv=host.rtv(Some(&tex),None);
            let l6=list.list.cast::<ID3D12GraphicsCommandList6>().unwrap();
            unsafe {
                l6.ClearRenderTargetView(rtv,&[0.0;4],None);
                l6.OMSetRenderTargets(1,Some(&rtv),false,None);
                l6.RSSetViewports(&[D3D12_VIEWPORT{TopLeftX:0.0,TopLeftY:0.0,Width:4.0,Height:4.0,MinDepth:0.0,MaxDepth:1.0}]);
                l6.RSSetScissorRects(&[windows::Win32::Foundation::RECT{left:0,top:0,right:4,bottom:4}]);
                l6.SetGraphicsRootSignature(&root);
                l6.SetPipelineState(&pso);
            }
            let stamp=list.mesh_begin((!indirect).then_some([1,1,1]),if indirect {2} else {0});
            assert!(stamp.is_some());
            unsafe {
                if indirect {l6.ExecuteIndirect(&sig,2,&args,0,Some(&count),0);}
                else {l6.DispatchMesh(1,1,1);}
            }
            list.mesh_end(stamp);
            unsafe {
                l6.ResourceBarrier(&[crate::host::transition(&tex,D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_COPY_SOURCE)]);
                let src=D3D12_TEXTURE_COPY_LOCATION{
                    pResource:std::mem::transmute_copy(&tex),Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:0}
                };
                let dst=D3D12_TEXTURE_COPY_LOCATION{
                    pResource:std::mem::transmute_copy(&rb),Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:D3D12_PLACED_SUBRESOURCE_FOOTPRINT{
                        Offset:0,Footprint:D3D12_SUBRESOURCE_FOOTPRINT{Format:DXGI_FORMAT_R8G8B8A8_UNORM,Width:4,Height:4,Depth:1,RowPitch:256}
                    }}
                };
                l6.CopyTextureRegion(&dst,0,0,0,&src,None);
                l6.ResourceBarrier(&[crate::host::transition(&tex,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_RENDER_TARGET)]);
                list.close();
                host.execute(&[&list]);
                let target=*host.submitted.lock().unwrap();
                let completed=host.fence.GetCompletedValue();
                assert!(completed>=target && completed!=u64::MAX);
                list.reset();
                collect_host(host);
                host.device.GetDeviceRemovedReason().unwrap();
                let mut ptr=std::ptr::null_mut();
                rb.Map(0,None,Some(&mut ptr)).unwrap();
                for y in 0..4 {
                    assert_eq!(std::slice::from_raw_parts(ptr.cast::<u8>().add(y*256),16), &[255u8;16]);
                }
                rb.Unmap(0,None);
            }
        }
        let s=ACTIVE.get().unwrap().as_ref().unwrap().state.lock().unwrap();
        assert_eq!(s.counts.samples,2);
        assert_eq!(s.counts.direct_groups,1);
        assert_eq!(s.counts.indirect_upper,2);
        assert_eq!(s.counts.lost,0);
        assert_eq!(s.free.len(),CAPACITY);
        assert!(s.counts.ticks>0);
        println!("B9_MESH_PRODUCTION_HOOK_DISPATCH_EXACT samples=2 direct_groups=1 indirect_upper=2 pixels=32 ticks={} frequency={hz}",s.counts.ticks);
    }

}
