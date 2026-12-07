// SPDX-License-Identifier: GPL-3.0-or-later
//! Title pager frontend ported from iceboerg00/larp-amd 52b27468.
//! The reference replaces the physical page pool with a single arena.
//! Do not install independently of Pieces and the readback destination hook.
use std::sync::{OnceLock,atomic::{AtomicUsize,Ordering}};
use victory_gpu::semantic_pager::title::{Pager,Title};
use victory_loader::semantic_pager as table;

static CONFIG:OnceLock<Config>=OnceLock::new();
static PAGER:OnceLock<Option<Pager>>=OnceLock::new();
pub static INIT:AtomicUsize=AtomicUsize::new(0);
pub static ALLOC_MAP:AtomicUsize=AtomicUsize::new(0);
pub static FREE_MAP:AtomicUsize=AtomicUsize::new(0);
pub static SPAN:AtomicUsize=AtomicUsize::new(0);
pub static READBACK:AtomicUsize=AtomicUsize::new(0);
pub static ITEM_COPY:AtomicUsize=AtomicUsize::new(0);
pub static ITEM_FREE:AtomicUsize=AtomicUsize::new(0);
static WATER:[AtomicUsize;5]=[const{AtomicUsize::new(0)};5];

/// The renderer must provide native card-written readback allocation and
/// copy/free integration before the unified pager hooks are installed.
#[derive(Clone,Copy)]
pub struct Readback {
    pub card_written:fn(usize)->bool,
    pub item_block:unsafe fn(usize,usize,usize)->u64,
}
struct Config {
    base:usize,
    open_pieces:fn(usize)->bool,
    release_pieces:fn(usize,usize),
    readback:Readback,
}

/// # Safety
/// Full image hash and all table sites/calls validated, no title threads.
/// Called only as part of the complete hook transaction after preflight.
/// The Pieces opener must reserve its complete address space or fail.
pub unsafe fn prepare(base:usize,open_pieces:fn(usize)->bool,
    release_pieces:fn(usize,usize),readback:Readback)->bool {
    CONFIG.set(Config{base,open_pieces,release_pieces,readback}).is_ok()
}

// Reserve virtual addresses, not physical VRAM. Slots commit on demand.
fn reserve_piece_aperture(size:usize)->bool {
    const SLOT:usize=256<<20;
    let Some(rounded)=size.checked_add(SLOT-1).map(|n|n/SLOT*SLOT) else{return false;};
    let Ok(slots)=u32::try_from(rounded/SLOT) else{return false;};
    if slots==0{return false;}
    let base=crate::modules::xmem::XMemVirtualAlloc(std::ptr::null_mut(),rounded,0x2000,0x21,4) as usize;
    if base==0{return false;}
    if unsafe{victory_gpu::semantic_observer::open_pieces(base as u64,slots)}{return true;}
    crate::modules::xmem::title_virtual_free(base as *mut _,0,0x8000);
    false
}

/// # Safety
/// Same preflight and unified transaction requirements as prepare.
/// Does not install or activate any title hooks.
pub unsafe fn prepare_native(base:usize,readback:Readback)->bool {
    unsafe{prepare(base,reserve_piece_aperture,victory_gpu::semantic_observer::release_piece_memory,readback)}
}

/// Fully assembled replacement group. Its root setters replace, not
/// supplement, the two separate root-size hooks.
fn native_handlers()->table::Handlers{
    use crate::pieces_front as pieces;
    use table::Handler;
    let handler=|address:usize,original:&'static AtomicUsize|Handler{address,original};
    table::Handlers{
        pager_init:handler(pager_init as *const () as usize,&INIT),
        alloc_map:handler(alloc_map as *const () as usize,&ALLOC_MAP),
        free_map:handler(free_map as *const () as usize,&FREE_MAP),
        span_encode:handler(span_encode as *const () as usize,&SPAN),
        readback_dest:handler(readback_dest as *const () as usize,&READBACK),
        item_copy:handler(item_copy as *const () as usize,&ITEM_COPY),
        item_free:handler(item_free as *const () as usize,&ITEM_FREE),
        graphics_root:handler(pieces::graphics_root_view as *const () as usize,&pieces::GRAPHICS_ROOT),
        compute_root:handler(pieces::compute_root_view as *const () as usize,&pieces::COMPUTE_ROOT),
        bvh_geometry:handler(pieces::bvh_geometry as *const () as usize,&pieces::BVH_GEOMETRY),
        uav_alias:handler(pieces::uav_alias as *const () as usize,&pieces::UAV_ALIAS),
        fills:[
            handler(pieces::vertex_copy_filled_0 as *const () as usize,&pieces::FILLS[0]),
            handler(pieces::vertex_copy_filled_1 as *const () as usize,&pieces::FILLS[1]),
            handler(pieces::vertex_copy_filled_2 as *const () as usize,&pieces::FILLS[2]),
        ],
        water:[
            handler(water_view as *const () as usize,&WATER[0]),
            handler(water_setup as *const () as usize,&WATER[1]),
            handler(water_target as *const () as usize,&WATER[2]),
            handler(water_item as *const () as usize,&WATER[3]),
            handler(water_query as *const () as usize,&WATER[4]),
        ],
        lifecycle:victory_loader::semantic_events::Replacements{create:pieces::create,lock:pieces::lock},
    }
}

/// One pre-title activation path for all 60 sites. The launcher must use
/// this instead of either separate root-size or heap/lifecycle install.
/// Selected only by the explicit VICTORY_SEMANTIC_NATIVE=1 launch path;
/// default activation still requires full production qualification.
///
/// # Safety
/// Caller owns the validated mapped executable; no title thread has run.
/// No other installer has claimed these sites.
pub unsafe fn install_native(hash:&str,base:usize,size:usize)->Result<(),victory_loader::semantic_detour::Error>{
    use victory_loader::semantic_detour::Error;
    use victory_gpu::semantic_observer as events;
    let handlers=native_handlers();
    // Reject malformed images before consuming either one-shot frontend
    // configuration. The installer rechecks the same bytes before commit.
    unsafe{table::preflight(hash,base,size,&handlers)?;}
    if !unsafe{prepare_native(base,native_readback())} || !unsafe{crate::pieces_front::prepare(base)}{
        return Err(Error::AlreadyAttempted);
    }
    let lifecycle=victory_loader::semantic_events::Sinks{
        create:events::create,locked:events::locked,unlocking:events::unlocking,
        parts_released:events::parts_released,buffer_releasing:events::buffer_releasing,
        ring_filling:events::ring,taken_rings_making:events::ring,object_rings_making:events::ring,
    };
    let heap=victory_loader::heap_events::Sinks{
        on:events::graphics_on,written:events::graphics_written,cards_own:events::graphics_cards_own,
        regions:events::graphics_regions,transient_pool:events::graphics_transient_pool,flipped:events::graphics_flipped,
    };
    unsafe{table::install(hash,base,size,handlers,lifecycle,heap)?;}
    events::hooked();
    events::graphics_production_hooked();
    victory_gpu::rootsize::hooked();
    unsafe{activate_storage_tracking();}
    Ok(())
}

/// Start destination tracking before title execution, not after first read.
/// The caller has committed the complete 60-site transaction and shared handlers.
pub unsafe fn activate_storage_tracking(){crate::stream_dest::track();}

// Use the prereserved window size when the title already selected one.
// Reject invalid host extents before reserving either virtual aperture.
fn arena_size(window_size:u64,pre:u64,pre_size:u64)->Option<usize>{
    let size=usize::try_from(if pre!=0 && pre_size!=0{pre_size}else{window_size}).ok()?;
    (size!=0 && size.is_multiple_of(65536) && u32::try_from(size/65536).is_ok()).then_some(size)
}

pub extern "system" fn pager_init(window_size:u64,_pool_size:u64)->u64 {
    let c=CONFIG.get().expect("pager configured before title");
    let p=table::PAGER;
    let read=|rva:usize|unsafe{((c.base+rva) as *const u64).read_volatile()};
    if read(p.window_a)!=0{return 0;}
    let Some(size)=arena_size(window_size,read(p.prereserved),read(p.prereserved_size)) else{return 0;};
    // Unlike the historical reference, do not call the title's init:
    // it creates the physical page pool, dual views and redundant queue.
    let mut published=0;
    PAGER.get_or_init(||{
        let base=crate::modules::xmem::XMemVirtualAlloc(std::ptr::null_mut(),size,0x2000,0x21,4) as usize;
        if base==0{return None;}
        let t=Title{lock:c.base+p.lock,lock_fn:c.base+p.lock_fn,unlock_fn:c.base+p.unlock_fn,
            used:c.base+p.used,budget:c.base+p.budget,starved:c.base+p.starved,peak:c.base+p.peak};
        let pager=unsafe{Pager::new(t,base,size,crate::stream_dest::in_flight,c.release_pieces)};
        if pager.is_none() || !(c.open_pieces)(size) {
            // Neither window has been published; no title map can exist.
            crate::modules::xmem::title_virtual_free(base as *mut _,0,0x8000);
            return None;
        }
        published=base;
        pager
    });
    if published==0{return 0;}
    // Publish only after both reservations and the allocator are live.
    // The title reads these globals after init returns.
    unsafe{
        ((c.base+p.window_size) as *mut u64).write_volatile(size as u64);
        ((c.base+p.window_b) as *mut u64).write_volatile(published as u64);
        ((c.base+p.window_a) as *mut u64).write_volatile(published as u64);
    }
    1
}
/// Exact current pager provenance and no outstanding storage writer.
/// Lock order is pager -> destination index -> semantic registry.
/// No separate ownership registry or CPU discovery pass.
pub(crate) fn with_streamed<T>(at:usize,len:usize,f:impl FnOnce()->T)->Option<T>{
    PAGER.get()?.as_ref()?.with_live(at,len,||crate::stream_dest::with_clear(at,len,f)).flatten()
}

pub extern "system" fn alloc_map(_commands:usize,map:*mut u8)->u64 {
    u64::from(PAGER.get().and_then(Option::as_ref).is_some_and(|p|unsafe{p.alloc(map)}))
}
pub extern "system" fn free_map(_commands:usize,map:*mut u8) {
    let p=PAGER.get().and_then(Option::as_ref).expect("no native map before pager initialization");
    unsafe{p.free(map);}
}
// The replacement pager has no pool-page list. Storage must always use
// the request's virtual destination, as in the current reference.
pub extern "system" fn span_encode(_address:u64,_size:u64)->u64 {0}

// Reference readback destination ABI, iceboerg00/larp-amd 52b27468.
// Card-written resources use the renderer's native readback owner;
// CPU-backed resources keep the title's exact getter and allocation ABI.
pub extern "system" fn readback_dest(item: *mut u8) -> u64 {
    let config = CONFIG.get().expect("pager configured before title");
    let calls = &table::READBACK_CALLS;
    let at = |rva: usize| config.base + rva;
    // SAFETY: the title's functions at their offsets in this build, with
    // the signatures read in their disassembly.
    let (substitute, blocks, bits, getter, set_getter, copy_wanted, new16, plain_size) = unsafe {
        (
            std::mem::transmute::<usize, extern "system" fn(u32) -> u32>(at(calls.substitute)),
            std::mem::transmute::<usize, extern "system" fn(u32, u32, u32) -> u32>(at(calls.blocks)),
            std::mem::transmute::<usize, extern "system" fn(u32) -> u32>(at(calls.bits)),
            std::mem::transmute::<usize, extern "system" fn(*mut u8) -> usize>(at(calls.getter)),
            std::mem::transmute::<usize, extern "system" fn(*mut u8, usize)>(at(calls.set_getter)),
            std::mem::transmute::<usize, extern "system" fn(usize, u8) -> u64>(at(calls.copy_wanted)),
            std::mem::transmute::<usize, extern "system" fn(u64) -> u64>(at(calls.new16)),
            std::mem::transmute::<usize, extern "system" fn(*mut u8) -> u32>(at(calls.plain_size)),
        )
    };
    // SAFETY: the item the title passed and its texture, alive for the call,
    // at the offsets above.
    unsafe {
        let mut format = u32::from(item.add(0xF).read());
        if (format <= 0x37 && (0x0080_0100_0010_0000u64 >> format) & 1 != 0) || format == 0x76 {
            format = substitute(format);
            item.add(0xF).write(format as u8);
        }
        let texture = item.add(0x30).cast::<*mut u8>().read_unaligned();
        // Block-compressed formats (BC1 to BC5, BC6H and BC7, and 121 to 124):
        // a row of blocks is four rows of pixels.
        let bc = (format.wrapping_sub(0x46) as u8) < 0xF
            || (format.wrapping_sub(0x5E) as u8) < 6
            || (format.wrapping_sub(0x79) as u8) < 4;
        let shift = u32::from(bc) * 2;
        let width = blocks(u32::from(item.add(8).cast::<u16>().read_unaligned()), format, 0);
        let height = blocks(u32::from(item.add(0xA).cast::<u16>().read_unaligned()), format, 0);
        // Bits times width, in bytes (per row of blocks for a compressed
        // format), on 256 bytes, at least 256.
        let row = (bits(format).wrapping_mul(width) >> ((shift ^ 3) & 31)).wrapping_add(0xFF) & 0xFFFF_FF00;
        let pitch = if row >= 0x101 { row } else { 0x100 };
        item.add(0x58).cast::<u32>().write_unaligned(pitch);
        let depth =
            if item.add(0xE).read() == 3 { u32::from(item.add(0xC).cast::<u16>().read_unaligned()) } else { 1 };
        item.add(0x24).cast::<u32>().write_unaligned(depth.wrapping_mul(height).wrapping_mul(pitch >> shift));
        item.add(0x50).cast::<u64>().write_unaligned(0);
        // A texture the card writes: the console's reader read its memory
        // in place, through a layout of the texture's. Here the item reads
        // a block of the layer's holding the item's level, rows in order at
        // the item's pitch (native readback block), through the
        // layout of the item's description (its level the first) in the
        // plain layout: swizzle mode (byte 8) 0 and flags byte 0xC without
        // 0x10, which would force a tiled mode (`tex_desc_to_d3d_desc`).
        let resource = texture.add(0x20).cast::<usize>().read_unaligned();
        if (config.readback.card_written)(resource) {
            let mut block = [0u64; 4];
            let b = block.as_mut_ptr().cast::<u8>();
            std::ptr::copy_nonoverlapping(item.add(8).cast_const(), b, 14);
            b.add(8).write(0);
            b.add(0xC).write(b.add(0xC).read() & !0x10);
            b.add(0xE).write(texture.add(0x10).read() & 3);
            b.add(0x18).cast::<u32>().write_unaligned(u32::from(texture.add(0xE).cast::<u16>().read_unaligned()));
            b.add(0x1C).write(item.add(0x48).read());
            let layout = getter(b);
            set_getter(item, layout);
            return (config.readback.item_block)(item as usize, resource, layout);
        }
        // The getter's block: the texture's descriptor (its first 14
        // bytes), the memory flags' low two bits, the item's mip (eight
        // bytes), the bind flags, the kind. The title leaves byte 15 and
        // the last three as its stack held them; here they are 0.
        let mut block = [0u64; 4];
        let b = block.as_mut_ptr().cast::<u8>();
        b.cast::<u64>().write_unaligned(texture.add(0x38).cast::<u64>().read_unaligned());
        b.add(6).cast::<u64>().write_unaligned(texture.add(0x3E).cast::<u64>().read_unaligned());
        b.add(0xE).write(texture.add(0x10).read() & 3);
        b.add(0x10).cast::<u64>().write_unaligned(item.add(0x40).cast::<u64>().read_unaligned());
        b.add(0x18).cast::<u32>().write_unaligned(u32::from(texture.add(0xE).cast::<u16>().read_unaligned()));
        b.add(0x1C).write(item.add(0x48).read());
        set_getter(item, getter(b));
        let mut memory = texture.add(0x18).cast::<u64>().read_unaligned();
        if memory == 0 {
            // The resource's GPU address (its vtable's +88).
            let resource = texture.add(0x20).cast::<*mut usize>().read_unaligned();
            let vtable = resource.read() as *const usize;
            let gpu_address: extern "system" fn(*mut usize) -> u64 = std::mem::transmute(vtable.add(11).read());
            memory = gpu_address(resource);
        }
        let bytes = u32::from(texture.add(0xC).cast::<u16>().read_unaligned() & 0xFFF)
            .wrapping_mul(texture.add(8).cast::<u32>().read_unaligned());
        if copy_wanted(texture.add(0x30).cast::<usize>().read_unaligned(), texture.add(0x44).read()) != 0 {
            memory = new16(u64::from(bytes));
            item.add(0x50).cast::<u64>().write_unaligned(memory);
        }
        item.add(0x18).cast::<u64>().write_unaligned(memory);
        let size = if bytes != 0 { bytes } else { plain_size(item.add(8)) };
        item.add(0x24).cast::<u32>().write_unaligned(size);
        u64::from(size)
    }
}

// Reference item_block and copy/free adapters. The original routines still
// own ordinary title destinations; only committed native blocks use this path.
unsafe fn native_item_block(item:usize,resource:usize,layout:usize)->u64{
    assert_ne!(layout,0,"missing readback layout");
    unsafe{
        let methods=(layout as *const usize).read_unaligned();
        let size:extern "system" fn(usize)->u64=std::mem::transmute(((methods+56) as *const usize).read_unaligned());
        let offset:extern "system" fn(usize,u32,u32,u32,u32)->u64=std::mem::transmute(((methods+16) as *const usize).read_unaligned());
        let get=|at:usize|((item+at) as *const u32).read_unaligned();
        let pitch=get(0x58);
        let layout_size=size(layout)&0xffff_ffff;
        assert_eq!(offset(layout,0,1,0,0),u64::from(pitch),"readback row layout mismatch");
        let want=layout_size.max(u64::from(get(0x24))) as u32;
        let block=victory_gpu::semantic_copyback::item_block(resource,get(0x40),get(0x44),pitch,want)
            .expect("native item readback allocation");
        ((item+0x50) as *mut u64).write_unaligned(block as u64);
        ((item+0x18) as *mut u64).write_unaligned(block as u64);
        ((item+0x24) as *mut u32).write_unaligned(layout_size as u32);
        layout_size
    }
}

pub fn native_readback()->Readback{
    Readback{card_written:victory_gpu::semantic_copyback::card_written,item_block:native_item_block}
}

pub extern "system" fn item_copy(context:usize,item:usize)->u64{
    let config=CONFIG.get().expect("pager configured before title");
    unsafe{
        let destination=((item+0x50) as *const usize).read_unaligned();
        if !victory_gpu::semantic_copyback::owns(destination){
            let original:extern "system" fn(usize,usize)->u64=std::mem::transmute(ITEM_COPY.load(Ordering::Acquire));
            return original(context,item);
        }
        let mut list=((context+0x127c8) as *const usize).read_unaligned();
        if list==0{
            let begin:extern "system" fn(usize)->u64=std::mem::transmute(config.base+0x18_8430);
            begin(context+0x12780);
            list=((context+0x127c8) as *const usize).read_unaligned();
        }
        assert_eq!(victory_gpu::semantic_copyback::item_copy(list,destination),Ok(true),"native item copy");
        0
    }
}

pub extern "system" fn item_free(item:usize)->u64{
    unsafe{
        let destination=((item+0x50) as *const usize).read_unaligned();
        if victory_gpu::semantic_copyback::item_free(destination){
            ((item+0x50) as *mut usize).write_unaligned(0);
            return 0;
        }
        let original:extern "system" fn(usize)->u64=std::mem::transmute(ITEM_FREE.load(Ordering::Acquire));
        original(item)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn arena_size_matches_title_prereservation(){
        assert_eq!(arena_size(65536,0,131072),Some(65536));
        assert_eq!(arena_size(65536,0x10000,131072),Some(131072));
        assert_eq!(arena_size(65536,0x10000,0),Some(65536));
        assert_eq!(arena_size(0,0,0),None);
        assert_eq!(arena_size(65537,0,0),None);
    }
}


// GPL-3.0-or-later: pinned LARP copyback.rs water/region ABI.
// Keep the original creation/clear paths for mixed legacy targets. Only
// fill missing CPU mappings, with exact layout admission in the renderer.
unsafe fn water_get<T:Copy>(at:usize)->T{unsafe{(at as *const T).read_unaligned()}}
unsafe fn water_put<T>(at:usize,value:T){unsafe{(at as *mut T).write_unaligned(value)}}

unsafe fn water_buffer(texture:usize)->Option<usize>{
    if texture==0{return None;}
    victory_gpu::semantic_copyback::direct_texture_buffer(unsafe{water_get(texture+0x20)})
}

extern "system" fn water_view(view:usize,rtgt:usize,arg:usize)->u64{
    unsafe{
        let original:extern "system" fn(usize,usize,usize)->u64=std::mem::transmute(WATER[0].load(Ordering::Acquire));
        let result=original(view,rtgt,arg);
        if view==0 || rtgt==0 || result==u64::MAX || water_get::<usize>(view)!=rtgt
            || water_get::<usize>(view+8)!=0 || (water_get::<u8>(rtgt+0x12)>>1)&0xf!=0{return result;}
        if let Some(address)=water_buffer(water_get(rtgt+8)){
            water_put(view+8,address);
            return address as u64;
        }
        result
    }
}

extern "system" fn water_target(object:usize,format:u64,width:u64,height:u64,cpu:u64)->u64{
    unsafe{
        let original:extern "system" fn(usize,u64,u64,u64,u64)->u64=std::mem::transmute(WATER[2].load(Ordering::Acquire));
        let result=original(object,format,width,height,cpu);
        if object!=0 && water_get::<usize>(object+0x10)==0{
            let rtgt=water_get::<usize>(object);
            if rtgt!=0{
                if let Some(address)=water_buffer(water_get(rtgt+8)){water_put(object+0x10,address);}
            }
        }
        result
    }
}

extern "system" fn water_item(item:usize,layout:usize)->u64{
    unsafe{
        let original:extern "system" fn(usize,usize)->u64=std::mem::transmute(WATER[3].load(Ordering::Acquire));
        let result=original(item,layout);
        if item!=0{let _=water_buffer(water_get(item+0x288));}
        result
    }
}

extern "system" fn water_query(memory:usize,resource:usize)->u64{
    if let Some(address)=victory_gpu::semantic_copyback::direct_texture_buffer(resource){return address as u64;}
    let original:extern "system" fn(usize,usize)->u64=unsafe{std::mem::transmute(WATER[4].load(Ordering::Acquire))};
    original(memory,resource)
}

// Resolve every missing view before changing any query fields. If the
// native layout cannot be proved, preserve the complete original path.
extern "system" fn water_setup(query:usize,slots:usize,a:f32,b:f32,c:f32)->u64{
    unsafe{
        let original:extern "system" fn(usize,usize,f32,f32,f32)->u64=std::mem::transmute(WATER[1].load(Ordering::Acquire));
        if query==0 || slots==0{return original(query,slots,a,b,c);}
        let mut views=[(0usize,0u64);6];
        let mut direct=false;
        for k in 0..3{
            if water_get::<u32>(slots+8+16*k)==0{return original(query,slots,a,b,c);}
            for (j,slot) in [0x50usize,0x68].into_iter().enumerate(){
                let view=water_get::<usize>(slots+slot+8*k);
                if view==0{return original(query,slots,a,b,c);}
                let rtgt=water_get::<usize>(view+0x10);
                if rtgt==0{return original(query,slots,a,b,c);}
                let texture=water_get::<usize>(rtgt+8);
                if texture==0{return original(query,slots,a,b,c);}
                let address=water_get::<usize>(view+0x18);
                let address=if address!=0{address}else{
                    let Some(address)=water_buffer(texture) else{return original(query,slots,a,b,c);};
                    direct=true;
                    address
                };
                let dimensions=u64::from(water_get::<u16>(texture+0x3A))<<32
                    |u64::from(water_get::<u16>(texture+0x38));
                views[2*k+j]=(address,dimensions);
            }
        }
        if !direct{return original(query,slots,a,b,c);}
        let base=CONFIG.get().expect("pager configured").base;
        let call=|rva:usize|{let f:extern "system" fn()->u64=std::mem::transmute(base+rva);f()};
        call(0xB_4760);
        let first=water_get::<u64>(base+0x7ED_03D0)!=0;
        call(0xB_46E0);
        let both=first && water_get::<u64>(base+0x7EC_8950)!=0;
        call(0xB_4670);
        water_put(query+0xC,3u32);
        if !both || water_get::<u64>(base+0x7ED_0410)==0{return 0;}
        let layout=water_get::<u64>(base+0x7EC_8940);
        for k in 0..3{
            for (j,offset) in [0x18usize,0x78].into_iter().enumerate(){
                let at=query+32*k+offset;
                let (address,dimensions)=views[2*k+j];
                water_put(at,address);
                water_put(at+8,dimensions);
                water_put(at+16,layout);
            }
        }
        water_put(query+4,a);water_put(query+8,b);water_put(query,c);
        water_put(query+0xD0,base+0x7EC_8678);
        water_put(query+0xD8,water_get::<f32>(base+0xA91_D740));
        1
    }
}


#[cfg(test)]
mod native_activation_tests {
    use super::*;
    use victory_loader::semantic_detour::Error;

    #[test]
    fn full_launcher_entry_rejects_bad_image_before_claiming_frontend(){
        let mut image=[0x5au8;64];
        let base=image.as_mut_ptr() as usize;
        assert!(matches!(unsafe{install_native("unsupported",base,image.len())},Err(Error::UnsupportedBuild)));
        for _ in 0..2{
            assert!(matches!(unsafe{install_native(table::BUILD,base,image.len())},Err(Error::Outside)));
        }
        assert_eq!(image,[0x5a;64]);
        assert!(CONFIG.get().is_none());
        assert!(PAGER.get().is_none());
        assert_eq!(INIT.load(Ordering::Acquire),0);
    }
}
