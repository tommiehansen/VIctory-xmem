// SPDX-License-Identifier: GPL-3.0-or-later
//! Title Pieces ABI, ported from iceboerg00/larp-amd 52b27468,
//! apps/larp/src/pieces.rs and apps/larp/src/hooks.rs.
//! The complete loader transaction must own these handlers. Do not publish
//! synthetic addresses until mutable/alias and pager readback paths qualify.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize,Ordering};
use victory_loader::semantic_pager::{PIECES,Pieces};
use victory_loader::semantic_events::Four;

struct At{p:Pieces,base:usize}
static AT:OnceLock<At>=OnceLock::new();
fn at()->&'static At{AT.get().expect("Pieces title table prepared")}
pub static GRAPHICS_ROOT:AtomicUsize=AtomicUsize::new(0);
pub static COMPUTE_ROOT:AtomicUsize=AtomicUsize::new(0);
pub static BVH_GEOMETRY:AtomicUsize=AtomicUsize::new(0);
pub static UAV_ALIAS:AtomicUsize=AtomicUsize::new(0);
pub static FILLS:[AtomicUsize;3]=[const{AtomicUsize::new(0)};3];

/// # Safety
/// Caller validated the exact title image and will install the entire
/// reference group before the title executes.
pub unsafe fn prepare(base:usize)->bool{
    base!=0 && AT.set(At{p:PIECES,base}).is_ok()
}

/// A value of `T` at `at` (title memory, any alignment).
///
/// # Safety
/// `at` is readable for `T`.
unsafe fn get<T: Copy>(at: usize) -> T {
    unsafe { (at as *const T).read_unaligned() }
}

/// # Safety
/// `at` is writable for `T`.
unsafe fn put<T>(at: usize, value: T) {
    unsafe { (at as *mut T).write_unaligned(value) }
}

impl At {
    fn f(&self, rva: usize) -> usize {
        self.base + rva
    }
    /// A title global's value.
    fn global(&self, rva: usize) -> u64 {
        // SAFETY: a global of the title's image, eight bytes.
        unsafe { get::<u64>(self.base + rva) }
    }
    /// The pager's windows: A's base, their size, B's base.
    fn windows(&self) -> (u64, u64, u64) {
        let g = &victory_loader::semantic_pager::PAGER;
        (self.global(g.window_a), self.global(g.window_size), self.global(g.window_b))
    }
    /// `x` moved from window B to window A where it lies in B, as the title's
    /// texture paths of `tex_lock` move it.
    fn b_to_a(&self, x: u64) -> u64 {
        let (a, size, b) = self.windows();
        if x >= b && x < b.wrapping_add(size) { x - b + a } else { x }
    }
    /// `rdev_check_hresult_fatal_q(hr)`.
    fn check(&self, hr: i32) {
        // SAFETY: the title's function of one argument.
        let f: extern "system" fn(u64) -> u64 = unsafe { std::mem::transmute(self.f(self.p.calls.check_hresult)) };
        f(hr as u32 as u64);
    }
}

// Reference gbuf_create_resource. Native aliases may have a static CPU
// lock offset within their existing placement. New originals with special
// offsets retain the legacy path. Format-44 aliases instead validate
// each byte offset against their original native placement.
pub fn create(original:Four,buf:u64,init:u64,c:u64,d:u64)->u64{
    if buf==0 || init==0{return original(buf,init,c,d);}
    let a=at();
    let (object,initial)=(buf as usize,init as usize);
    unsafe{
        let bind=get::<u16>(object+0xe);
        let flags=get::<u16>(object+0x10);
        let memory=get::<u64>(initial+0x10);
        let native_alias=victory_gpu::semantic_observer::holds_piece(memory,1);
        let fallback=||if native_alias{0}else{original(buf,init,c,d)};
        let Some(size)=get::<u32>(object+8).checked_mul(u32::from(get::<u16>(object+0xc)&0xfff))else{return fallback();};
        let kind=flags&0x1f80;
        let offset=if flags&0x2040!=0{get::<u32>(object+0x14) as usize}else{0};
        if size==0 || memory==0 || kind==0x980 ||
            (!native_alias && (flags&0x2040!=0 || kind==0x1600)) || (bind&3!=0 && !size.is_multiple_of(16))
            // Constant records retain the title's 16-byte size. The
            // native allocation owns its separately zeroed 256-byte tail.
            || (bind&4!=0 && (!size.is_multiple_of(16) || (native_alias && !memory.is_multiple_of(256)))){
            return fallback();
        }
        let (gpu,system)=if native_alias{
            let system=if kind==0x1600{
                victory_gpu::semantic_observer::prepare_piece_alias_dynamic(object,memory,size as usize)
            }else{
                victory_gpu::semantic_observer::prepare_piece_alias_offset(object,memory,size as usize,offset)
            };
            let Some(system)=system else{return 0;};
            (memory,system as u64)
        }else{
            // Exact initialized streamed originals can use DEFAULT
            // placements for both read-only and writable bind classes.
            let piece=crate::pager_front::with_streamed(memory as usize,size as usize,||
                victory_gpu::semantic_observer::prepare_streamed_piece(object,memory as usize,size as usize,bind)).flatten();
            let Some(gpu)=piece else{return fallback();};
            (gpu,memory)
        };
        let p=&a.p;
        let mut desc=[0u8;64];
        desc[0..4].copy_from_slice(&1u32.to_le_bytes());
        desc[16..24].copy_from_slice(&u64::from(size).to_le_bytes());
        desc[24..32].copy_from_slice(&0x1_0001_0000_0001u64.to_le_bytes());
        let shape=a.global(p.buffer_desc);
        desc[32..40].copy_from_slice(&shape.to_le_bytes());
        desc[40..48].copy_from_slice(&shape.to_le_bytes());
        let resource_flags=((u32::from(bind)>>5)|(u32::from(bind)<<13))&0x20004;
        desc[48..52].copy_from_slice(&resource_flags.to_le_bytes());
        let wants:extern "system" fn(usize)->u64=std::mem::transmute(a.f(p.calls.wants_d3d_resource));
        if wants(object)&0xff!=0{
            let device=a.global(p.device) as usize;
            let make:extern "system" fn(usize,u64,*const u8,u32,usize,usize,usize)->i32=
                std::mem::transmute(get::<usize>(get::<usize>(device)+0x428));
            let hr=make(device,gpu,desc.as_ptr(),u32::MAX,0,a.f(p.resource_iid),object+0x20);
            a.check(hr);
            if hr<0{return 0;}
        }else{put::<u64>(object+0x20,0);}
        put::<u64>(object+0x18,system);
        put::<u64>(object+0x38,gpu);
        if bind&4!=0{
            // Reference constant-view record: the object's GPU field is
            // a view-pool record, not the native buffer address itself.
            let mut slot=[0u64;7];
            let alloc:extern "system" fn(*mut u64)->u64=std::mem::transmute(a.f(p.calls.view_pool_alloc));
            alloc(slot.as_mut_ptr());
            let record=slot[0];
            assert_ne!(record,0,"title constant-view pool exhausted");
            put::<u64>(object+0x38,record);
            let main=a.global(p.device_main) as usize;
            if get::<u8>(main+0x18)!=0{
                let view=[gpu,u64::from(size)];
                let write:extern "system" fn(usize,*const u64,u64)->u64=
                    std::mem::transmute(get::<usize>(get::<usize>(main)+0x88));
                write(main,view.as_ptr(),record);
            }else{
                put::<u64>(record as usize,gpu.wrapping_add(1<<52));
                put::<u64>(record as usize+8,((u64::from(size)+15)>>4)|0x2_403C_0000_0000);
            }
        }
        1
    }
}

// Lifecycle lock observation remains in the loader's shared wrapper.
pub fn lock(original:Four,record:u64,b:u64,c:u64,d:u64)->u64{
    if record==0{return original(record,b,c,d);}
    unsafe{
        let resource=get::<usize>(record as usize+0x30);
        if resource==0{return original(record,b,c,d);}
        let field=get::<u64>(resource+0x38);
        let bind=get::<u16>(resource+0xe);
        let gpu=if bind&4!=0{
            victory_gpu::semantic_observer::piece_alias_source(resource,1)
                .unwrap_or_else(||if field!=0{get::<u64>(field as usize)&((1<<40)-1)}else{0})
        }else{field};
        if !victory_gpu::semantic_observer::holds_piece(gpu,1){return original(record,b,c,d);}
        let mode=get::<u8>(record as usize+0x3c);
        let flags=get::<u16>(resource+0x10);
        if !matches!(mode,1..=5){return 0;}
        // GPL-3.0-or-later: pinned LARP lock_resource format-44 path.
        let offset=if flags&0x1f80==0x1600{
            u64::from(get::<u32>(record as usize+0x38))
        }else if flags&0x2040!=0{
            u64::from(get::<u32>(resource+0x14))
        }else{0};
        let Some(bytes)=get::<u32>(resource+8).checked_mul(u32::from(get::<u16>(resource+0xc)&0xfff))else{return 0;};
        let Some(address)=victory_gpu::semantic_observer::piece_alias_source(resource,bytes as usize)else{return 0;};
        if address!=gpu || bytes==0{return 0;}
        let Some(lock_address)=gpu.checked_add(offset)else{return 0;};
        let Some(expected)=get::<u64>(resource+0x18).checked_add(offset)else{return 0;};
        let Some(system)=victory_gpu::semantic_observer::prepare_piece_lock(record as usize,resource,lock_address,bytes as usize,mode)else{return 0;};
        assert_eq!(system,expected as usize,"native lock backing");
        put::<u64>(record as usize,system as u64);
        put::<u64>(record as usize+8,0);
        put::<u64>(record as usize+0x10,0);
        put::<u32>(record as usize+0x18,bytes);
        1
    }
}

/// In place of `gctx_set_root_srv(context, address, size) -> size`: the
/// context's transient page reference let go, then the address stored as
/// given and its size (a dword), the view marked dirty.
pub extern "system" fn graphics_root_view(context: usize, address: u64, size: u64) -> u64 {
    let a = at();
    let p = &a.p;
    // SAFETY: the title's recording context, alive for this call.
    unsafe {
        let page = get::<u64>(context + p.graphics_page_at);
        put::<u64>(context + p.graphics_page_at, 0);
        if page != 0 {
            // SAFETY: the title's function, two arguments.
            let release: extern "system" fn(usize, u64) -> u64 =
                std::mem::transmute(a.f(p.calls.transient_page_release));
            release(context, page);
        }
        let size = u64::from(size as u32);
        put::<u64>(context + p.graphics_address_at, address);
        put::<u64>(context + p.graphics_size_at, size);
        put::<u8>(context + p.graphics_dirty_at, get::<u8>(context + p.graphics_dirty_at) | 0x10);
        victory_gpu::rootsize::learned(false, address, size);
        size
    }
}

/// In place of `cctx_set_root_srv(context, address, size) -> size`.
pub extern "system" fn compute_root_view(context: usize, address: u64, size: u64) -> u64 {
    let p = &at().p;
    // SAFETY: the title's recording context, alive for this call.
    unsafe {
        let size = u64::from(size as u32);
        put::<u64>(context + p.compute_address_at, address);
        put::<u64>(context + p.compute_size_at, size);
        put::<u8>(context + p.compute_dirty_at, get::<u8>(context + p.compute_dirty_at) | 0x10);
        victory_gpu::rootsize::learned(true, address, size);
        size
    }
}

/// In place of `xmem_bvh_title_geometry_from_drawable_q(out, geometry,
/// opaque, own_format)`: the 48-byte geometry `out` from the drawable's
/// `geometry` (+8 the vertex buffer, whose +0x40 is its format; +0x10 the
/// index buffer; +0x40 the packed index object, if any, whose +0 is a
/// buffer and +0xA its dword index count in the low 23 bits, in
/// triangles).
pub extern "system" fn bvh_geometry(out: usize, geometry: usize, opaque: u64, own_format: u64) -> u64 {
    // SAFETY: the title's objects, alive for this call.
    unsafe {
        let packed = get::<usize>(geometry + 0x40);
        let vb = get::<usize>(geometry + 8);
        let ib = get::<usize>(geometry + 0x10);
        let indices = if packed != 0 { (get::<u32>(packed + 0xA) & 0x7F_FFFF).wrapping_mul(3) } else { get::<u32>(ib + 8) };
        let format = get::<usize>(vb + 0x40);
        let flags = ((opaque as u8).wrapping_add(opaque as u8) | (get::<u8>(out) & 0xF8)).wrapping_add(1);
        put::<u8>(out, flags);
        put::<u64>(out + 8, get::<u64>(vb + 0x38));
        put::<u8>(out + 0x18, 6);
        put::<u16>(out + 0x1A, 12);
        put::<u32>(out + 0x24, get::<u32>(format));
        put::<u32>(out + 0x1C, get::<u32>(format + 0x138) >> 10);
        put::<u32>(out + 0x20, indices);
        if packed != 0 || ib == 0 {
            put::<u64>(out + 0x10, 0);
            put::<u8>(out + 0x19, 0x39);
        } else {
            put::<u64>(out + 0x10, get::<u64>(ib + 0x38));
            put::<u8>(out + 0x19, if get::<u16>(ib + 0xC) & 0xFFF == 2 { 0x39 } else { 0x2A });
        }
        put::<u64>(out + 0x28, 0);
        if own_format as u8 != 0 {
            put::<u8>(out + 0x18, get::<u8>(format + 0x104));
            put::<u16>(out + 0x1A, u16::from(get::<u8>(format + 0xD0)));
        }
        if packed != 0 {
            put::<u64>(out + 0x10, get::<u64>(get::<usize>(packed) + 0x38));
            put::<u8>(out + 0x19, 0x35);
        }
        put::<u64>(out + 0x28, 0);
    }
    0
}

/// Reference compute-graph alias creation. Native source aliases use the
/// exact synthetic address so the shared CREATE handler can attach the
/// same allocation lifetime. Ordinary sources retain the original ABI.
pub extern "system" fn uav_alias(slot:usize,key:u64,source:usize)->u64{
    let original:extern "system" fn(usize,u64,usize)->u64=unsafe{std::mem::transmute(UAV_ALIAS.load(Ordering::Acquire))};
    if slot==0 || source==0{return original(slot,key,source);}
    let a=at();let c=&a.p.calls;
    unsafe{
        let size=get::<u32>(source+0x28);
        let buffer=get::<usize>(source+0x10);
        if buffer==0{return original(slot,key,source);}
        let gpu=get::<u64>(buffer+0x38);
        if !victory_gpu::semantic_observer::holds_piece(gpu,1){return original(slot,key,source);}
        if size==0 || !size.is_multiple_of(2){return 0;}
        let Some(memory)=victory_gpu::semantic_observer::piece_alias_source(buffer,size as usize)else{return 0;};
        let mut init=[0u8;0x28];
        init[0x10..0x18].copy_from_slice(&memory.to_le_bytes());
        init[0x18..0x20].copy_from_slice(&u64::from(size).to_le_bytes());
        let bits:extern "system" fn(u64)->u64=std::mem::transmute(a.f(c.bits_per_element));
        let stride=(bits(0x39) as u32)>>3;
        let new_rw:extern "system" fn(u64,u64,u64,*const u8,u64,u64,u64,u64,u64)->usize=
            std::mem::transmute(a.f(c.new_rw));
        let made=new_rw(u64::from(size>>1),u64::from(stride),0,init.as_ptr(),0x88,0,0xff,0x39,0);
        put::<usize>(slot+0x10,made);
        let views_release:extern "system" fn(usize)->u64=std::mem::transmute(a.f(c.alias_views_release));
        let counted=&*((slot+8) as *const std::sync::atomic::AtomicU32);
        if made==0{
            put::<u64>(slot,0);counted.swap(0,Ordering::SeqCst);
            views_release(slot+0x18);put::<usize>(slot+0x10,0);
            return 0;
        }
        let make_views:extern "system" fn(usize,usize)->u64=std::mem::transmute(a.f(c.alias_make_views));
        make_views(slot+0x18,made);
        if get::<u64>(slot+0x18)==0 || get::<u64>(slot+0x20)==0{
            views_release(slot+0x18);
            let release:extern "system" fn(usize)->u64=std::mem::transmute(a.f(c.buffer_release));
            release(made);put::<u64>(slot,0);counted.swap(0,Ordering::SeqCst);
            put::<usize>(slot+0x10,0);return 0;
        }
        put::<u64>(slot,key);counted.swap(1,Ordering::SeqCst);
        1
    }
}

/// The title's `tex_lock`.
///
/// # Safety
/// `lock` is a live lock whose resource (+0x30) is live.
unsafe fn lock_resource(lock: usize) -> bool {
    let a = at();
    // SAFETY: by the contract, throughout; the functions are the title's.
    unsafe {
        let r = get::<usize>(lock + 0x30);
        let mem_flags = get::<u16>(r + 0x10);
        let kind = mem_flags & 0x1F80;
        let bytes = get::<u32>(r + 8).wrapping_mul(u32::from(get::<u16>(r + 0xC) & 0xFFF));
        let added = if mem_flags & 0x2040 != 0 { u64::from(get::<u32>(r + 0x14)) } else { 0 };
        // A texture: the subresource's range of its plane's layout, mapped.
        if kind == 0x980 {
            let sub = get::<u32>(lock + 0x38);
            let mips = u32::from(get::<u8>(r + 0x42));
            let resource = get::<usize>(r + 0x20);
            let mip = sub % mips;
            let format = get::<u8>(r + 0x3F);
            let planes = if format == 0x14 || format == 0x76 { 2 } else { 1 };
            let slice = sub / mips / planes;
            let arrays = if get::<u8>(r + 0x3E) != 3 { u32::from(get::<u16>(r + 0x3C)) } else { 1 };
            let plane = sub / arrays.wrapping_mul(mips);
            let swizzle = (mem_flags & 0xFF00) | ((mem_flags & 0xFF) >> 3 & 3);
            let mut layout = [0u64; 0x6D0 / 8];
            let plane_layout: extern "system" fn(*mut u64, usize, u64, u64, u64) -> u64 =
                std::mem::transmute(a.f(a.p.calls.plane_layout));
            plane_layout(layout.as_mut_ptr(), r + 0x38, u64::from(get::<u16>(r + 0xE)), u64::from(swizzle), u64::from(plane));
            let bytes_of = |at: usize| get::<u64>(layout.as_ptr() as usize + at);
            let level = 0x38 + 0x70 * mip as usize;
            let offset = u64::from(slice).wrapping_mul(bytes_of(0x10)).wrapping_add(bytes_of(level + 8));
            let size = bytes_of(level);
            let pitch = get::<u32>(layout.as_ptr() as usize + level + 0x1C);
            let slice_pitch = bytes_of(level + 0x10) as u32;
            let range: [u64; 2] = [u64::from(offset as u32), u64::from((size as u32).wrapping_add(offset as u32))];
            let map: extern "system" fn(usize, u32, *const u64, usize) -> i32 =
                std::mem::transmute(get::<usize>(get::<usize>(resource) + 0x40));
            let hr = map(resource, 0, range.as_ptr(), lock);
            a.check(hr);
            if hr < 0 {
                return false;
            }
            put::<u32>(lock + 8, pitch);
            put::<u32>(lock + 0xC, slice_pitch);
            put::<u32>(lock + 0x18, size as u32);
            put::<usize>(lock + 0x10, resource);
            put::<u64>(lock, a.b_to_a(u64::from(offset as u32).wrapping_add(get::<u64>(lock))));
            return true;
        }
        // Format 44 with memory: its memory and the subresource's offset.
        if kind == 0x1600 && get::<u64>(r + 0x18) != 0 {
            let memory = a.b_to_a(get::<u64>(r + 0x18));
            put::<u64>(lock, memory.wrapping_add(u64::from(get::<u32>(lock + 0x38))));
            put::<u64>(lock + 8, 0);
            put::<u32>(lock + 0x18, bytes);
            put::<u64>(lock + 0x10, 0);
            return true;
        }
        let resource = get::<usize>(r + 0x20);
        // No resource object: its memory, where the CPU has the bytes.
        if resource == 0 {
            put::<u64>(lock, get::<u64>(r + 0x18).wrapping_add(added));
            put::<u64>(lock + 8, 0);
            put::<u32>(lock + 0x18, bytes);
            put::<u64>(lock + 0x10, 0);
            return true;
        }
        // A resource object: the whole buffer mapped.
        let range: [u64; 2] = [0, u64::from(bytes)];
        let map: extern "system" fn(usize, u32, *const u64, usize) -> i32 =
            std::mem::transmute(get::<usize>(get::<usize>(resource) + 0x40));
        let hr = map(resource, get::<u32>(lock + 0x38), range.as_ptr(), lock);
        a.check(hr);
        if hr < 0 {
            return false;
        }
        put::<u64>(lock + 8, 0);
        put::<u32>(lock + 0x18, bytes);
        put::<usize>(lock + 0x10, resource);
        put::<u64>(lock, get::<u64>(lock).wrapping_add(added));
        true
    }
}

// Reference vertex-copy fills: the owner holds its copy at +32 and
// that copy holds the buffer at +32. Capture only after the actual fill.
fn vertex_copy_filled<const N:usize>(owner:u64,b:u64,c:u64,d:u64)->u64{
    let original:Four=unsafe{std::mem::transmute(FILLS[N].load(Ordering::Acquire))};
    let result=original(owner,b,c,d);
    let (system,len)=unsafe{
        if owner==0{return result;}
        let copy=get::<usize>(owner as usize+32);
        if copy==0{return result;}
        let buffer=get::<usize>(copy+32);
        if buffer==0{return result;}
        let len=(get::<u32>(buffer+8) as usize)*usize::from(get::<u16>(buffer+0xc)&0xfff);
        (get::<u64>(buffer+0x18) as usize,len)
    };
    if len!=0 && victory_gpu::semantic_observer::has_piece_fill_targets(system,len){
        let copied=crate::pager_front::with_streamed(system,len,||unsafe{
            victory_gpu::semantic_observer::fill_piece_memory(system,len)
        });
        assert_eq!(copied,Some(true),"live Piece fill not captured at title boundary");
    }
    result
}
pub extern "system" fn vertex_copy_filled_0(a:u64,b:u64,c:u64,d:u64)->u64{vertex_copy_filled::<0>(a,b,c,d)}
pub extern "system" fn vertex_copy_filled_1(a:u64,b:u64,c:u64,d:u64)->u64{vertex_copy_filled::<1>(a,b,c,d)}
pub extern "system" fn vertex_copy_filled_2(a:u64,b:u64,c:u64,d:u64)->u64{vertex_copy_filled::<2>(a,b,c,d)}
