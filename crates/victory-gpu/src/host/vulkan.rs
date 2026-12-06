//! Borrowed recording on the actual vkd3d-proton host device and list.
//! ABI verified against pinned 71cae091b06571e51446cf2a937f0b04c237c04d,
//! include/vkd3d_device_vkd3d_ext.idl and libs/vkd3d/device_vkd3d_ext.c.
//! No second device, submission, CPU snapshot or independent queue.
//! Not enabled for title shaders until a validated DXIL->SPIR-V/root ABI
//! and resource ownership proof exist.

use std::{ffi::c_void,sync::{Mutex,OnceLock}};
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::{GUID,HRESULT,IUnknown,Interface};
use victory_vk::compute_domain::borrowed::{BorrowedDomain,BufferRange,PreparedDispatch};
use super::HostList;

const INTEROP:GUID=GUID::from_u128(0x902d8115_59eb_4406_9518_fe00f991ee65);

type Handles=unsafe extern "system" fn(*mut c_void,*mut u64,*mut u64,*mut u64)->HRESULT;
type Resource=unsafe extern "system" fn(*mut c_void,*mut c_void,*mut u64,*mut u64)->HRESULT;
type Begin=unsafe extern "system" fn(*mut c_void,*mut c_void,*mut u64)->HRESULT;
type End=unsafe extern "system" fn(*mut c_void,*mut c_void)->HRESULT;

struct Interop {
    domain:BorrowedDomain,
    owner:IUnknown,
    resource:Resource,
    begin:Begin,
    end:End,
}
// SAFETY: vkd3d device is free-threaded; the global mutex serializes
// pipeline cache and preparation. The host owns the device for process life.
unsafe impl Send for Interop {}

impl Interop {
    fn open(device:&ID3D12Device)->Option<Self>{
        let mut raw=std::ptr::null_mut();
        if unsafe{device.query(&INTEROP,&mut raw)}.is_err()||raw.is_null(){return None;}
        let owner=unsafe{IUnknown::from_raw(raw)};
        let (handles,resource,begin,end)=unsafe{
            let table=*(raw as *const *const usize);
            (std::mem::transmute::<usize,Handles>(*table.add(7)),
             std::mem::transmute::<usize,Resource>(*table.add(10)),
             std::mem::transmute::<usize,Begin>(*table.add(16)),
             std::mem::transmute::<usize,End>(*table.add(17)))
        };
        let (mut instance,mut physical,mut dev)=(0,0,0);
        if unsafe{handles(raw,&mut instance,&mut physical,&mut dev)}.is_err(){return None;}
        let domain=unsafe{BorrowedDomain::from_raw(instance,physical,dev)}.ok()?;
        Some(Self{domain,owner,resource,begin,end})
    }

    fn range(&self,resource:&ID3D12Resource,offset:u64,bytes:u64)->Option<BufferRange>{
        let desc=unsafe{resource.GetDesc()};
        if desc.Dimension!=D3D12_RESOURCE_DIMENSION_BUFFER || bytes==0
            || desc.Flags.0 & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.0==0
            || offset.checked_add(bytes).is_none_or(|end|end>desc.Width)
        {return None;}
        let (mut handle,mut base)=(0,0);
        if unsafe{(self.resource)(self.owner.as_raw(),resource.as_raw(),&mut handle,&mut base)}.is_err()||handle==0{
            return None;
        }
        let offset=base.checked_add(offset)?;
        offset.checked_add(bytes)?;
        Some(BufferRange{handle,offset,bytes})
    }
}

/// A resource and its subrange on the actual D3D12 host.
pub(crate) struct Binding<'a>{
    pub resource:&'a ID3D12Resource,
    pub offset:u64,
    pub bytes:u64,
}

pub(crate) struct Lease {
    // Drop descriptors before releasing the owning COM buffer references.
    _dispatch:PreparedDispatch,
    _resources:Vec<ID3D12Resource>,
    _owner:IUnknown,
}
// SAFETY: leases are moved to a reset/retirement thread only after fence.
unsafe impl Send for Lease {}

impl HostList {
    /// Record a validated compute ABI into the actual host command list.
    /// Ok(false) means nothing recorded; Err means do not retry D3D12.
    ///
    /// # Safety
    /// Caller must prove exact translation, descriptor/root ABI, invocation
    /// bounds, resource ownership, usage/residency and queue ordering.
    /// Must be outside render pass/predication on the host's own list.
    /// Any following D3D12 dispatch must fully rebind its original state.
    #[allow(dead_code)]
    pub(crate) unsafe fn record_vk_compute(&self,words:&[u32],bindings:&[Binding<'_>],
        root:&[u8],groups:[u32;3])->Result<bool,HRESULT>{
        static ON:OnceLock<bool>=OnceLock::new();
        if !*ON.get_or_init(||std::env::var_os("VICTORY_VK_HOST_COMPUTE").is_some_and(|v|v=="1")){
            return Ok(false);
        }
        static INTEROP_STATE:OnceLock<Mutex<Option<Interop>>>=OnceLock::new();
        let Some(host)=super::host() else{return Ok(false);};
        let mut state=INTEROP_STATE.get_or_init(||Mutex::new(Interop::open(&host.device)))
            .lock().unwrap_or_else(|e|e.into_inner());
        let Some(interop)=state.as_mut() else{return Ok(false);};
        let Some(ranges)=bindings.iter().map(|b|interop.range(b.resource,b.offset,b.bytes)).collect::<Option<Vec<_>>>()
            else{return Ok(false);};
        let Ok(dispatch)= (unsafe{interop.domain.prepare(words,&ranges,root,groups)}) else{return Ok(false);};
        let resources=bindings.iter().map(|b|b.resource.clone()).collect();
        let owner=interop.owner.clone();
        let mut command=0;
        // Dereferencing Rec flushes any held D3D12 barriers first.
        let list=self.list.as_raw();
        if unsafe{(interop.begin)(owner.as_raw(),list,&mut command)}.is_err(){
            return Ok(false);
        }
        self.changed_something();
        if command==0 {
            let end=unsafe{(interop.end)(owner.as_raw(),list)};
            return if end.is_ok(){Ok(false)}else{Err(end)};
        }
        // Retain every lease before recording. Deferred is cleared only
        // after every execution of this list has completed.
        let mut deferred=self.deferred();
        deferred.vk_compute.push(Lease{_dispatch:dispatch,_resources:resources,_owner:owner});
        unsafe{deferred.vk_compute.last().unwrap()._dispatch.record(command);}
        let end=unsafe{(interop.end)(interop.owner.as_raw(),list)};
        if end.is_err(){Err(end)}else{Ok(true)}
    }
}
