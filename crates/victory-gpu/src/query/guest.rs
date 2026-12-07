//! Opt-in native binary query path. The default guest result stays visible.
//! Native values require a complete local producer and explicit opt-in.
use crate::{host::HostList,object::This,queue::Written};
use std::collections::HashMap;
use std::sync::{Arc,Weak,Mutex,OnceLock,atomic::{AtomicU64,Ordering}};
use windows::Win32::Graphics::Direct3D12::*;

pub(crate) fn enabled()->bool {
    static ON:OnceLock<bool>=OnceLock::new();
    *ON.get_or_init(||std::env::var("VICTORY_NATIVE_BINARY_QUERY").ok().as_deref()==Some("1"))
}

fn next_id(count:u64)->u64 {
    static NEXT:AtomicU64=AtomicU64::new(1);
    NEXT.fetch_add(count,Ordering::Relaxed)
}
fn heaps()->&'static Mutex<HashMap<usize,(u64,u32)>> {
    static HEAPS:OnceLock<Mutex<HashMap<usize,(u64,u32)>>>=OnceLock::new();
    HEAPS.get_or_init(Mutex::default)
}
pub(super) fn register(heap:This,count:u32) {
    heaps().lock().unwrap_or_else(|e|e.into_inner()).insert(heap as usize,(next_id(1),count));
}
pub(crate) fn token(heap:This,kind:u32)->Option<(u64,u32)> {
    if kind!=1 || !enabled() || heap.is_null() {return None;}
    heaps().lock().unwrap_or_else(|e|e.into_inner()).get(&(heap as usize)).copied()
}
pub(super) fn unregister(heap:This,token:Option<(u64,u32)>) {
    if let Some(token)=token {
        let mut map=heaps().lock().unwrap_or_else(|e|e.into_inner());
        if map.get(&(heap as usize))==Some(&token) {map.remove(&(heap as usize));}
    }
}

// Tokens, not naked GPU pointers, go through the ordinary ordered writes.
// Missing/unreadable results are visible. A weak registry never extends
// a recording lifetime and cannot access a freed mapping.
type Words=HashMap<u64,(Weak<Batch>,usize)>;
fn words()->&'static Mutex<Words> {
    static WORDS:OnceLock<Mutex<Words>>=OnceLock::new();
    WORDS.get_or_init(Mutex::default)
}
struct Batch {
    first:u64,
    values:Box<[AtomicU64]>,
}
impl Batch {
    fn new(count:u32)->Arc<Self> {
        let b=Arc::new(Self {first:next_id(u64::from(count)),values:(0..count).map(|_|AtomicU64::new(1)).collect()});
        let mut map=words().lock().unwrap_or_else(|e|e.into_inner());
        for i in 0..count as usize {map.insert(b.first+i as u64,(Arc::downgrade(&b),i));}
        b
    }
}
impl Drop for Batch {
    fn drop(&mut self) {
        let mut map=words().lock().unwrap_or_else(|e|e.into_inner());
        for i in 0..self.values.len() {map.remove(&(self.first+i as u64));}
    }
}
pub(crate) fn value(token:u64)->u64 {
    let entry=words().lock().unwrap_or_else(|e|e.into_inner()).get(&token).cloned();
    entry.and_then(|(b,i)|b.upgrade().map(|b|b.values[i].load(Ordering::Acquire))).unwrap_or(1)
}

pub(crate) struct State {
    identity:u64,
    count:u32,
    heap:Option<ID3D12QueryHeap>,
    active:Option<u32>,
    ended:[bool;256],
    invalid:bool,
    remaining:u32,
}
impl Default for State {
    fn default()->Self {Self {identity:0,count:0,heap:None,active:None,ended:[false;256],invalid:false,remaining:256}}
}
impl State {
    pub(crate) fn uncertain(&mut self,list:&HostList) {
        if self.active.is_some() {self.finish(list);}
    }
    pub(crate) fn finish(&mut self,list:&HostList) {
        if let Some(index)=self.active.take() {
            if let Some(heap)=&self.heap {
                unsafe {list.list.EndQuery(heap,D3D12_QUERY_TYPE_BINARY_OCCLUSION,index);}
            }
            self.invalid=true;
        }
    }
    pub(crate) fn mark(&mut self,list:&HostList,id:u64,count:u32,index:u32,begin:bool) {
        if self.invalid {return;}
        if id==0 || count==0 || count>256 || index>=count || (self.identity!=0 && (self.identity!=id || self.count!=count)) {
            self.finish(list);self.invalid=true;return;
        }
        if self.heap.is_none() {
            if !begin {self.invalid=true;return;}
            let Some(host)=crate::host::host() else {self.invalid=true;return;};
            let mut heap=None;
            if unsafe {host.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {
                Type:D3D12_QUERY_HEAP_TYPE_OCCLUSION,Count:count,NodeMask:0,
            },&mut heap)}.is_err() || heap.is_none() {self.invalid=true;return;}
            self.identity=id;self.count=count;self.heap=heap;
        }
        if begin {
            if self.active.is_some() {self.finish(list);self.invalid=true;return;}
            self.ended[index as usize]=false;
            unsafe {list.list.BeginQuery(self.heap.as_ref().unwrap(),D3D12_QUERY_TYPE_BINARY_OCCLUSION,index);}
            self.active=Some(index);
        } else if self.active==Some(index) {
            unsafe {list.list.EndQuery(self.heap.as_ref().unwrap(),D3D12_QUERY_TYPE_BINARY_OCCLUSION,index);}
            self.active=None;self.ended[index as usize]=true;
        } else {self.finish(list);self.invalid=true;}
    }
    pub(crate) fn resolve(&mut self,list:&HostList,id:u64,first:u32,count:u32,dst:*mut u8)->bool {
        let Some(end)=first.checked_add(count) else {return false;};
        if self.invalid || id==0 || self.identity!=id || self.active.is_some() || count==0 ||
            count>self.remaining || end>self.count || !self.ended[first as usize..end as usize].iter().all(|v|*v) {return false;}
        let Some(heap)=&self.heap else {return false;};
        let Some(host)=crate::host::host() else {return false;};
        let Some(readback)=host.read_back_buffer(u64::from(count)*8) else {return false;};
        let batch=Batch::new(count);
        unsafe {list.list.ResolveQueryData(heap,D3D12_QUERY_TYPE_BINARY_OCCLUSION,first,count,&readback,0);}
        // Hold readback + values until retirement/replay. Read only once
        // the GPU finished, before the existing ordered writes are landed.
        let owner=batch.clone();
        list.after_gpu(move ||{
            let mut data=std::ptr::null_mut();
            let mapped=unsafe {readback.Map(0,None,Some(&mut data))}.is_ok();
            for (i,v) in owner.values.iter().enumerate() {
                let value=if mapped && !data.is_null() {u64::from(unsafe {data.cast::<u64>().add(i).read_unaligned()}!=0)}else{1};
                v.store(value,Ordering::Release);
            }
            if mapped {unsafe {readback.Unmap(0,None);}}
        });
        for i in 0..count as usize {
            list.defer_write(unsafe {dst.add(i*8)},Written::NativeBinary(batch.first+i as u64),8);
        }
        self.remaining-=count;
        true
    }
}
#[cfg(test)]
pub(crate) fn test_heap(count:u32)->This {
    let mut heap=std::ptr::null();
    assert_eq!(super::create(std::ptr::null(),&super::Desc {kind:0,count,nodes:0},&super::HEAP_IIDS[0],&mut heap),crate::object::S_OK);
    heap
}
