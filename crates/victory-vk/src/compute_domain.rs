//! Direct compute resource domain. Buffers belong exclusively to Vulkan;
//! do not admit title resources until their producer/consumer ownership
//! and queue ordering have been transferred by the host backend.
//!
//! Design reference: Boxon docs/direct-vulkan-backend.md and greenfield/vkback
//! (GPL-3.0-or-later). This implementation uses the existing XMEM ash device.

use super::{Buffer, Context, Result, Submission};
use ash::{Device, vk};
use std::collections::BTreeMap;

const MAX_DOMAIN_BYTES: u64 = 256 << 20;
// Title plans can describe up to eight bindings. Check actual device limits.
const MAX_BINDINGS: usize = 8;

fn storage_bindings_fit(count:usize,limits:&vk::PhysicalDeviceLimits)->bool {
    count<=MAX_BINDINGS && count<=limits.max_per_stage_descriptor_storage_buffers as usize
        && count<=limits.max_descriptor_set_storage_buffers as usize
        && count<=limits.max_per_stage_resources as usize
}
const MAX_PIPELINES: usize = 128;
const MAX_DISPATCHES: usize = 256;
const MAX_PUSH_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BufferId(u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct PipelineId(u64);

struct LocalBuffer {
    device: Device,
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    bytes: u64,
    allocation: u64,
}
impl Drop for LocalBuffer {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_buffer(self.buffer, None);
            self.device.free_memory(self.memory, None);
        }
    }
}

struct ComputePipeline {
    device: Device,
    set: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    words: Vec<u32>,
    bindings: usize,
    push_bytes: usize,
}
impl Drop for ComputePipeline {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_pipeline(self.pipeline, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.set, None);
        }
    }
}

impl ComputePipeline {
    fn create(d:&Device,words:&[u32],bindings:usize,push_bytes:usize)->Result<Self> {
        if words.first()!=Some(&0x07230203) || words.len()>1<<20 || bindings>MAX_BINDINGS
            || push_bytes>MAX_PUSH_BYTES || push_bytes%4!=0
        {return Err(vk::Result::ERROR_INITIALIZATION_FAILED);}
        let mut p=ComputePipeline{device:d.clone(),set:vk::DescriptorSetLayout::null(),layout:vk::PipelineLayout::null(),
            pipeline:vk::Pipeline::null(),words:words.to_vec(),bindings,push_bytes};
        unsafe {
            let b:Vec<_>=(0..bindings).map(|i|vk::DescriptorSetLayoutBinding::default().binding(i as u32)
                .descriptor_type(vk::DescriptorType::STORAGE_BUFFER).descriptor_count(1).stage_flags(vk::ShaderStageFlags::COMPUTE)).collect();
            p.set=d.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&b),None)?;
            let sets=[p.set];
            let sets=if bindings==0 {&sets[..0]} else {&sets[..]};
            let push=[vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::COMPUTE).size(push_bytes as u32)];
            let push=if push_bytes==0 {&push[..0]} else {&push[..]};
            p.layout=d.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(sets).push_constant_ranges(push),None)?;
            let shader=d.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(words),None)?;
            let stage=vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::COMPUTE).module(shader).name(c"main");
            let made=d.create_compute_pipelines(vk::PipelineCache::null(),&[vk::ComputePipelineCreateInfo::default().stage(stage).layout(p.layout)],None);
            d.destroy_shader_module(shader,None);
            p.pipeline=match made {Ok(p)=>p[0],Err((p,e))=>{for v in p {d.destroy_pipeline(v,None);}return Err(e);}};
        }
        Ok(p)
    }
}

/// Same-device borrowed command recording, for a host backend that owns
/// the Vulkan device, buffers and queue. No ownership of Vulkan allocations
/// or queue submission is transferred to this object.
pub mod borrowed {
    use super::*;
    use std::sync::{Arc,Mutex,OnceLock,Weak};
    use ash::{Entry,Instance};

    const MAX_IDLE_DESCRIPTORS:usize=16;

    struct Handles {
        _entry:Entry,
        _instance:Instance,
        device:Device,
        limits:vk::PhysicalDeviceLimits,
    }

    struct Pipeline {
        inner:ComputePipeline,
        source:Option<Arc<[u32]>>,
        idle:Mutex<Vec<(vk::DescriptorPool,vk::DescriptorSet)>>,
        live:Mutex<Vec<Weak<DescriptorLease>>>,
        _owner:Arc<Handles>,
    }
    impl Drop for Pipeline {
        fn drop(&mut self){
            let idle=self.idle.get_mut().unwrap_or_else(|e|e.into_inner());
            for (pool,_) in idle.drain(..){
                unsafe{self.inner.device.destroy_descriptor_pool(pool,None);}
            }
        }
    }

    /// The range is relative to the real Vulkan buffer, not the D3D12
    /// resource. Suballocation offsets must be obtained from the owner.
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct BufferRange {
        pub handle:u64,
        pub offset:u64,
        pub bytes:u64,
    }

    /// Prepared pipeline and descriptor storage retained by the host
    /// command-list lease. Never destroys or waits for the borrowed device.
    pub struct PreparedDispatch {
        descriptors:Arc<DescriptorLease>,
        root:Vec<u8>,
        groups:[u32;3],
    }

    // Immutable descriptor contents may be shared by recorded dispatches.
    // The host retains all bound resources for each recording independently.
    // Only weak entries survive in the lookup cache; an expired handle is
    // never considered a match, even if the driver reuses its numeric value.
    struct DescriptorLease {
        pipeline:Arc<Pipeline>,
        pool:vk::DescriptorPool,
        set:vk::DescriptorSet,
        ranges:Vec<BufferRange>,
        reuse:bool,
    }

    impl Drop for DescriptorLease {
        fn drop(&mut self){
            // The caller has retired every recording and submission using this set.
            if self.reuse {
                let mut idle=self.pipeline.idle.lock().unwrap_or_else(|e|e.into_inner());
                if idle.len()<MAX_IDLE_DESCRIPTORS {
                    idle.push((self.pool,self.set));
                    return;
                }
            }
            unsafe {self.pipeline.inner.device.destroy_descriptor_pool(self.pool,None);}
        }
    }

    pub struct BorrowedDomain {
        pipelines:Vec<Arc<Pipeline>>,
        handles:Arc<Handles>,
    }

    impl BorrowedDomain {
        /// # Safety
        /// These handles must be the same live device and physical device,
        /// from a Vulkan loader compatible with the owner. The caller must
        /// retain the owning backend until every prepared dispatch is dropped.
        pub unsafe fn from_raw(instance:u64,physical:u64,device:u64)->Result<Self>{
            use ash::vk::Handle;
            if instance==0 || physical==0 || device==0 {
                return Err(vk::Result::ERROR_INITIALIZATION_FAILED);
            }
            let entry=unsafe{Entry::load()}.map_err(|_|vk::Result::ERROR_INITIALIZATION_FAILED)?;
            let inst=unsafe{Instance::load(entry.static_fn(),vk::Instance::from_raw(instance))};
            let dev=unsafe{Device::load(inst.fp_v1_0(),vk::Device::from_raw(device))};
            let limits=unsafe{inst.get_physical_device_properties(vk::PhysicalDevice::from_raw(physical))}.limits;
            Ok(Self{pipelines:Vec::new(),handles:Arc::new(Handles{_entry:entry,_instance:inst,device:dev,limits})})
        }

        /// Prepare all fallible work before entering the host's command
        /// buffer interop scope. A refusal has recorded nothing.
        ///
        /// # Safety
        /// The exact validated SPIR-V ABI and bounds must have been proven;
        /// each range must be a live storage-capable allocation on this
        /// device and retained through the host's last submission fence.
        /// The caller must guarantee no forbidden aliasing or queue transfer.
        pub unsafe fn prepare(&mut self,words:&[u32],ranges:&[BufferRange],
            root:&[u8],groups:[u32;3])->Result<PreparedDispatch>
        {
            let (reuse,share)=Self::descriptor_policy();
            unsafe{self.prepare_with_policy(words,ranges,root,groups,reuse,share)}
        }

        fn descriptor_policy()->(bool,bool){
            static REUSE:OnceLock<bool>=OnceLock::new();
            let reuse=*REUSE.get_or_init(||std::env::var("VICTORY_VK_DESCRIPTOR_REUSE").as_deref()!=Ok("0"));
            static SHARE:OnceLock<bool>=OnceLock::new();
            let share=*SHARE.get_or_init(||std::env::var("VICTORY_VK_DESCRIPTOR_SHARE").as_deref()==Ok("1"));
            (reuse,share)
        }

        /// Same safety contract as prepare. The immutable title pack owns
        /// the exact SPIR-V allocation; retain it to avoid hot-path code
        /// comparisons without trusting an address after it is freed.
        pub unsafe fn prepare_shared_words(&mut self,words:&Arc<[u32]>,ranges:&[BufferRange],
            root:&[u8],groups:[u32;3])->Result<PreparedDispatch>
        {
            let (reuse,share)=Self::descriptor_policy();
            unsafe{self.prepare_inner(words,Some(words),ranges,root,groups,reuse,share)}
        }

        // Separate control for matched qualification of the same production path.
        pub(super) unsafe fn prepare_with_reuse(&mut self,words:&[u32],ranges:&[BufferRange],
            root:&[u8],groups:[u32;3],reuse:bool)->Result<PreparedDispatch>
        {
            unsafe{self.prepare_with_policy(words,ranges,root,groups,reuse,false)}
        }

        pub(super) unsafe fn prepare_with_policy(&mut self,words:&[u32],ranges:&[BufferRange],
            root:&[u8],groups:[u32;3],reuse:bool,share:bool)->Result<PreparedDispatch>
        {
            unsafe{self.prepare_inner(words,None,ranges,root,groups,reuse,share)}
        }

        unsafe fn prepare_inner(&mut self,words:&[u32],source:Option<&Arc<[u32]>>,ranges:&[BufferRange],
            root:&[u8],groups:[u32;3],reuse:bool,share:bool)->Result<PreparedDispatch>
        {
            use ash::vk::Handle;
            let limits=&self.handles.limits;
            if ranges.is_empty() || !storage_bindings_fit(ranges.len(),limits)
                || root.len()>MAX_PUSH_BYTES || root.len()%4!=0
                || groups.iter().zip(limits.max_compute_work_group_count).any(|(&n,max)|n==0||n>max)
                || ranges.iter().any(|r|r.handle==0||r.bytes==0||r.bytes>u64::from(limits.max_storage_buffer_range)
                    || r.offset.checked_add(r.bytes).is_none() || r.offset%limits.min_storage_buffer_offset_alignment.max(1)!=0)
            {return Err(vk::Result::ERROR_INITIALIZATION_FAILED);}
            let matches_abi=|p:&Pipeline|p.inner.bindings==ranges.len()&&p.inner.push_bytes==root.len();
            let cached=source.and_then(|source|self.pipelines.iter().find(|p|matches_abi(p)
                && p.source.as_ref().is_some_and(|cached|Arc::ptr_eq(cached,source))));
            let pipeline=if let Some(p)=cached.or_else(||self.pipelines.iter().find(|p|matches_abi(p)&&p.inner.words==words)) {
                p.clone()
            } else {
                if self.pipelines.len()>=MAX_PIPELINES{return Err(vk::Result::ERROR_TOO_MANY_OBJECTS);}
                let inner=ComputePipeline::create(&self.handles.device,words,ranges.len(),root.len())?;
                let p=Arc::new(Pipeline{inner,source:source.cloned(),idle:Mutex::new(Vec::new()),live:Mutex::new(Vec::new()),_owner:self.handles.clone()});
                self.pipelines.push(p.clone());
                p
            };
            if share {
                let mut live=pipeline.live.lock().unwrap_or_else(|e|e.into_inner());
                live.retain(|entry|entry.strong_count()!=0);
                if let Some(descriptors)=live.iter().filter_map(Weak::upgrade)
                    .find(|entry|entry.ranges.as_slice()==ranges) {
                    return Ok(PreparedDispatch{descriptors,root:root.to_vec(),groups});
                }
            }
            let d=&pipeline.inner.device;
            let sizes=[vk::DescriptorPoolSize::default().ty(vk::DescriptorType::STORAGE_BUFFER).descriptor_count(ranges.len() as u32)];
            let cached=if reuse {pipeline.idle.lock().unwrap_or_else(|e|e.into_inner()).pop()} else {None};
            let (pool,set)=if let Some(pair)=cached {pair} else {
                let pool=unsafe{d.create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&sizes),None)}?;
                let layouts=[pipeline.inner.set];
                let set=match unsafe{d.allocate_descriptor_sets(&vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts))}{
                    Ok(s)=>s[0],
                    Err(e)=>{unsafe{d.destroy_descriptor_pool(pool,None);}return Err(e);}
                };
                (pool,set)
            };
            // The admission gate already bounds all descriptor writes.
            // Keep transient update metadata on the stack, not the allocator.
            let mut infos=[vk::DescriptorBufferInfo::default();MAX_BINDINGS];
            for (info,r) in infos.iter_mut().zip(ranges) {
                *info=vk::DescriptorBufferInfo::default()
                    .buffer(vk::Buffer::from_raw(r.handle)).offset(r.offset).range(r.bytes);
            }
            let mut writes=[vk::WriteDescriptorSet::default();MAX_BINDINGS];
            for (i,info) in infos[..ranges.len()].iter().enumerate() {
                writes[i]=vk::WriteDescriptorSet::default().dst_set(set)
                    .dst_binding(i as u32).descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .buffer_info(std::slice::from_ref(info));
            }
            unsafe{d.update_descriptor_sets(&writes[..ranges.len()],&[]);}
            let descriptors=Arc::new(DescriptorLease{pipeline: pipeline.clone(),pool,set,
                ranges:if share {ranges.to_vec()} else {Vec::new()},reuse});
            if share {
                let mut live=pipeline.live.lock().unwrap_or_else(|e|e.into_inner());
                if live.len()<64 {live.push(Arc::downgrade(&descriptors));}
            }
            Ok(PreparedDispatch{descriptors,root:root.to_vec(),groups})
        }
    }

    impl PreparedDispatch {
        #[cfg(test)]
        pub(super) fn descriptor_identity(&self)->(vk::DescriptorPool,vk::DescriptorSet){
            (self.descriptors.pool,self.descriptors.set)
        }

        /// Record without a separate queue submission or any CPU copy.
        ///
        /// # Safety
        /// The command buffer is open on the same device, outside a render
        /// pass, with host state invalidated and no active predication.
        /// Host-side ownership and residency are settled; the host retains
        /// this lease and all resources until the last submission completes.
        pub unsafe fn record(&self,command:u64) {
            use ash::vk::Handle;
            let cmd=vk::CommandBuffer::from_raw(command);
            let p=&self.descriptors.pipeline.inner;
            let d=&p.device;
            let before=[vk::MemoryBarrier::default().src_access_mask(vk::AccessFlags::MEMORY_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ|vk::AccessFlags::SHADER_WRITE)];
            let after=[vk::MemoryBarrier::default().src_access_mask(vk::AccessFlags::SHADER_WRITE)
                .dst_access_mask(vk::AccessFlags::MEMORY_READ|vk::AccessFlags::MEMORY_WRITE)];
            unsafe {
                d.cmd_pipeline_barrier(cmd,vk::PipelineStageFlags::ALL_COMMANDS,vk::PipelineStageFlags::COMPUTE_SHADER,
                    vk::DependencyFlags::empty(),&before,&[],&[]);
                d.cmd_bind_pipeline(cmd,vk::PipelineBindPoint::COMPUTE,p.pipeline);
                d.cmd_bind_descriptor_sets(cmd,vk::PipelineBindPoint::COMPUTE,p.layout,0,&[self.descriptors.set],&[]);
                if !self.root.is_empty(){d.cmd_push_constants(cmd,p.layout,vk::ShaderStageFlags::COMPUTE,0,&self.root);}
                d.cmd_dispatch(cmd,self.groups[0],self.groups[1],self.groups[2]);
                d.cmd_pipeline_barrier(cmd,vk::PipelineStageFlags::COMPUTE_SHADER,vk::PipelineStageFlags::ALL_COMMANDS,
                    vk::DependencyFlags::empty(),&after,&[],&[]);
            }
        }
    }
}

/// Ordered storage-buffer bindings and root bytes, or retained allocation
/// identities for a descriptor-free BDA dispatch. The caller must prove
/// every physical address belongs to the retained identities and its span
/// is inside the allocation. The shader must match the exact ABI.
pub struct Dispatch<'a> {
    pub pipeline: PipelineId,
    pub buffers: &'a [BufferId],
    pub root: &'a [u8],
    pub groups: [u32;3],
}

/// Exclusive Vulkan buffers survive across submissions; no D3D12 pointer,
/// CPU snapshot, or implicit fallback is accepted here.
pub struct ComputeDomain {
    buffers: BTreeMap<BufferId, LocalBuffer>,
    pipelines: BTreeMap<PipelineId, ComputePipeline>,
    allocated: u64,
    context: Context,
}

impl ComputeDomain {
    pub fn new() -> Result<Self> {
        Ok(Self {buffers:BTreeMap::new(),pipelines:BTreeMap::new(),allocated:0,context:Context::new_mode(true)?})
    }

    fn next_id(&mut self) -> Result<u64> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|id| id.checked_add(1))
            .map_err(|_|vk::Result::ERROR_TOO_MANY_OBJECTS)
    }

    pub fn allocate(&mut self, bytes: u64) -> Result<BufferId> {
        if bytes==0 || bytes%4!=0 || bytes>super::MAX_BYTES as u64 {return Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY);}
        let id=BufferId(self.next_id()?);
        let d=self.context.device.as_ref().unwrap();
        let mut b=LocalBuffer{device:d.clone(),buffer:vk::Buffer::null(),memory:vk::DeviceMemory::null(),bytes,allocation:0};
        unsafe {
            b.buffer=d.create_buffer(&vk::BufferCreateInfo::default().size(bytes)
                .usage(vk::BufferUsageFlags::STORAGE_BUFFER|vk::BufferUsageFlags::TRANSFER_SRC|vk::BufferUsageFlags::TRANSFER_DST|vk::BufferUsageFlags::SHADER_DEVICE_ADDRESS)
                .sharing_mode(vk::SharingMode::EXCLUSIVE),None)?;
            let req=d.get_buffer_memory_requirements(b.buffer);
            if self.allocated.checked_add(req.size).is_none_or(|n|n>MAX_DOMAIN_BYTES) {
                return Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY);
            }
            let props=&self.context.memory;
            let index=(0..props.memory_type_count).find(|&i|req.memory_type_bits&(1<<i)!=0 &&
                props.memory_types[i as usize].property_flags.contains(vk::MemoryPropertyFlags::DEVICE_LOCAL))
                .ok_or(vk::Result::ERROR_FEATURE_NOT_PRESENT)?;
            let mut flags=vk::MemoryAllocateFlagsInfo::default().flags(vk::MemoryAllocateFlags::DEVICE_ADDRESS);
            b.memory=d.allocate_memory(&vk::MemoryAllocateInfo::default().allocation_size(req.size).memory_type_index(index).push_next(&mut flags),None)?;
            d.bind_buffer_memory(b.buffer,b.memory,0)?;
            b.allocation=req.size;
        }
        self.allocated+=b.allocation;
        self.buffers.insert(id,b);
        Ok(id)
    }

    /// Valid only while this exact domain allocation is retained.
    pub fn device_address(&self,id:BufferId) -> Option<u64> {
        let b=self.buffers.get(&id)?;
        let d=self.context.device.as_ref()?;
        let address=unsafe { d.get_buffer_device_address(&vk::BufferDeviceAddressInfo::default().buffer(b.buffer)) };
        (address!=0).then_some(address)
    }

    pub fn release(&mut self, id:BufferId) -> bool {
        // Every submitted batch is fenced before returning.
        if let Some(b)=self.buffers.remove(&id) {self.allocated-=b.allocation;true} else {false}
    }

    /// Cache exact SPIR-V and resource ABI, not a caller-supplied hash.
    /// No arbitrary shader reflection or descriptor arrays are assumed.
    ///
    /// # Safety
    /// SPIR-V must be valid for the selected Vulkan device and the exact
    /// fixed storage-buffer/push-constant ABI, with no other resource access.
    pub unsafe fn pipeline(&mut self, words:&[u32], bindings:usize, push_bytes:usize) -> Result<PipelineId> {
        let limits=unsafe{self.context.instance.get_physical_device_properties(self.context.physical)}.limits;
        if words.first()!=Some(&0x07230203) || words.len()>1<<20
            || !storage_bindings_fit(bindings,&limits) || push_bytes>MAX_PUSH_BYTES || push_bytes%4!=0
        {return Err(vk::Result::ERROR_INITIALIZATION_FAILED);}
        if let Some((&id,_))=self.pipelines.iter().find(|(_,p)|p.words==words&&p.bindings==bindings&&p.push_bytes==push_bytes) {
            return Ok(id);
        }
        if self.pipelines.len()>=MAX_PIPELINES {return Err(vk::Result::ERROR_TOO_MANY_OBJECTS);}
        let id=PipelineId(self.next_id()?);
        let d=self.context.device.as_ref().unwrap();
        let p=ComputePipeline::create(d,words,bindings,push_bytes)?;
        self.pipelines.insert(id,p);
        Ok(id)
    }

    fn submit(&self, descriptors:u32, sets:u32, record:impl FnOnce(&Device,vk::CommandBuffer,vk::DescriptorPool)->Result<()>) -> Result<()> {
        let d=self.context.device.as_ref().unwrap();
        unsafe {
            let mut s=Submission{d,pool:self.context.pool,cmd:vk::CommandBuffer::null(),descriptors:vk::DescriptorPool::null(),fence:vk::Fence::null(),sent:false};
            if sets!=0 {
                let sizes=[vk::DescriptorPoolSize::default().ty(vk::DescriptorType::STORAGE_BUFFER).descriptor_count(descriptors)];
                s.descriptors=d.create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(sets).pool_sizes(&sizes),None)?;
            }
            s.cmd=d.allocate_command_buffers(&vk::CommandBufferAllocateInfo::default().command_pool(s.pool)
                .level(vk::CommandBufferLevel::PRIMARY).command_buffer_count(1))?[0];
            d.begin_command_buffer(s.cmd,&vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT))?;
            record(d,s.cmd,s.descriptors)?;
            d.end_command_buffer(s.cmd)?;
            s.fence=d.create_fence(&vk::FenceCreateInfo::default(),None)?;
            let cmds=[s.cmd];
            d.queue_submit(self.context.queue,&[vk::SubmitInfo::default().command_buffers(&cmds)],s.fence)?;
            s.sent=true;
            d.wait_for_fences(&[s.fence],true,u64::MAX)?;
            s.sent=false;
        }
        Ok(())
    }

    /// Explicit domain ingress, not a per-dispatch CPU bridge.
    pub fn upload(&mut self,id:BufferId,bytes:&[u8]) -> Result<()> {
        let dst=self.buffers.get(&id).ok_or(vk::Result::ERROR_INITIALIZATION_FAILED)?;
        if bytes.len() as u64!=dst.bytes {return Err(vk::Result::ERROR_INITIALIZATION_FAILED);}
        let d=self.context.device.as_ref().unwrap();
        let src=Buffer::new(d,&self.context.memory,bytes.len())?;
        unsafe {std::ptr::copy_nonoverlapping(bytes.as_ptr(),src.ptr,bytes.len());}
        self.submit(0,0,|d,cmd,_| {
            unsafe {
                d.cmd_copy_buffer(cmd,src.buffer,dst.buffer,&[vk::BufferCopy::default().size(dst.bytes)]);
                let b=[vk::MemoryBarrier::default().src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                    .dst_access_mask(vk::AccessFlags::SHADER_READ|vk::AccessFlags::SHADER_WRITE|vk::AccessFlags::TRANSFER_READ)];
                d.cmd_pipeline_barrier(cmd,vk::PipelineStageFlags::TRANSFER,vk::PipelineStageFlags::ALL_COMMANDS,vk::DependencyFlags::empty(),&b,&[],&[]);
            }
            Ok(())
        })
    }

    /// Validate the complete batch before recording or submitting anything.
    /// Conservative full compute dependency preserves producer/consumer
    /// visibility, including repeated buffer bindings and read/write aliases.
    ///
    /// # Safety
    /// The caller must prove that every invocation stays within the bound
    /// resources, respects shader alias restrictions and has valid root data.
    pub unsafe fn dispatch(&mut self, batch:&[Dispatch<'_>]) -> Result<()> {
        if batch.is_empty() || batch.len()>MAX_DISPATCHES {return Err(vk::Result::ERROR_INITIALIZATION_FAILED);}
        let mut descriptors=0;
        let mut set_count=0;
        for op in batch {
            let p=self.pipelines.get(&op.pipeline).ok_or(vk::Result::ERROR_INITIALIZATION_FAILED)?;
            if (p.bindings!=0 && p.bindings!=op.buffers.len()) || (p.bindings==0 && op.buffers.is_empty()) || p.push_bytes!=op.root.len()
                || op.groups.iter().any(|&v|v==0||v>65535)
                || op.buffers.iter().any(|id|!self.buffers.contains_key(id))
            {return Err(vk::Result::ERROR_INITIALIZATION_FAILED);}
            descriptors+=p.bindings as u32;
            set_count+=u32::from(p.bindings!=0);
        }
        self.submit(descriptors,set_count,|d,cmd,pool| {
            unsafe {
                for op in batch {
                    let p=&self.pipelines[&op.pipeline];
                    d.cmd_bind_pipeline(cmd,vk::PipelineBindPoint::COMPUTE,p.pipeline);
                    if p.bindings!=0 {
                    let sets=[p.set];
                    let set=d.allocate_descriptor_sets(&vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&sets))?[0];
                    let infos:Vec<_>=op.buffers.iter().map(|id| {
                        let b=&self.buffers[id];
                        [vk::DescriptorBufferInfo::default().buffer(b.buffer).range(b.bytes)]
                    }).collect();
                    let writes:Vec<_>=infos.iter().enumerate().map(|(i,info)|vk::WriteDescriptorSet::default().dst_set(set)
                        .dst_binding(i as u32).descriptor_type(vk::DescriptorType::STORAGE_BUFFER).buffer_info(info)).collect();
                    d.update_descriptor_sets(&writes,&[]);
                    d.cmd_bind_descriptor_sets(cmd,vk::PipelineBindPoint::COMPUTE,p.layout,0,&[set],&[]);
                    }
                    if !op.root.is_empty(){d.cmd_push_constants(cmd,p.layout,vk::ShaderStageFlags::COMPUTE,0,op.root);}
                    d.cmd_dispatch(cmd,op.groups[0],op.groups[1],op.groups[2]);
                    let b=[vk::MemoryBarrier::default().src_access_mask(vk::AccessFlags::SHADER_WRITE)
                        .dst_access_mask(vk::AccessFlags::SHADER_READ|vk::AccessFlags::SHADER_WRITE|vk::AccessFlags::TRANSFER_READ)];
                    d.cmd_pipeline_barrier(cmd,vk::PipelineStageFlags::COMPUTE_SHADER,vk::PipelineStageFlags::ALL_COMMANDS,vk::DependencyFlags::empty(),&b,&[],&[]);
                }
            }
            Ok(())
        })
    }

    /// Explicit domain egress for validation or a CPU consumer.
    pub fn read(&mut self,id:BufferId) -> Result<Vec<u8>> {
        let src=self.buffers.get(&id).ok_or(vk::Result::ERROR_INITIALIZATION_FAILED)?;
        let d=self.context.device.as_ref().unwrap();
        let dst=Buffer::new(d,&self.context.memory,src.bytes as usize)?;
        self.submit(0,0,|d,cmd,_| {
            unsafe {
                d.cmd_copy_buffer(cmd,src.buffer,dst.buffer,&[vk::BufferCopy::default().size(src.bytes)]);
                let b=[vk::MemoryBarrier::default().src_access_mask(vk::AccessFlags::TRANSFER_WRITE).dst_access_mask(vk::AccessFlags::HOST_READ)];
                d.cmd_pipeline_barrier(cmd,vk::PipelineStageFlags::TRANSFER,vk::PipelineStageFlags::HOST,vk::DependencyFlags::empty(),&b,&[],&[]);
            }
            Ok(())
        })?;
        Ok(unsafe {std::slice::from_raw_parts(dst.ptr,src.bytes as usize)}.to_vec())
    }
}


#[cfg(test)]
#[test]
#[ignore = "explicit software or physical Vulkan device and SPIR-V fixture"]
fn exclusive_compute_domain_exact() {
    use std::time::Instant;
    let path=std::env::var_os("VICTORY_VK_DOMAIN_SPV").expect("validated SPIR-V");
    let words=ash::util::read_spv(&mut std::fs::File::open(path).unwrap()).unwrap();
    let mut domain=ComputeDomain::new().expect("explicit Vulkan backend");
    let p=unsafe {domain.pipeline(&words,2,8)}.unwrap();
    assert_eq!(unsafe {domain.pipeline(&words,2,8)}.unwrap(),p);
    const N:usize=65536;
    let source:Vec<u32>=(0..N as u32).map(|i|i.wrapping_mul(65599)^0x12345678).collect();
    let src_bytes:Vec<u8>=source.iter().flat_map(|w|w.to_ne_bytes()).collect();
    let a=domain.allocate((N*4) as u64).unwrap();
    let b=domain.allocate((N*4) as u64).unwrap();
    let c=domain.allocate((N*4) as u64).unwrap();
    let mut other=ComputeDomain::new().unwrap();
    let foreign=other.allocate(4).unwrap();
    let bindings=[a,b];
    let wrong=[a,foreign];
    let root=[(N as u32).to_ne_bytes(),7u32.to_ne_bytes()].concat();
    let next=[(N as u32).to_ne_bytes(),11u32.to_ne_bytes()].concat();
    assert!(unsafe {domain.dispatch(&[Dispatch{pipeline:p,buffers:&wrong,root:&root,groups:[1024,1,1]}])}.is_err());
    let output=[b,c];
    let ops=[Dispatch{pipeline:p,buffers:&bindings,root:&root,groups:[1024,1,1]},
        Dispatch{pipeline:p,buffers:&output,root:&next,groups:[1024,1,1]}];
    let expected:Vec<u8>=source.iter().enumerate().flat_map(|(i,w)|{
        let first=(w^7).wrapping_mul(2654435761).wrapping_add(i as u32);
        (first^11).wrapping_mul(2654435761).wrapping_add(i as u32).to_ne_bytes()
    }).collect();
    domain.upload(a,&src_bytes).unwrap();
    for block in 0..8 {
        let order=if block%2==0 {[0,1,1,0]} else {[1,0,0,1]};
        for (arm,mode) in order.into_iter().enumerate() {
            let start=Instant::now();
            if mode==0 {
                for op in &ops {unsafe {domain.dispatch(std::slice::from_ref(op))}.unwrap();}
            } else {unsafe {domain.dispatch(&ops)}.unwrap();}
            let ns=start.elapsed().as_nanos();
            assert_eq!(domain.read(c).unwrap(),expected);
            println!("VK_DOMAIN_EXACT block={block} arm={arm} mode={mode} ns={ns} output_bytes={} submissions={}",expected.len(),if mode==0 {2}else{1});
        }
    }
    // Record on the already owned Vulkan command buffer. Borrow the
    // existing device and resident buffers; never submit a second queue.
    {
        use ash::vk::Handle;
        let ctx=&domain.context;
        let mut borrowed=unsafe {borrowed::BorrowedDomain::from_raw(
            ctx.instance.handle().as_raw(),ctx.physical.as_raw(),ctx.device.as_ref().unwrap().handle().as_raw()
        )}.unwrap();
        let range=|id| {
            let b=&domain.buffers[&id];
            borrowed::BufferRange{handle:b.buffer.as_raw(),offset:0,bytes:b.bytes}
        };
        let left=[range(a),range(b)];
        let right=[range(b),range(c)];
        let prepared0=unsafe{borrowed.prepare(&words,&left,&root,[1024,1,1])}.unwrap();
        let prepared1=unsafe{borrowed.prepare(&words,&right,&next,[1024,1,1])}.unwrap();
        let mut bad=left;
        bad[0].handle=0;
        assert!(unsafe{borrowed.prepare(&words,&bad,&root,[1024,1,1])}.is_err());
        for block in 0..8 {
            let order=if block%2==0 {[0,1,1,0]} else {[1,0,0,1]};
            for (arm,mode) in order.into_iter().enumerate() {
                let start=Instant::now();
                if mode==0 {
                    unsafe{domain.dispatch(&ops)}.unwrap();
                } else {
                    domain.submit(0,0,|_,cmd,_|{
                        unsafe{prepared0.record(cmd.as_raw());prepared1.record(cmd.as_raw());}
                        Ok(())
                    }).unwrap();
                }
                let ns=start.elapsed().as_nanos();
                assert_eq!(domain.read(c).unwrap(),expected);
                println!("VK_BORROWED_EXACT block={block} arm={arm} mode={mode} ns={ns} output_bytes={}",expected.len());
            }
        }
        // Independently prove reuse activation and that a live lease is not recycled.
        let first=unsafe{borrowed.prepare_with_reuse(&words,&left,&root,[1024,1,1],true)}.unwrap();
        let identity=first.descriptor_identity();
        let simultaneous=unsafe{borrowed.prepare_with_reuse(&words,&right,&next,[1024,1,1],true)}.unwrap();
        assert_ne!(identity,simultaneous.descriptor_identity());
        drop(first);
        let recycled=unsafe{borrowed.prepare_with_reuse(&words,&right,&next,[1024,1,1],true)}.unwrap();
        assert_eq!(identity,recycled.descriptor_identity());
        assert_ne!(recycled.descriptor_identity(),prepared0.descriptor_identity());
        assert_ne!(recycled.descriptor_identity(),prepared1.descriptor_identity());
        drop((recycled,simultaneous));
        // Identical immutable descriptors share a live lease, but changing
        // a range must not mutate any existing recording.
        let shared0=unsafe{borrowed.prepare_with_policy(&words,&left,&root,[1024,1,1],true,true)}.unwrap();
        let shared1=unsafe{borrowed.prepare_with_policy(&words,&left,&next,[1024,1,1],true,true)}.unwrap();
        let distinct=unsafe{borrowed.prepare_with_policy(&words,&right,&next,[1024,1,1],true,true)}.unwrap();
        assert_eq!(shared0.descriptor_identity(),shared1.descriptor_identity());
        assert_ne!(shared0.descriptor_identity(),distinct.descriptor_identity());
        drop(shared1);
        domain.submit(0,0,|_,cmd,_|{
            unsafe{shared0.record(cmd.as_raw());distinct.record(cmd.as_raw());}
            Ok(())
        }).unwrap();
        assert_eq!(domain.read(c).unwrap(),expected);
        drop((shared0,distinct));
        println!("VK_BORROWED_SHARED_EXACT");
        // Compare complete prepare/record/submit/retire, including descriptor updates.
        // Retained original sets must remain unchanged while other sets are recycled.
        let poison=vec![0u8;N*4];
        for block in 0..8 {
            let order=if block%2==0 {[false,true,true,false]} else {[true,false,false,true]};
            for (arm,reuse) in order.into_iter().enumerate(){
                domain.upload(c,&poison).unwrap();
                let start=Instant::now();
                for _ in 0..8 {
                    let p0=unsafe{borrowed.prepare_with_reuse(&words,&left,&root,[1024,1,1],reuse)}.unwrap();
                    let p1=unsafe{borrowed.prepare_with_reuse(&words,&right,&next,[1024,1,1],reuse)}.unwrap();
                    domain.submit(0,0,|_,cmd,_|{
                        unsafe{p0.record(cmd.as_raw());p1.record(cmd.as_raw());}
                        Ok(())
                    }).unwrap();
                    drop((p0,p1));
                }
                let ns=start.elapsed().as_nanos();
                assert_eq!(domain.read(c).unwrap(),expected);
                println!("VK_BORROWED_REUSE_EXACT block={block} arm={arm} reuse={} ns={ns}",u32::from(reuse));
            }
        }
        domain.upload(c,&poison).unwrap();
        domain.submit(0,0,|_,cmd,_|{
            unsafe{prepared0.record(cmd.as_raw());prepared1.record(cmd.as_raw());}
            Ok(())
        }).unwrap();
        assert_eq!(domain.read(c).unwrap(),expected);
        // Prepared descriptor leases remain valid across repeated
        // recordings and are dropped only after every submission is fenced.
    }
    // Same resident buffers and equivalent integer shader, descriptor ABI
    // versus physical device addresses supplied as root data.
    let bda_path=std::env::var_os("VICTORY_VK_DOMAIN_BDA_SPV").expect("validated BDA SPIR-V");
    let bda_words=ash::util::read_spv(&mut std::fs::File::open(bda_path).unwrap()).unwrap();
    let bp=unsafe {domain.pipeline(&bda_words,0,24)}.unwrap();
    let root_address=|src,dst,key:u32| {
        let mut bytes=Vec::new();
        bytes.extend(domain.device_address(src).unwrap().to_ne_bytes());
        bytes.extend(domain.device_address(dst).unwrap().to_ne_bytes());
        bytes.extend((N as u32).to_ne_bytes());
        bytes.extend(key.to_ne_bytes());
        bytes
    };
    let r0=root_address(a,b,7);
    let r1=root_address(b,c,11);
    assert!(domain.device_address(foreign).is_none());
    let bda_ops=[Dispatch{pipeline:bp,buffers:&bindings,root:&r0,groups:[1024,1,1]},
        Dispatch{pipeline:bp,buffers:&output,root:&r1,groups:[1024,1,1]}];
    for block in 0..8 {
        let order=if block%2==0 {[0,1,1,0]} else {[1,0,0,1]};
        for (arm,mode) in order.into_iter().enumerate() {
            let start=Instant::now();
            unsafe {domain.dispatch(if mode==0 {&ops} else {&bda_ops})}.unwrap();
            let ns=start.elapsed().as_nanos();
            assert_eq!(domain.read(c).unwrap(),expected);
            println!("VK_DOMAIN_BDA_EXACT block={block} arm={arm} mode={mode} ns={ns} output_bytes={}",expected.len());
        }
    }
    assert!(domain.release(b));
    assert!(!domain.release(b));
    assert!(domain.device_address(b).is_none());
    assert!(unsafe {domain.dispatch(&ops)}.is_err());
    assert!(unsafe {domain.dispatch(&bda_ops)}.is_err());
    assert!(domain.release(a));
    assert!(domain.release(c));
    assert_eq!(domain.allocated,0);
}

#[cfg(test)]
#[test]
#[ignore="local exact baseline capture and independently mapped SPIR-V"]
fn captured_raw_dispatch_exact(){
    use std::{path::PathBuf,time::Instant};
    let manifest=PathBuf::from(std::env::var_os("VICTORY_VK_CAPTURE_MANIFEST").expect("capture manifest"));
    let spv=PathBuf::from(std::env::var_os("VICTORY_VK_CAPTURE_SPV").expect("validated mapped SPIR-V"));
    let stem=manifest.file_stem().unwrap().to_str().unwrap();
    assert!(stem.bytes().all(|b|b.is_ascii_digit()));
    let dir=manifest.parent().unwrap();
    let text=std::fs::read_to_string(&manifest).unwrap();
    assert!(text.len()<=4096);
    let mut lines=text.lines();
    assert_eq!(lines.next(),Some("victory-vk-capture-v1"));
    let hash=lines.next().unwrap();
    assert_eq!(hash.len(),64);
    assert!(hash.bytes().all(|b|b.is_ascii_hexdigit()));
    let mut shape=lines.next().unwrap().split_whitespace();
    assert_eq!(shape.next(),Some("groups"));
    let groups:[u32;3]=std::array::from_fn(|_|shape.next().unwrap().parse().unwrap());
    assert!(shape.next().is_none()&&groups.iter().all(|&n|n>0&&n<=65535));
    let mut root=lines.next().unwrap().split_whitespace();
    assert_eq!(root.next(),Some("root"));
    let root:Vec<u8>=root.flat_map(|word|u32::from_str_radix(word,16).unwrap().to_le_bytes()).collect();
    assert!(root.len()<=128);
    let mut domain=ComputeDomain::new().unwrap();
    let props=unsafe{domain.context.instance.get_physical_device_properties(domain.context.physical)};
    if std::env::var("VICTORY_VK_REQUIRE_AMD").as_deref()==Ok("1") {
        assert_eq!(props.vendor_id,0x1002,"physical AMD qualification requires AMD");
        assert_eq!(props.device_type,vk::PhysicalDeviceType::DISCRETE_GPU,"physical discrete AMD required");
    }
    let adapter=unsafe{std::ffi::CStr::from_ptr(props.device_name.as_ptr())};
    println!("VK_CAPTURE_DEVICE adapter={adapter:?} vendor={:#x} device={:#x} driver={:#x} type={:?}",props.vendor_id,props.device_id,props.driver_version,props.device_type);
    let mut ids=Vec::new();
    let mut inputs=Vec::new();
    let mut expected=Vec::new();
    let mut spans=Vec::new();
    let mut slots=Vec::new();
    for line in lines{
        let mut f=line.split_whitespace();
        let role=f.next().unwrap();
        assert!(role=="srv"||role=="uav");
        let slot:u8=f.next().unwrap().parse().unwrap();
        assert!(!slots.contains(&(role,slot)));
        slots.push((role,slot));
        let bytes:u64=f.next().unwrap().parse().unwrap();
        let address=u64::from_str_radix(f.next().unwrap(),16).unwrap();
        assert!(f.next().is_none()&&bytes>0&&bytes<=32<<20&&bytes%4==0&&ids.len()<MAX_BINDINGS);
        let end=address.checked_add(bytes).unwrap();
        assert!(!spans.iter().any(|&(a,b)|a<end&&address<b));
        spans.push((address,end));
        let read=|tag:&str|{
            let path=dir.join(format!("{stem}-{tag}-{address:x}-{bytes:x}.bin"));
            assert_eq!(std::fs::metadata(&path).unwrap().len(),bytes);
            std::fs::read(path).unwrap()
        };
        let before=read("pre");
        let after=read("post");
        if role=="srv"{assert_eq!(before,after,"baseline mutated read-only SRV");}
        ids.push(domain.allocate(bytes).unwrap());
        inputs.push(before);
        expected.push(after);
    }
    assert!(slots.iter().any(|&(role,_)|role=="uav"));
    let words=ash::util::read_spv(&mut std::fs::File::open(spv).unwrap()).unwrap();
    let pipeline=unsafe{domain.pipeline(&words,ids.len(),root.len())}.unwrap();
    for replay in 0..3 {
        for (&id,bytes) in ids.iter().zip(&inputs){domain.upload(id,bytes).unwrap();}
        let start=Instant::now();
        unsafe{domain.dispatch(&[Dispatch{pipeline,buffers:&ids,root:&root,groups}])}.unwrap();
        let ns=start.elapsed().as_nanos();
        for (&id,bytes) in ids.iter().zip(&expected){assert_eq!(&domain.read(id).unwrap(),bytes,"capture replay mismatch");}
        println!("VK_CAPTURE_EXACT replay={replay} buffers={} ns={ns}",ids.len());
    }
}
