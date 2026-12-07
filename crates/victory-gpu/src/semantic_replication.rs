//! Native recording for a proven periodic dword replication.
//! No cache allocation, adoption, population or invalidation on a miss.
//! The caller owns semantic recognition and the existing backing leases.

use windows::Win32::Graphics::Direct3D12::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Key {
	pub allocation: u64,
	pub generation: u64,
	pub offset: u64,
	pub count: u32,
	pub period: u32,
}

pub(crate) struct View<'a> {
	pub resource: &'a ID3D12Resource,
	pub allocation: u64,
	pub generation: u64,
	pub offset: u64,
	pub bytes: u64,
}

pub(crate) struct Retained<'a> {
	pub key: Key,
	pub view: View<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Route {
	Original,
	Warm,
	Native(u32),
}

fn extent_valid(view: &View<'_>, bytes: u64) -> bool {
	view.allocation != 0 && view.generation != 0 && view.offset % 4 == 0
		&& bytes != 0 && bytes <= view.bytes && view.offset.checked_add(view.bytes).is_some()
}

fn valid(view: &View<'_>, bytes: u64) -> bool {
	if !extent_valid(view, bytes) { return false; }
	let desc = unsafe { view.resource.GetDesc() };
	desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER
		&& view.offset + view.bytes <= desc.Width
}

fn cold_identity(key: Key, source: &View<'_>, destination: &View<'_>) -> Option<u32> {
	if key.count < 16384 || key.count > 262143 || key.period == 0 || key.period >= key.count
		|| key.allocation != source.allocation || key.generation != source.generation
		|| key.offset != source.offset || !distinct(source, destination) {
		return None;
	}
	let copies = key.count.div_ceil(key.period);
	(copies <= 32 && extent_valid(source, u64::from(key.period)*4)
		&& extent_valid(destination, u64::from(key.count)*4)).then_some(copies)
}

/// Both shadows were proved current, placed buffers by the caller.
/// Their immutable width is cached in Shadow; do not query COM descriptions
/// again on every replication, and never call width for a rejected extent.
/// The generic backend retains its independent dimension and extent checks.
pub(crate) fn route_placed(
	key: Key, source: &View<'_>, destination: &View<'_>,
	widths: impl FnOnce() -> (u64, u64),
) -> Route {
	let Some(copies) = cold_identity(key, source, destination) else { return Route::Original; };
	let (src, dst) = widths();
	if source.offset + source.bytes > src || destination.offset + destination.bytes > dst {
		return Route::Original;
	}
	Route::Native(copies)
}

fn distinct(a: &View<'_>, b: &View<'_>) -> bool {
	use windows::core::Interface;
	a.allocation != b.allocation && a.resource.as_raw() != b.resource.as_raw()
}

/// Only a verified semantic caller can enter this backend. The lease
/// identity covers the *allocation*, not merely the D3D12 resource handle.
/// A cold miss returns the original route without retaining its output.
/// Bounds and alias rejection precede any recording.
pub(crate) fn route(
	key: Key, source: &View<'_>, destination: &View<'_>,
	retained: Option<&Retained<'_>>,
) -> Route {
	// No cold cache population, and no work to validate an ineligible small miss.
	if retained.is_none() && key.count < 16384 { return Route::Original; }
	if key.count == 0 || key.count > 262143 || key.period == 0 || key.period >= key.count
		|| key.allocation != source.allocation || key.generation != source.generation
		|| key.offset != source.offset {
		return Route::Original;
	}
	// A cold small/high-fanout miss must not even query resource descriptions.
	let copies = key.count.div_ceil(key.period);
	let hit = retained.filter(|hit| hit.key == key);
	if hit.is_none() && (key.count < 16384 || copies > 32) {
		return Route::Original;
	}
	let bytes = u64::from(key.count)*4;
	let period_bytes = u64::from(key.period)*4;
	if !distinct(source, destination) || !valid(source, period_bytes) || !valid(destination, bytes) {
		return Route::Original;
	}
	if let Some(hit) = hit {
		if valid(&hit.view, bytes) && distinct(&hit.view, destination)
			&& distinct(&hit.view, source) {
			return Route::Warm;
		}
	}
	// D3D12 has no multi-region buffer copy. Do not copy thousands of tiny
	// regions, and do not route Fill or Copy (separate owners).
	if key.count >= 16384 && copies <= 32 {
		Route::Native(copies)
	} else {
		Route::Original
	}
}

/// Record the actual backend commands, or return Original with zero effects.
///
/// Safety: the caller proved the complete guest shader semantics and direct
/// dispatch shape, no observer or pending alias/producer, and checked current
/// mapping/generation. All supplied views have fence-owned backing leases.
/// Source/retained are already COPY_SOURCE, destination COPY_DEST; the caller
/// is responsible for preserving the original state transitions and writes.
/// Retained is an existing immutable completed output, never a request to
/// populate a cache. No ownership may be transferred on a miss.
pub(crate) unsafe fn record(
	list: &ID3D12GraphicsCommandList, key: Key,
	source: &View<'_>, destination: &View<'_>, retained: Option<&Retained<'_>>,
) -> Route {
	let route = route(key, source, destination, retained);
	unsafe { record_selected(list,key,source,destination,retained,route) };
	route
}

/// Record a previously admitted immutable route. The caller must retain
/// the exact views and uphold the same safety contract as record().
pub(crate) unsafe fn record_selected(
	list: &ID3D12GraphicsCommandList, key: Key,
	source: &View<'_>, destination: &View<'_>, retained: Option<&Retained<'_>>,
	route: Route,
) {
	match route {
		Route::Original => {}
		Route::Warm => {
			let hit = retained.expect("admitted retained output");
			unsafe { list.CopyBufferRegion(destination.resource, destination.offset,
				hit.view.resource, hit.view.offset, u64::from(key.count)*4) };
		}
		Route::Native(copies) => {
			let mut written = 0u32;
			for _ in 0..copies {
				let words = (key.count-written).min(key.period);
				unsafe { list.CopyBufferRegion(destination.resource, destination.offset+u64::from(written)*4,
					source.resource, source.offset, u64::from(words)*4) };
				written += words;
			}
			debug_assert_eq!(written, key.count);
		}
	}
}

// Enhanced barriers permit disjoint self-copy of a buffer. Never use
// this route with legacy-only support or different/unproven backing.
// https://microsoft.github.io/DirectX-Specs/d3d/D3D12EnhancedBarriers.html#self-resource-copy
#[cfg(test)]
pub(crate) fn doubling_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||std::env::var_os("VICTORY_REPLICATION_DOUBLING").is_some_and(|v|v=="1"))
}

#[cfg(test)]
pub(crate) fn doubling_list(device:&ID3D12Device,list:&ID3D12GraphicsCommandList)->Option<ID3D12GraphicsCommandList7>{
    use windows::core::Interface;
    if !doubling_enabled(){return None;}
    static SUPPORTED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if !*SUPPORTED.get_or_init(||{
        let mut options=D3D12_FEATURE_DATA_D3D12_OPTIONS12::default();
        unsafe{device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS12,
            (&raw mut options).cast(),std::mem::size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS12>() as u32)}.is_ok()
            && options.EnhancedBarriersSupported.as_bool()
    }){return None;}
    list.cast().ok()
}

// The caller has already proved source/destination physical disjointness,
// contiguous destination mapping, exact resource extent, leases, and waits.
// Each doubling reads only the prefix produced by the preceding copy.
#[cfg(test)]
pub(crate) unsafe fn record_doubled(list:&ID3D12GraphicsCommandList7,key:Key,source:&View<'_>,destination:&View<'_>){
    let period=u64::from(key.period)*4;
    let bytes=u64::from(key.count)*4;
    debug_assert!(period>0 && period<bytes);
    unsafe{list.CopyBufferRegion(destination.resource,destination.offset,source.resource,source.offset,period);}
    let mut written=period;
    while written<bytes{
        let sync=[D3D12_GLOBAL_BARRIER{
            SyncBefore:D3D12_BARRIER_SYNC_COPY,
            SyncAfter:D3D12_BARRIER_SYNC_COPY,
            AccessBefore:D3D12_BARRIER_ACCESS_COPY_DEST,
            AccessAfter:D3D12_BARRIER_ACCESS_COPY_SOURCE|D3D12_BARRIER_ACCESS_COPY_DEST,
        }];
        let chunk=written.min(bytes-written);
        unsafe{
            list.Barrier(&[D3D12_BARRIER_GROUP{
                Type:D3D12_BARRIER_TYPE_GLOBAL,
                NumBarriers:1,
                Anonymous:D3D12_BARRIER_GROUP_0{pGlobalBarriers:sync.as_ptr()},
            }]);
            list.CopyBufferRegion(destination.resource,destination.offset+written,
                destination.resource,destination.offset,chunk);
        }
        written+=chunk;
    }
    debug_assert_eq!(written,bytes);
}

// The exact recognized shader writes 64 dwords per guest group. Replace
// four adjacent lanes with one vector, preserving group coverage and tails.
const VECTOR_SOURCE:&str=r#"
#define RS "SRV(t0), UAV(u0), RootConstants(num32BitConstants=1,b0)"
cbuffer Params : register(b0) { uint vectors; }
ByteAddressBuffer src : register(t0);
RWByteAddressBuffer dst : register(u0);
[RootSignature(RS)]
[numthreads(64,1,1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (id.x < vectors) {
        uint at = id.x * 16;
        dst.Store4(at,src.Load4(at & 4095u));
    }
}
"#;

pub(crate) fn vector_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||std::env::var_os("VICTORY_REPLICATION_VECTOR").is_some_and(|v|v=="1"))
}

pub(crate) fn packet_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||std::env::var_os("VICTORY_REPLICATION_PACKET").is_some_and(|v|v=="1"))
}

pub(crate) struct VectorKernel{
    root:ID3D12RootSignature,
    pso:ID3D12PipelineState,
    packet:Option<ID3D12CommandSignature>,
}

// https://microsoft.github.io/DirectX-Specs/d3d/IndirectDrawing.html
// Root arguments and dispatch dimensions are tightly packed in order.
// Keep 64-bit addresses naturally aligned and all bytes initialized.
fn packet_words(groups:u32,src:u64,dst:u64)->[u32;8]{
    [src as u32,(src>>32) as u32,dst as u32,(dst>>32) as u32,
        groups*16,groups.div_ceil(4),1,1]
}

fn make_vector_packet(device:&ID3D12Device,root:&ID3D12RootSignature)->Option<ID3D12CommandSignature>{
    let mut args=[D3D12_INDIRECT_ARGUMENT_DESC::default();4];
    args[0].Type=D3D12_INDIRECT_ARGUMENT_TYPE_SHADER_RESOURCE_VIEW;
    args[0].Anonymous.ShaderResourceView=D3D12_INDIRECT_ARGUMENT_DESC_0_3{RootParameterIndex:0};
    args[1].Type=D3D12_INDIRECT_ARGUMENT_TYPE_UNORDERED_ACCESS_VIEW;
    args[1].Anonymous.UnorderedAccessView=D3D12_INDIRECT_ARGUMENT_DESC_0_4{RootParameterIndex:1};
    args[2].Type=D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT;
    args[2].Anonymous.Constant=D3D12_INDIRECT_ARGUMENT_DESC_0_1{
        RootParameterIndex:2,DestOffsetIn32BitValues:0,Num32BitValuesToSet:1};
    args[3].Type=D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH;
    let desc=D3D12_COMMAND_SIGNATURE_DESC{
        ByteStride:32,NumArgumentDescs:args.len() as u32,pArgumentDescs:args.as_ptr(),NodeMask:0};
    let mut sig=None;
    // Indirect root parameters must appear in ascending root order.
    // Keep the 64-bit addresses first and match the actual root layout.
    if let Err(error)=unsafe{device.CreateCommandSignature(&desc,root,&mut sig)}{
        tracing::warn!(%error,"replication indirect signature refused");
        #[cfg(test)]
        eprintln!("DR50_PACKET_SIGNATURE_ERROR {error}");
        return None;
    }
    #[cfg(test)]
    eprintln!("DR50_PACKET_SIGNATURE_CREATED {}",sig.is_some());
    sig
}

#[cfg(test)]
#[test]
fn dr49_vector_packet_layout(){
    let mut cases=0;
    for groups in 256..=512{
        for (src,dst) in [(0x123456789ab0,0x76543210fed0),(0x100000000,0x200000000),(0xfffffff0,0x100000010)]{
            let words=packet_words(groups,src,dst);
            assert_eq!(u64::from(words[0])|(u64::from(words[1])<<32),src);
            assert_eq!(u64::from(words[2])|(u64::from(words[3])<<32),dst);
            assert_eq!(words[4],groups*16);
            assert_eq!(&words[5..],&[groups.div_ceil(4),1,1]);
            assert_eq!(std::mem::size_of_val(&words),32);
            cases+=1;
        }
    }
    println!("DR49_VECTOR_PACKET_LAYOUT_EXACT cases={cases}");
}

// SAFETY: immutable D3D12 device children are free-threaded.
unsafe impl Send for VectorKernel{}
unsafe impl Sync for VectorKernel{}

// The host device is process-owned. The immutable PSO and root signature
// live for every recorded/submitted list; no per-dispatch COM clone.
pub(crate) fn vector_kernel(device:&ID3D12Device)->Option<&'static VectorKernel>{
    use windows::Win32::Graphics::Direct3D::{Fxc::D3DCompile,ID3DBlob};
    use windows::core::s;
    static KERNEL:std::sync::OnceLock<Option<VectorKernel>>=std::sync::OnceLock::new();
    KERNEL.get_or_init(||{
        let mut code:Option<ID3DBlob>=None;
        let mut errors:Option<ID3DBlob>=None;
        unsafe{
            D3DCompile(VECTOR_SOURCE.as_ptr().cast(),VECTOR_SOURCE.len(),s!("replication vector"),
                None,None,s!("main"),s!("cs_5_1"),0,0,&mut code,Some(&mut errors)).ok()?;
            let code=code?;
            let bytes=std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(),code.GetBufferSize());
            let root:ID3D12RootSignature=device.CreateRootSignature(0,bytes).ok()?;
            let pso=device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC{
                pRootSignature:std::mem::transmute_copy(&root),
                CS:D3D12_SHADER_BYTECODE{pShaderBytecode:bytes.as_ptr().cast(),BytecodeLength:bytes.len()},
                ..Default::default()
            }).ok()?;
            let packet=if packet_enabled(){make_vector_packet(device,&root)}else{None};
            Some(VectorKernel{root,pso,packet})
        }
    }).as_ref()
}

// Only after complete admission and the normal source/destination leases.
// Exact range and 16-byte alignment make the unbounded root descriptors
// safe: the shader can read only the 4KiB period and write the proved range.
pub(crate) unsafe fn record_vector(list:&crate::host::HostList,kernel:&VectorKernel,
    groups:u32,src_gpu:u64,dst_gpu:u64){
    debug_assert!((256..=512).contains(&groups) && (src_gpu|dst_gpu)&15==0);
    // Scratch is owned by this list until retirement, remains GENERIC_READ
    // and is unique per recorded dispatch (including replay). No CPU
    // writes to guest memory or reuse of a live argument packet.
    let packet=kernel.packet.as_ref().and_then(|signature|{
        let Some((buffer,offset,at))=list.scratch_at(32) else{
            #[cfg(test)]
            eprintln!("DR50_PACKET_SCRATCH_REFUSED");
            return None;
        };
        let words=packet_words(groups,src_gpu,dst_gpu);
        unsafe{std::ptr::copy_nonoverlapping(words.as_ptr().cast::<u8>(),at,32);}
        Some((signature,buffer,offset))
    });
    let vectors=groups*16;
    unsafe{
        list.list.SetComputeRootSignature(&kernel.root);
        list.list.SetPipelineState(&kernel.pso);
        if let Some((signature,buffer,offset))=packet{
            list.list.ExecuteIndirect(signature,1,&buffer,offset,None::<&ID3D12Resource>,0);
            #[cfg(test)]
            STATE_TEST_PACKET_HITS.set(STATE_TEST_PACKET_HITS.get()+1);
        }else{
            // Unsupported signature or exhausted scratch: same direct
            // vector route, not a partially recorded native command.
            list.list.SetComputeRoot32BitConstant(2,vectors,0);
            list.list.SetComputeRootShaderResourceView(0,src_gpu);
            list.list.SetComputeRootUnorderedAccessView(1,dst_gpu);
            list.list.Dispatch(groups.div_ceil(4),1,1);
        }
    }
}

#[cfg(test)]
#[test]
fn dr44_vector_index_exact(){
    let mut exact=0u64;
    for groups in 256..=512u32{
        let count=groups*64;
        let mut seen=vec![0u8;count as usize];
        for thread in 0..groups.div_ceil(4)*64{
            if thread>=groups*16{continue;}
            for lane in 0..4{
                let word=thread*4+lane;
                let source=((thread*16)&4095)/4+lane;
                assert_eq!(source,word%1024);
                seen[word as usize]+=1;
                exact+=1;
            }
        }
        assert!(seen.iter().all(|&writes|writes==1));
    }
    println!("DR44_VECTOR_INDEX_EXACT words={exact}");
}

// A full-group, fixed-period kernel. Match every instruction and the
// complete resource layout, not merely a hash or a store/load count.
pub(crate) const PERIOD: u32 = 1024;

// Only the synthetic WARP fixture supplies placement availability. Real
// D3D12 placed resources, physical range tracking, bound descriptors,
// current shadow identities and the production recorder remain mandatory.
#[cfg(test)]
thread_local! {
    pub(crate) static STATE_TEST_ON: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    pub(crate) static STATE_TEST_PLACED: std::cell::Cell<Option<(u64,u64,u64)>> = const { std::cell::Cell::new(None) };
    pub(crate) static STATE_TEST_HITS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    pub(crate) static STATE_TEST_DEFERRED:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
    pub(crate) static STATE_TEST_ROOT_RESOLVES:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
    pub(crate) static STATE_TEST_DEFERRED_FALLBACK:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
    pub(crate) static STATE_TEST_CAPTURES:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
    pub(crate) static STATE_TEST_PACKET_HITS:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
    pub(crate) static STATE_TEST_VECTOR_HITS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    pub(crate) static STATE_TEST_DOUBLING_HITS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    pub(crate) static STATE_TEST_REFUSAL: std::cell::Cell<&'static str> = const { std::cell::Cell::new("not attempted") };
    pub(crate) static STATE_TEST_CANON: std::cell::Cell<Option<[(u64,u64,u64);2]>> = const { std::cell::Cell::new(None) };
}

#[inline]
pub(crate) fn refuse(_reason:&'static str)->bool {
    #[cfg(test)]
    STATE_TEST_REFUSAL.set(_reason);
    false
}

pub(crate) fn enabled() -> bool {
    #[cfg(test)]
    if let Some(on)=STATE_TEST_ON.get() { return on; }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_NATIVE_SEMANTIC_REPLICATION").is_some_and(|v| v=="1"))
}

pub(crate) fn placement_available(src:u64,src_len:u64,dst:u64,dst_len:u64) -> bool {
    #[cfg(test)]
    if STATE_TEST_PLACED.get().is_some_and(|(s,d,n)| src==s && dst==d && src_len==4096 && dst_len<=n) {
        return true;
    }
    crate::um::placeable(src,src_len) && crate::um::placeable(dst,dst_len)
}
// The root constants actually submitted by the normal canonical bind.
#[derive(Default)]
pub(crate) struct CanonicalBinding {
    pub addresses: Option<[u64;2]>,
    pub destination_id: Option<u64>,
    pub deferred: Option<(u32, u32, [u32; 64])>,
}

impl CanonicalBinding {
    pub(crate) fn capture(&mut self, host:&victory_shader::emit::HostShader, values:&[u32]) {
        #[cfg(test)]
        STATE_TEST_CAPTURES.set(STATE_TEST_CAPTURES.get()+1);
        use victory_shader::{RootType,emit::USER_ROOT_ADDRESS};
        self.addresses=None;
        self.destination_id=None;
        if !host.root_srvs.is_empty() || !host.root_uavs.is_empty()
            || !host.root_cbvs.is_empty() || !host.root_indexed_views.is_empty()
            || !host.samplers.is_empty() || !host.static_samplers.is_empty() {return;}
        let mut words=[0u32;4];
        let mut mask=0u32;
        for u in &host.user_data {
            let RootType::Other(kind)=u.root else{return;};
            if u.slot>1 || !(USER_ROOT_ADDRESS..=USER_ROOT_ADDRESS+1).contains(&kind){return;}
            let n=usize::from(u.slot)*2+(kind-USER_ROOT_ADDRESS) as usize;
            if mask & (1<<n)!=0{return;}
            let Some(&word)=values.get(u.index as usize) else{return;};
            words[n]=word;
            mask|=1<<n;
        }
        if mask==15 {
            self.addresses=Some([u64::from(words[0])|(u64::from(words[1])<<32),
                u64::from(words[2])|(u64::from(words[3])<<32)]);
        }
    }
}

// WARP supplies actual canonical GPU descriptors but has no RADV UM coverage.
#[cfg(test)]
fn fixture_gpu(address:u64,len:u64)->Option<u64>{
    STATE_TEST_CANON.get()?.into_iter().find_map(|(base,bytes,gpu)| {
        let offset=address.checked_sub(base)?;
        (offset.checked_add(len)?<=bytes).then(||gpu+offset)
    })
}
pub(crate) fn root_covered(address:u64)->bool {
    #[cfg(test)]
    if fixture_gpu(address,4).is_some(){return true;}
    crate::um::covers(address,4)
}

pub(crate) fn canonical_view(address:u64,len:u64,shadow:&crate::shadow::Shadow)->bool {
    use victory_shader::emit::{records,RECORDS_SPACE,RECORDS_CHUNKS};
    let first=records();
    if first==0 || len==0 || !shadow.in_place() || shadow.offset_in(address).is_none(){return false;}
    let Some(delta)=address.checked_sub(u64::from(RECORDS_SPACE)) else{return false;};
    let chunk=delta>>31;
    let offset=delta&0x7fff_ffff;
    if chunk>=u64::from(RECORDS_CHUNKS) || offset.checked_add(len).is_none_or(|end|end>1u64<<31)
        || shadow.offset(address)!=offset || shadow.left(address)<len{return false;}
    #[cfg(test)]
    let gpu=fixture_gpu(address,len).or_else(||crate::um::gpu_at(address,len));
    #[cfg(not(test))]
    let gpu=crate::um::gpu_at(address,len);
    if gpu!=Some(shadow.gpu(address)){return false;}
    // Canon::show publishes both reserved SRV/UAV views for the same
    // immutable UM mirror. These slots have no HostHeap::kept entry.
    crate::records::canon().matches_mirror(chunk as usize,&shadow.buffer,offset+len)
}

const WORDS: [u32; 14] = [
	0x8F08_8806, // s_lshl_b32 s8, s6 (group x), 8
	0x3404_0082, // v_lshlrev_b32 v2, 2, v0
	0x4A04_0408, // v_add_nc_u32 v2, s8, v2
	0x3606_04FF, 4095, // v_and_b32 v3, 4095, v2
	0xDC30_8000, 0x0100_0003, // global_load_dword v1, v3, s[0:1]
	0xBE86_03FF, 0x0010_0000, // s_mov_b32 s6, byte bound
	0xBE87_03FF, 0x3101_6FAC, // s_mov_b32 s7, raw descriptor flags
	0xBF8C_0070, // s_waitcnt vmcnt(0) lgkmcnt(0)
	0xE070_1000, 0x8001_0102, // buffer_store_dword v1, v2, s[4:7], 0 offen
];
pub(crate) fn matches(programs: &[victory_shader::NativeProgram]) -> bool {
	use victory_shader::{HwStage, RootParam, RootType, UsedResource, ResourceType};
	use victory_shader::native::StageIo;
	let [p] = programs else { return false; };
	let StageIo::Cs(cs) = &p.io else { return false; };
	let root = |slot,user_data| RootParam {root:RootType::Descriptor,table_offset_dwords:0,
		sgprs:2,base_register:0,user_data,slot};
	let used = |kind,slot,user_data| UsedResource {kind,root:RootType::Descriptor,
		table_offset_dwords:0,lower_bound:0,stride:1,dwords:4,user_data,slot};
	p.stage == HwStage::Cs && !p.wave64 && p.vgprs == 4
		&& cs.rsrc2 == (6 << 1 | 1 << 7) && cs.threads == [64,1,1]
		&& p.layout.as_slice() == [root(0,0),root(1,4)]
		&& p.used.as_slice() == [used(ResourceType::Srv,0,0),used(ResourceType::Uav,1,4)]
		&& p.code.len() == (WORDS.len()+1)*4
		&& p.code.chunks_exact(4).zip(WORDS.into_iter().chain([0xBF81_0000]))
			.all(|(b,w)| b == w.to_le_bytes())
}

#[cfg(test)]
pub(crate) fn fixture_native() -> victory_shader::NativeProgram {
	use victory_shader::{NativeProgram,HwStage,RootParam,RootType,UsedResource,ResourceType};
	use victory_shader::native::{StageIo,ComputeIo};
	let root = |slot,user_data| RootParam {root:RootType::Descriptor,table_offset_dwords:0,
		sgprs:2,base_register:0,user_data,slot};
	let used = |kind,slot,user_data| UsedResource {kind,root:RootType::Descriptor,
		table_offset_dwords:0,lower_bound:0,stride:1,dwords:4,user_data,slot};
	NativeProgram {stage:HwStage::Cs,wave64:false,vgprs:4,
		layout:vec![root(0,0),root(1,4)],used:vec![used(ResourceType::Srv,0,0),used(ResourceType::Uav,1,4)],
		io:StageIo::Cs(ComputeIo{rsrc2:6<<1|1<<7,threads:[64,1,1]}),
		code:WORDS.into_iter().chain([0xBF81_0000]).flat_map(u32::to_le_bytes).collect()}
}

#[cfg(test)]
#[test]
fn dr34_replication_identity() {
	let p = fixture_native();
	assert!(matches(std::slice::from_ref(&p)));
	let decoded=victory_shader::gfx10::decode(&p.code).unwrap();
	assert_eq!(decoded.iter().map(|i|i.name().unwrap()).collect::<Vec<_>>(),
		["s_lshl_b32","v_lshlrev_b32","v_add_nc_u32","v_and_b32","global_load_dword",
		 "s_mov_b32","s_mov_b32","s_waitcnt","buffer_store_dword","s_endpgm"]);
	for i in 0..p.code.len() {
		let mut altered=p.clone(); altered.code[i]^=1; assert!(!matches(&[altered]));
	}
	let mut altered=p.clone(); altered.used[1].slot=2; assert!(!matches(&[altered]));
	assert!(!matches(&[p.clone(),p]));
	println!("DR34_REPL_IDENTITY_EXACT");
}
