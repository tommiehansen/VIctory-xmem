// SPDX-License-Identifier: GPL-3.0-or-later
//! Reference pager/pieces ABI, iceboerg00/larp-amd 52b27468.
//! Mandy #152 / a02f9164 is retained as a historical compatibility reference.
//! No hook installation yet: shared CREATE/LOCK/root setters must be
//! coordinated with existing owners rather than installed twice.
use crate::semantic_detour::{Patch, Site};

/// The build the table is for (1.0.2.1, by the first half of the BLAKE3 of
/// its executable).
pub const BUILD: &str = crate::root_sizes::BUILD_HASH;

/// Four pushes (r15, r14, r13, r12).
const FOUR_PUSHES: &str = "e1eb1ca684404cc7b0f3385d7725c2675f6f0af8917f757a7fdd72b02d6777b5";
/// Three pushes (r15, r14, r13).
const THREE_PUSHES: &str = "3d55bbeaa91b99fa1f77dc3760e16341f2c05e8b8fa53ad4b9eae157f11b439a";
/// Four pushes (r14, rsi, rdi, rbx).
const FOUR_SHORT_PUSHES: &str = "5fd475451c47f0c5acf3fc5659256478e10ff502a00080a91812511445c5038a";
/// Three pushes (r15, r14, rsi).
const THREE_SHORT_PUSHES: &str = "d3054988057827112789262b7a10bc61c8c6ed72a3f6ef7ae7f4bfab90de3b1a";

/// `xmem_pager_init(window size, pool size) -> bool`, detoured: it runs as
/// it was (the windows, the pool of physical pages, the copy queue: the
/// title's mip streaming keeps them), then the arena and the pieces'
/// address range are reserved beside its windows.
pub const PAGER_INIT: Site = Site { at: 0x1E6_C110, len: 8, hash: FOUR_PUSHES, rip_relative: &[] };
/// `xmem_pager_alloc_resource_map(commands, map) -> bool`, replaced.
pub const ALLOC_MAP: Site = Site { at: 0x14_C640, len: 5, hash: FOUR_SHORT_PUSHES, rip_relative: &[] };
/// `xmem_pager_free_resource_map(commands, map)`, replaced.
pub const FREE_MAP: Site = Site { at: 0x4F8_ED40, len: 6, hash: THREE_PUSHES, rip_relative: &[] };
/// `xmem_pager_span_encode(address, size) -> span`, detoured: an address
/// of the arena or of a piece has no span of pool pages (0: the read names
/// its destination by address); others are the title's.
pub const SPAN_ENCODE: Site = Site { at: 0x4FF_D920, len: 5, hash: FOUR_SHORT_PUSHES, rip_relative: &[] };

/// `xmem_readback_item_alloc_dest_q(item) -> size`, replaced together with
/// the single-window pager; six pushes (r15, r14, rsi, rdi, rbp, rbx).
pub const ITEM_COPY: Site = Site { at: 0x97_9650, len: 7, hash: "f48b142acdb1234e1c550077a016e853968d4467db77e305b1d67f9d336d5ef3", rip_relative: &[] };
pub const ITEM_FREE: Site = Site { at: 0x1F7_9130, len: 5, hash: "688a4227070969424c75f0a25532a498f39eb0365a47f67325c97781706004ad", rip_relative: &[] };
pub const READBACK_DEST: Site = Site { at: 0x97_99E0, len: 8, hash: "76d1e71ce9e45dedfb57764dcc4c5b9456790bbe482252c548f46052dfdee99a", rip_relative: &[] };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadbackCalls {
    pub substitute: usize,
    pub blocks: usize,
    pub bits: usize,
    pub getter: usize,
    pub set_getter: usize,
    pub copy_wanted: usize,
    pub new16: usize,
    pub plain_size: usize,
}

pub const READBACK_CALLS: ReadbackCalls = ReadbackCalls {
    substitute: 0x248_4B20, blocks: 0x515_1F10, bits: 0x4D9_F3C0,
    getter: 0x97_9BC0, set_getter: 0x19_C380, copy_wanted: 0x4F6_68F0,
    new16: 0x4F9_7130, plain_size: 0x97_9820,
};

/// `gbuf_create_resource(buffer, init) -> byte`, replaced.
pub const CREATE: Site = crate::semantic_events::CREATE;
/// `tex_lock(lock) -> byte`, replaced.
pub const LOCK: Site = crate::semantic_events::LOCK;
/// The graphics and compute root view setters, replaced (the same sites
/// `crate::root_sizes` detours otherwise: never both).
pub const GRAPHICS_ROOT_VIEW: Site = crate::root_sizes::GRAPHICS.site;
pub const COMPUTE_ROOT_VIEW: Site = crate::root_sizes::COMPUTE.site;
/// `xmem_bvh_title_geometry_from_drawable_q(out, geometry, opaque, own
/// format)`, replaced.
pub const BVH_GEOMETRY: Site = Site { at: 0x4EE_0430, len: 5, hash: THREE_SHORT_PUSHES, rip_relative: &[] };
/// `gbuf_uav_alias_slot_create_q(slot, key, source) -> byte`, replaced.
pub const UAV_ALIAS: Site = Site { at: 0x6E_B570, len: 5, hash: FOUR_SHORT_PUSHES, rip_relative: &[] };
/// The three functions that write a vertex-buffer editor copy's vertices
/// (`gbuf_vertex_copy_fill_q`, `gbuf_vertex_copy_fill_from_editor_q`,
/// `gbuf_vertex_copy_fill_b_q`), detoured: after each, the copy's bytes go
/// up into its piece again.
pub const FILLS: [Site; 3] = [
    Site { at: 0x9B_1CC0, len: 8, hash: FOUR_PUSHES, rip_relative: &[] },
    Site { at: 0xF8_33E0, len: 8, hash: FOUR_PUSHES, rip_relative: &[] },
    Site { at: 0x336_1680, len: 8, hash: FOUR_PUSHES, rip_relative: &[] },
];

/// `mov rdx, [rax+18h]`, read as `[rax+38h]`.
const RAX: &str = "68be128b835f298ec8e661cac49819fed4eeaddd1f23fd5608b10301aa6024c4";
/// `mov rdx, [r9+18h]`.
const R9: &str = "336f504d4d63f32711cd4f280759bbdb4708bf58055cbd4664700d6a42f047bc";
/// `mov rdx, [rsi+18h]`.
const RSI: &str = "e80021e4866f6dc0d10d8bba4930bf47227330fcfb7e0d6cb130a6c3af67c93d";
/// `mov rdx, [r15+18h]`.
const R15: &str = "65df3699478d059e36a147aa2c01424fbabbecb0b66d00c4ded0a2f8f83e0d8a";
/// `mov rdx, [rdi+18h]`.
const RDI: &str = "e20b58dc3cb9404f857f2c219904a94b45e9b23370273d37a52d52eb200b7c74";
/// `mov rdx, [r12+18h]` (a SIB byte: the displacement at +4).
const R12: &str = "a1462f2d03f8b8b347202740110649dea58cdf7aea940c9c2ffa05a126582437";

/// The thirteen loads of a buffer object's memory (+0x18) as the address
/// handed to a root view setter, each made to load its GPU address (+0x38)
/// instead: the same instruction with the displacement 0x38.
pub const LOADS: [Patch; 13] = [
    Patch { at: 0x3_3EF9, len: 4, hash: RAX, new: &[0x48, 0x8B, 0x50, 0x38] },
    Patch { at: 0x3_433E, len: 4, hash: R9, new: &[0x49, 0x8B, 0x51, 0x38] },
    Patch { at: 0x9D_3995, len: 4, hash: RAX, new: &[0x48, 0x8B, 0x50, 0x38] },
    Patch { at: 0xEF_5F6F, len: 4, hash: RAX, new: &[0x48, 0x8B, 0x50, 0x38] },
    Patch { at: 0x142_01C5, len: 4, hash: RSI, new: &[0x48, 0x8B, 0x56, 0x38] },
    Patch { at: 0x39D_B069, len: 4, hash: R15, new: &[0x49, 0x8B, 0x57, 0x38] },
    Patch { at: 0x39D_B2F6, len: 4, hash: RDI, new: &[0x48, 0x8B, 0x57, 0x38] },
    Patch { at: 0x3A0_0EFC, len: 4, hash: RAX, new: &[0x48, 0x8B, 0x50, 0x38] },
    Patch { at: 0x43C_5937, len: 5, hash: R12, new: &[0x49, 0x8B, 0x54, 0x24, 0x38] },
    Patch { at: 0x4B9_5C27, len: 4, hash: RDI, new: &[0x48, 0x8B, 0x57, 0x38] },
    Patch { at: 0x4E9_6CBB, len: 4, hash: RAX, new: &[0x48, 0x8B, 0x50, 0x38] },
    Patch { at: 0x4F8_01C6, len: 4, hash: RAX, new: &[0x48, 0x8B, 0x50, 0x38] },
    Patch { at: 0x325_A33B, len: 4, hash: RAX, new: &[0x48, 0x8B, 0x50, 0x38] },
];

/// Where the title keeps the pager's lock and counters and its windows,
/// by offset in the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pager {
    /// `g_xmem_pager_lock` and the functions that take and give it
    /// (`fn(&lock)`).
    pub lock: usize,
    pub lock_fn: usize,
    pub unlock_fn: usize,
    /// `g_mem_stream_pool_used`, `g_mem_stream_pool_budget` (eight bytes
    /// each), `g_mem_stream_starved` (a byte), the used count's peak (eight
    /// bytes).
    pub used: usize,
    pub budget: usize,
    pub starved: usize,
    pub peak: usize,
    pub categories: usize,
    /// The windows the boot reserved and their size (`xmem_init_memtype_heaps`).
    pub prereserved: usize,
    pub prereserved_size: usize,
    /// Window A's base (the processor's), the windows' size, window B's
    /// base (the card's).
    pub window_a: usize,
    pub window_size: usize,
    pub window_b: usize,
}

pub const PAGER: Pager = Pager {
    lock: 0x71B_FAD8,
    lock_fn: 0x4B40,
    unlock_fn: 0x4D9_DAB0,
    used: 0x98D_26D8,
    budget: 0x9C3_E060,
    starved: 0x98D_26D0,
    peak: 0x75D_DB98,
    categories: 0x98D_26E0,
    prereserved: 0x71B_F970,
    prereserved_size: 0x71B_F980,
    window_a: 0x9E1_DAC0,
    window_size: 0x9E1_DAC8,
    window_b: 0x9E1_DAD0,
};

/// The title functions the pieces' replacements call, by offset in the
/// image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Calls {
    /// `xmem_alloc_gpu_memory(gpu kind, cpu kind, size, align) -> memory`.
    pub alloc_gpu_memory: usize,
    /// `xmem_free_gpu_memory(cpu kind, memory)`.
    pub free_gpu_memory: usize,
    /// `gbuf_wants_d3d_resource(buffer) -> byte`.
    pub wants_d3d_resource: usize,
    /// `rdev_check_hresult_fatal_q(hr)`.
    pub check_hresult: usize,
    /// `desc_view_pool_alloc_thunk(out)`: a slot of the view pool.
    pub view_pool_alloc: usize,
    /// `gctx_transient_page_release_ref(context, page) -> byte`.
    pub transient_page_release: usize,
    /// `tex_get_plane_layout_cached(out, desc, bind, swizzle, plane)`.
    pub plane_layout: usize,
    /// `d3dx_format_bits_per_element_q(format) -> bits`.
    pub bits_per_element: usize,
    /// `gbuf_new_rw(count, stride, cpu kind, init, bind, gpu kind, format,
    /// format2, owner) -> buffer`.
    pub new_rw: usize,
    /// `gbuf_uav_alias_slot_make_views_q(views, buffer)`, the views'
    /// release, `gbuf_release_q(buffer)`.
    pub alias_make_views: usize,
    pub alias_views_release: usize,
    pub buffer_release: usize,
}

/// The pieces' numbers: the calls, the globals and the recording contexts'
/// fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pieces {
    pub calls: Calls,
    /// `g_rdev_device` (its method +0x428 makes a resource at an address),
    /// `g_rdev_device_main` (byte +0x18: its method +0x88 writes a constant
    /// view record), the resource interface's identifier, the buffer
    /// description's shape qword.
    pub device: usize,
    pub device_main: usize,
    pub resource_iid: usize,
    pub buffer_desc: usize,
    /// The vtables of a buffer placed in a streamed resource and of a
    /// vertex buffer (for the counts by kind).
    pub placed_vtable: usize,
    pub vertex_vtable: usize,
    /// In the graphics context: the root view's address and size, the dirty
    /// byte (bit 0x10), the transient page whose reference the setter lets
    /// go. In the compute context: the address, the size, the dirty byte.
    pub graphics_address_at: usize,
    pub graphics_size_at: usize,
    pub graphics_dirty_at: usize,
    pub graphics_page_at: usize,
    pub compute_address_at: usize,
    pub compute_size_at: usize,
    pub compute_dirty_at: usize,
}

pub const PIECES: Pieces = Pieces {
    calls: Calls {
        alloc_gpu_memory: 0x247_4690,
        free_gpu_memory: 0x10_86B0,
        wants_d3d_resource: 0x55A_C2B0,
        check_hresult: 0x4E9_B660,
        view_pool_alloc: 0x6_DE60,
        transient_page_release: 0x4DA_9F50,
        plane_layout: 0x512_1980,
        bits_per_element: 0x4D9_F3C0,
        new_rw: 0x6E_BAA0,
        alias_make_views: 0x6E_B6B0,
        alias_views_release: 0x119_0230,
        buffer_release: 0x4FA_F600,
    },
    device: 0x75D_F048,
    device_main: 0x875_9D00,
    resource_iid: 0x63F_A690,
    buffer_desc: 0x615_C080,
    placed_vtable: 0x61E_0350,
    vertex_vtable: 0x65F_6FB0,
    graphics_address_at: crate::root_sizes::GRAPHICS.address_at,
    graphics_size_at: crate::root_sizes::GRAPHICS.size_at,
    graphics_dirty_at: 0x24,
    graphics_page_at: 0x4_7A00,
    compute_address_at: crate::root_sizes::COMPUTE.address_at,
    compute_size_at: crate::root_sizes::COMPUTE.size_at,
    compute_dirty_at: 0x1_252C,
};

/// Every function site of the group, named (the patches are [`LOADS`]).
// Pinned LARP 52b27468 water/region readback function boundaries.
pub const WATER_VIEW:Site=Site{at:0x1FE_2E30,len:7,hash:"b5f350944d522a7931d90ccf29586793029e98b63a69dbac975909953924a23d",rip_relative:&[]};
pub const WATER_SETUP:Site=Site{at:0x4F4_1850,len:8,hash:"76d1e71ce9e45dedfb57764dcc4c5b9456790bbe482252c548f46052dfdee99a",rip_relative:&[]};
pub const WATER_TARGET:Site=Site{at:0x291_3410,len:6,hash:"4fce39fc613bb9398a0ea8a646e1189f0e86ef578b3745fd216f42910f842820",rip_relative:&[]};
pub const WATER_ITEM:Site=Site{at:0x292_60E0,len:7,hash:"f48b142acdb1234e1c550077a016e853968d4467db77e305b1d67f9d336d5ef3",rip_relative:&[]};
pub const WATER_QUERY:Site=Site{at:0x149_1356,len:5,hash:"096075eae656f84df1c2839480fd348a08d7e761aec8036eb0d99c5381a4b243",rip_relative:&[]};

pub fn sites() -> [(&'static str, &'static Site); 20] {
    [
        ("xmem_pager_init", &PAGER_INIT),
        ("xmem_pager_alloc_resource_map", &ALLOC_MAP),
        ("xmem_pager_free_resource_map", &FREE_MAP),
        ("xmem_pager_span_encode", &SPAN_ENCODE),
        ("xmem_readback_item_alloc_dest_q", &READBACK_DEST),
        ("gctx_copy_from_texture_memory_q", &ITEM_COPY),
        ("tex_readback_item_free_copy_dest_q", &ITEM_FREE),
        ("gbuf_create_resource", &CREATE),
        ("tex_lock", &LOCK),
        ("gctx_set_root_srv", &GRAPHICS_ROOT_VIEW),
        ("cctx_set_root_srv", &COMPUTE_ROOT_VIEW),
        ("xmem_bvh_title_geometry_from_drawable_q", &BVH_GEOMETRY),
        ("gbuf_uav_alias_slot_create_q", &UAV_ALIAS),
        ("gbuf_vertex_copy_fill_q", &FILLS[0]),
        ("gbuf_vertex_copy_fill_from_editor_q", &FILLS[1]),
        ("gbuf_vertex_copy_fill_b_q", &FILLS[2]),
        ("tex_rtgt_cpu_view_init_q",&WATER_VIEW),
        ("tex_water_query_cpu_views_setup_q",&WATER_SETUP),
        ("tex_water_uav_target_create_cpu_view_q",&WATER_TARGET),
        ("tex_water_query_item_create",&WATER_ITEM),
    ]
}


#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Owner { Lifecycle, Root, Pager }

/// The 20 function hooks have exactly one owner; 13 additional rewrites
/// belong to Pager. The shared lifecycle/root handlers need explicit
/// integration, not a second detour of their entrypoints.
pub fn owner(site:&Site)->Owner {
    if *site==CREATE || *site==LOCK {Owner::Lifecycle}
    else if *site==GRAPHICS_ROOT_VIEW || *site==COMPUTE_ROOT_VIEW {Owner::Root}
    else {Owner::Pager}
}

/// Non-shared detours in reference order, excluding CREATE and LOCK.
#[cfg(windows)]
pub struct Handler {
    pub address:usize,
    pub original:&'static std::sync::atomic::AtomicUsize,
}

#[cfg(windows)]
pub struct Handlers {
    pub pager_init:Handler,
    pub alloc_map:Handler,
    pub free_map:Handler,
    pub span_encode:Handler,
    pub readback_dest:Handler,
    pub item_copy:Handler,
    pub item_free:Handler,
    pub graphics_root:Handler,
    pub compute_root:Handler,
    pub bvh_geometry:Handler,
    pub uav_alias:Handler,
    pub fills:[Handler;3],
    pub water:[Handler;5],
    pub lifecycle:crate::semantic_events::Replacements,
}

#[cfg(windows)]
impl Handlers {
    fn plan(&self)->[(&'static Site,&Handler);18] {
        [(&PAGER_INIT,&self.pager_init),(&ALLOC_MAP,&self.alloc_map),
            (&FREE_MAP,&self.free_map),(&SPAN_ENCODE,&self.span_encode),
            (&READBACK_DEST,&self.readback_dest),
            (&ITEM_COPY,&self.item_copy),(&ITEM_FREE,&self.item_free),
            (&GRAPHICS_ROOT_VIEW,&self.graphics_root),(&COMPUTE_ROOT_VIEW,&self.compute_root),
            (&BVH_GEOMETRY,&self.bvh_geometry),(&UAV_ALIAS,&self.uav_alias),
            (&FILLS[0],&self.fills[0]),(&FILLS[1],&self.fills[1]),(&FILLS[2],&self.fills[2]),
            (&WATER_VIEW,&self.water[0]),(&WATER_SETUP,&self.water[1]),
            (&WATER_TARGET,&self.water[2]),(&WATER_ITEM,&self.water[3])]
    }
}

/// Validate the entire 60-site transaction without claiming installer
/// state, publishing handlers or changing executable bytes.
/// # Safety
/// The caller owns a readable mapped image of exactly size bytes.
#[cfg(windows)]
pub unsafe fn preflight(hash:&str,base:usize,size:usize,handlers:&Handlers)->Result<(),crate::semantic_detour::Error>{
    use crate::semantic_detour::{self,Error};
    if hash!=BUILD || base==0{return Err(Error::UnsupportedBuild);}
    let extra=handlers.plan();
    // Reject a missing handler or shared trampoline storage, not merely a
    // malformed title image. All validation precedes any code writes.
    for (i,(site,h)) in extra.iter().enumerate(){
        if h.address==0 || h.original.load(std::sync::atomic::Ordering::Acquire)!=0
            || extra[..i].iter().any(|(_,p)|std::ptr::eq(p.original,h.original)){
            return Err(Error::AlreadyAttempted);
        }
        unsafe{semantic_detour::displaced(base,size,site)?;}
    }
    let query=&handlers.water[4];
    if query.address==0 || query.original.load(std::sync::atomic::Ordering::Acquire)!=0
        || extra.iter().any(|(_,h)|std::ptr::eq(h.original,query.original)){return Err(Error::AlreadyAttempted);}
    if unsafe{semantic_detour::call_target(base,size,&WATER_QUERY)?}!=base+0x4FD_2940{return Err(Error::Differs);}
    for site in crate::semantic_events::sites(){unsafe{semantic_detour::displaced(base,size,site)?;}}
    for patch in &LOADS{unsafe{patch.original(base,size)?;}}
    unsafe{crate::heap_events::preflight(base,size)?;}
    Ok(())
}

/// Install the complete 60-site reference transaction.
/// # Safety
/// All handlers implement the pinned ABI, no title threads are running,
/// and observers/storage tracking must be activated before execution.
#[cfg(windows)]
pub unsafe fn install(hash:&str,base:usize,size:usize,handlers:Handlers,
    sinks:crate::semantic_events::Sinks,heap_sinks:crate::heap_events::Sinks)->Result<(),crate::semantic_detour::Error>{
    use crate::semantic_detour;
    unsafe{preflight(hash,base,size,&handlers)?;}
    let extra=handlers.plan();
    let query=&handlers.water[4];
    crate::semantic_events::claim_install()?;
    crate::heap_events::claim_install()?;
    let mut transaction=semantic_detour::Transaction::new(60);
    unsafe{crate::semantic_events::place_in(base,size,&mut transaction)?;}
    for (site,h) in extra{
        unsafe{transaction.place(base,size,site,h.address,h.original)?;}
    }
    unsafe{transaction.call(base,size,&WATER_QUERY,query.address,query.original)?;}
    for patch in &LOADS{unsafe{transaction.patch(base,size,patch)?;}}
    unsafe{crate::heap_events::place_in(base,size,&mut transaction)?;}
    crate::semantic_events::publish_pager(sinks,handlers.lifecycle);
    crate::heap_events::publish(base,heap_sinks);
    transaction.commit();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn overlap(a:usize,n:usize,b:usize,m:usize)->bool {a<b+m && b<a+n}

    #[test]
    fn all_60_sites_including_cache_leaf_and_readback_are_disjoint(){
        let mut ranges:Vec<_>=crate::semantic_events::sites().iter().map(|s|(s.at,s.len)).collect();
        ranges.extend(sites().iter().filter(|(_,s)|owner(s)!=Owner::Lifecycle).map(|(_,s)|(s.at,s.len)));
        ranges.extend(LOADS.iter().map(|p|(p.at,p.len)));
        ranges.extend(crate::heap_events::ranges());
        ranges.push((WATER_QUERY.at,WATER_QUERY.len));
        assert_eq!(ranges.len(),60);
        ranges.sort_unstable();
        for pair in ranges.windows(2){assert!(pair[0].0+pair[0].1<=pair[1].0,"overlap: {pair:?}");}
    }

    #[test]
    fn readback_entry_matches_current_reference(){
        let entry=[0x41,0x57,0x41,0x56,0x56,0x57,0x55,0x53];
        assert_eq!(blake3::hash(&entry).to_hex().as_str(),READBACK_DEST.hash);
        assert_eq!(READBACK_DEST.len,entry.len());
        assert_eq!(owner(&READBACK_DEST),Owner::Pager);
    }

    #[test]
    fn reference_sites_have_one_owner_and_disjoint_rewrites() {
        let functions=sites();
        assert_eq!(functions.len()+LOADS.len(),33);
        assert_eq!(functions.iter().filter(|(_,s)|owner(s)==Owner::Lifecycle).count(),2);
        assert_eq!(functions.iter().filter(|(_,s)|owner(s)==Owner::Root).count(),2);
        for (i,(name,site)) in functions.iter().enumerate() {
            assert_eq!(crate::semantic_detour::well_formed(site),Ok(()),"{name}");
            for (_,other) in &functions[i+1..] {
                assert!(!overlap(site.at,site.len,other.at,other.len));
            }
            for old in crate::semantic_events::sites() {
                if overlap(site.at,site.len,old.at,old.len) {
                    assert_eq!(owner(site),Owner::Lifecycle);
                    assert_eq!(*site,old);
                }
            }
            for old in &crate::heap_events::TABLE.sites {
                assert!(!overlap(site.at,site.len,old.at,old.len),"{name} overlaps heap event");
            }
        }
        for (i,patch) in LOADS.iter().enumerate() {
            assert_eq!(patch.well_formed(),Ok(()));
            assert_eq!(patch.new.last(),Some(&0x38));
            for (_,s) in functions {
                assert!(!overlap(patch.at,patch.len,s.at,s.len));
            }
            for s in crate::semantic_events::sites().into_iter().chain(crate::heap_events::TABLE.sites.iter()) {
                assert!(!overlap(patch.at,patch.len,s.at,s.len));
            }
            for p in &LOADS[i+1..] {assert!(!overlap(patch.at,patch.len,p.at,p.len));}
        }
    }
}
