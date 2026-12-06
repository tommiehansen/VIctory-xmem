//! Borrowed recording on the actual vkd3d-proton host device and list.
//! ABI verified against pinned 71cae091b06571e51446cf2a937f0b04c237c04d,
//! include/vkd3d_device_vkd3d_ext.idl and libs/vkd3d/device_vkd3d_ext.c.
//! No second device, submission, CPU snapshot or independent queue.
//! Title compute admission is deliberately narrow: a locally qualified
//! exact DXIL/dispatch ABI pack, in-place UM storage buffers, no heap/RT/
//! texture resources, and no overlapping resource ranges.

use std::{ffi::c_void,sync::{Arc,Mutex,OnceLock},path::Path};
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

/// The pack must be produced from this exact translated shader and
/// independently qualified for these exact groups, root bytes and ranges.
/// A local opt-in proof artifact, not an automatic equivalence checker.
pub(crate) struct TitlePlan {
    pub words: Arc<[u32]>,
    pub groups: [u32;3],
    pub root: Vec<u32>,
    pub bindings: Vec<(bool,u8,u64)>, // writable, title root slot, exact bytes
}
pub(crate) fn title_enabled()->bool {
    static ON:OnceLock<bool>=OnceLock::new();
    *ON.get_or_init(||std::env::var_os("VICTORY_VK_HOST_COMPUTE").is_some_and(|v|v=="1")
        && std::env::var_os("VICTORY_VK_TITLE_PACK").is_some())
}

fn bounded_file(path:&Path, max:u64)->Option<Vec<u8>> {
    use std::io::Read;
    let f=std::fs::File::open(path).ok()?;
    if f.metadata().ok()?.len()>max {return None;}
    let mut bytes=Vec::new();
    f.take(max+1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64<=max).then_some(bytes)
}

/// Bounded exact dispatch variants for one translated DXIL and one SPIR-V.
pub(crate) struct TitlePack {
    plans:Vec<TitlePlan>,
}

impl TitlePack {
    pub(crate) fn load(dxil:&[u8])->Option<Self>{
        if !title_enabled(){return None;}
        let dir=std::path::PathBuf::from(std::env::var_os("VICTORY_VK_TITLE_PACK")?);
        let key=blake3::hash(dxil).to_hex().to_string();
        let meta=bounded_file(&dir.join(format!("{key}.plan")),4096)?;
        let spv=bounded_file(&dir.join(format!("{key}.spv")),4<<20)?;
        let first=TitlePlan::parse(std::str::from_utf8(&meta).ok()?,&key,&spv)?;
        let hash=blake3::hash(&spv).to_hex().to_string();
        let index=dir.join(format!("{key}.index"));
        let mut plans=vec![first];
        match std::fs::metadata(&index){
            Ok(_)=>{
                let ids=bounded_file(&index,1024)?;
                let mut seen=Vec::new();
                for id in std::str::from_utf8(&ids).ok()?.lines(){
                    if id.is_empty()||id.len()>32||!id.bytes().all(|b|b.is_ascii_hexdigit())
                        ||seen.contains(&id)||plans.len()>=16{return None;}
                    seen.push(id);
                    let meta=bounded_file(&dir.join(format!("{key}.{id}.plan")),4096)?;
                    let plan=TitlePlan::parse_shared(std::str::from_utf8(&meta).ok()?,&key,&hash,plans[0].words.clone())?;
                    // All variants use the exact same binding order and
                    // shader module; never reinterpret an SRV as a UAV.
                    if plan.bindings.len()!=plans[0].bindings.len() ||
                        plan.bindings.iter().zip(&plans[0].bindings).any(|(a,b)|(a.0,a.1)!=(b.0,b.1))
                        ||plans.iter().any(|p|p.groups==plan.groups&&p.root==plan.root&&p.bindings==plan.bindings)
                    {return None;}
                    plans.push(plan);
                }
            },
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},
            Err(_)=>return None,
        }
        tracing::info!(shader=%key,variants=plans.len(),"direct Vulkan qualified title pack loaded");
        Some(Self{plans})
    }

    pub(crate) fn select(&self,groups:[u32;3],root:&[u32],srvs:&[u8],uavs:&[u8],
        spans:&[(bool,u8,u64)])->Option<&TitlePlan>{
        self.plans.iter().find(|p|p.accepts(groups,root,srvs,uavs)
            && p.bindings.len()==spans.len()
            && p.bindings.iter().all(|binding|spans.contains(binding)))
    }
}

impl TitlePlan {
    fn parse(meta:&str,key:&str,spv:&[u8])->Option<Self>{
        if spv.len()<20 || spv.len()%4!=0 || spv.len()>4<<20 {return None;}
        let words:Arc<[u32]>=spv.chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())).collect::<Vec<_>>().into();
        if words[0]!=0x07230203{return None;}
        Self::parse_shared(meta,key,blake3::hash(spv).to_hex().as_str(),words)
    }

    fn parse_shared(meta:&str,key:&str,spv_hash:&str,words:Arc<[u32]>)->Option<Self>{
        let mut lines=meta.lines();
        if lines.next()? != "victory-vk-title-v1" || lines.next()? != key
            || lines.next()? != spv_hash{return None;}
        let mut groups=lines.next()?.split_whitespace();
        if groups.next()? != "groups"{return None;}
        let mut shape=[0u32;3];
        for n in &mut shape { *n=groups.next()?.parse().ok()?; if *n==0||*n>65535{return None;} }
        if groups.next().is_some(){return None;}
        let mut root=lines.next()?.split_whitespace();
        if root.next()? != "root"{return None;}
        let root=root.map(|s|u32::from_str_radix(s,16).ok()).collect::<Option<Vec<_>>>()?;
        if root.len()>32{return None;}
        let mut bindings=Vec::new();
        for line in lines {
            let mut fields=line.split_whitespace();
            let write=match fields.next()?{"srv"=>false,"uav"=>true,_=>return None};
            let slot=fields.next()?.parse::<u8>().ok()?;
            let bytes=fields.next()?.parse::<u64>().ok()?;
            if fields.next().is_some()||bytes==0||bytes%4!=0||bindings.len()>=8
                || bindings.iter().any(|&(w,s,_)|w==write&&s==slot){return None;}
            bindings.push((write,slot,bytes));
        }
        if !bindings.iter().any(|&(w,_,_)|w){return None;}
        Some(Self{words,groups:shape,root,bindings})
    }

    pub(crate) fn accepts(&self,groups:[u32;3],root:&[u32],srvs:&[u8],uavs:&[u8])->bool {
        self.groups==groups && self.root==root
            && self.bindings.len()==srvs.len()+uavs.len()
            && self.bindings.iter().all(|&(write,slot,_)|
                (if write {uavs} else {srvs}).contains(&slot))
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
    pub(crate) unsafe fn record_vk_compute(&self,words:&Arc<[u32]>,bindings:&[Binding<'_>],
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
        if bindings.is_empty() || bindings.len()>8 {return Ok(false);}
        let mut storage=[BufferRange{handle:0,offset:0,bytes:0};8];
        for (range,b) in storage.iter_mut().zip(bindings) {
            let Some(found)=interop.range(b.resource,b.offset,b.bytes) else{return Ok(false);};
            *range=found;
        }
        let ranges=&storage[..bindings.len()];
        // A different COM resource may still share the same VkBuffer.
        // Never admit overlapping bindings in this first qualified family.
        for (i,a) in ranges.iter().enumerate() {
            if ranges[..i].iter().any(|b|a.handle==b.handle
                && a.offset<b.offset+b.bytes && b.offset<a.offset+a.bytes){return Ok(false);}
        }
        let Ok(dispatch)= (unsafe{interop.domain.prepare_shared_words(words,ranges,root,groups)}) else{return Ok(false);};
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
            // Begin invalidated vkd3d's tracked state. A successful begin
            // with no buffer is not an ordinary pre-recording refusal.
            return Err(if end.is_ok(){HRESULT(0x80004005u32 as i32)}else{end});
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_title_plan_rejects_mismatched_dispatch_and_abi() {
        let spv:Vec<u8>=[0x07230203u32,0x10000,0,1,0].into_iter().flat_map(u32::to_le_bytes).collect();
        let key=blake3::hash(b"translated DXIL").to_hex().to_string();
        let meta=format!("victory-vk-title-v1\n{key}\n{}\ngroups 2 1 1\nroot 00000007 00000000\nsrv 1 4096\nuav 2 4096\n",blake3::hash(&spv).to_hex());
        let plan=TitlePlan::parse(&meta,&key,&spv).unwrap();
        assert!(plan.accepts([2,1,1],&[7,0],&[1],&[2]));
        assert!(!plan.accepts([3,1,1],&[7,0],&[1],&[2]));
        assert!(!plan.accepts([2,1,1],&[8,0],&[1],&[2]));
        assert!(!plan.accepts([2,1,1],&[7,0],&[2],&[1]));
        assert!(TitlePlan::parse(&meta,"another shader",&spv).is_none());
        let mut changed=spv.clone();changed[4]^=1;
        assert!(TitlePlan::parse(&meta,&key,&changed).is_none());
        assert!(TitlePlan::parse(&(meta.clone()+"uav 2 4096\n"),&key,&spv).is_none());
        let next=meta.replace("groups 2 1 1","groups 3 1 1").replace("uav 2 4096","uav 2 8192");
        let next=TitlePlan::parse_shared(&next,&key,blake3::hash(&spv).to_hex().as_str(),plan.words.clone()).unwrap();
        assert!(Arc::ptr_eq(&plan.words,&next.words));
        let pack=TitlePack{plans:vec![plan,next]};
        assert!(pack.select([2,1,1],&[7,0],&[1],&[2],&[(false,1,4096),(true,2,4096)]).is_some());
        assert!(pack.select([3,1,1],&[7,0],&[1],&[2],&[(false,1,4096),(true,2,8192)]).is_some());
        assert!(pack.select([3,1,1],&[7,0],&[1],&[2],&[(false,1,4096),(true,2,4096)]).is_none());
    }
}
