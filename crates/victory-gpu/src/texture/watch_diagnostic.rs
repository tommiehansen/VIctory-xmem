use super::*;
use crate::watch::texture_watch_probe as probe;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Memory::*;

fn make_staging(memory: *const u8, width: u32) -> Staging {
    let words: [u32;14] = [3,0,0,0,width,0,width,65537,10,1,0,256,3_145_728,0];
    let desc: crate::resource::ResourceDesc = unsafe { std::mem::transmute(words) };
    let layout = crate::resource::texture_layout(&desc).unwrap().planes[0].layout.clone();
    let read = layout.size as usize;
    let pitch = (width*8).next_multiple_of(256);
    let total = u64::from(pitch)*u64::from(width);
    let (buffer,data) = host().unwrap().texture_staging(total).unwrap();
    let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
        Offset: 0,
        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
            Format: DXGI_FORMAT(10), Width: width, Height: width, Depth: 1, RowPitch: pitch
        }
    };
    STAGED[0].fetch_add(1,Relaxed);
    STAGED[1].fetch_add(total,Relaxed);
    Staging {
        buffer, base:0, _piece:None, data, from_recheck:AtomicBool::new(false),
        footprints:vec![footprint], rows:vec![width], layout, mips:1, first:0, level0:0,
        partly_first:AtomicU32::new(0), valid_first:AtomicU32::new(0), read, serial:0,
        holds:Arc::new(Mutex::new(None)), once:AtomicBool::new(false), bytes:total,
        shape:desc.shape(), memory, last:Mutex::default(), dirty:AtomicBool::new(true),
        dirty_levels:AtomicU32::new(u32::MAX), uploaded:AtomicBool::new(false),
        staged:AtomicBool::new(false), used:AtomicU64::new(0), expected:AtomicU64::new(0),
    }
}
fn check(s:&Staging) {
    let tiled = unsafe { std::slice::from_raw_parts(s.memory,s.read) };
    let mut expected = vec![0u8;s.bytes as usize];
    let pitch = s.footprints[0].Footprint.RowPitch as usize;
    s.layout.detile(tiled,0,0,&mut expected,pitch,pitch*s.rows[0] as usize).unwrap();
    let got = unsafe { std::slice::from_raw_parts(s.data,s.bytes as usize) };
    let row = s.shape[0] as usize*8;
    for y in 0..s.rows[0] as usize {
        assert_eq!(&got[y*pitch..y*pitch+row],&expected[y*pitch..y*pitch+row]);
    }
    assert!(s.staged.load(Relaxed));
    assert_eq!(s.valid_first.load(Relaxed),0);
}
fn refresh(s:&Staging, kind:&str, phase:&str, reps:usize) {
    probe::begin();
    let start = Instant::now();
    let mut read = 0usize;
    for _ in 0..reps { read += s.refresh_timed(); }
    let elapsed = start.elapsed().as_nanos();
    let p = probe::end();
    check(s);
    println!("TEX_WATCH_DIAG kind={kind} phase={phase} width={} reps={reps} read={read} elapsed_ns={elapsed} sample={p:?}",s.shape[0]);
    assert!(p.calls[0] >= reps as u64);
    assert_eq!(p.paths[0].iter().sum::<u64>(),p.calls[0]);
    assert_eq!(p.paths[1].iter().sum::<u64>(),p.calls[1]);
}
#[test]
fn texture_watch_actual_refresh_diagnostic() {
    // one mip, known tiled layout; no production path replacement
    for width in [128u32,512] {
        let size = 8*1024*1024;
        for kind in ["watched","view","plain"] {
            let mut section = std::ptr::null_mut();
            let at = unsafe {
                if kind=="view" {
                    section = CreateFileMappingW(INVALID_HANDLE_VALUE,std::ptr::null(),PAGE_READWRITE,0,size as u32,std::ptr::null());
                    assert!(!section.is_null());
                    MapViewOfFile(section,FILE_MAP_WRITE,0,0,size).Value
                } else {
                    VirtualAlloc(std::ptr::null(),size,MEM_COMMIT|MEM_RESERVE|if kind=="watched" {0x20_0000} else {0},PAGE_READWRITE)
                }
            }.cast::<u8>();
            assert!(!at.is_null());
            unsafe { at.write_bytes(0x55,size); }
            let s = make_staging(at,width);
            assert!(s.read<=size);
            refresh(&s,kind,"initial",1);
            refresh(&s,kind,"clean",128);
            for i in 0..8 {
                unsafe { at.add((i*65536)%s.read).write_volatile(0xa7); }
                refresh(&s,kind,"dirty",1);
            }
            if kind=="watched" {
                crate::watch::ask_once(&[(at as usize,at as usize+s.read)]);
                refresh(&s,kind,"ahead",128);
                crate::watch::ask_once_end();
            }
            crate::watch::title_memory_remapped(at as usize,size);
            unsafe { at.write_bytes(0x6a,s.read); }
            refresh(&s,kind,"remap",1);
            drop(s);
            crate::watch::title_memory_unmapping(at as usize,size);
            unsafe {
                if kind=="view" {
                    assert_ne!(UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS{Value:at.cast()}),0);
                    CloseHandle(section);
                } else { assert_ne!(VirtualFree(at.cast(),0,MEM_RELEASE),0); }
            }
        }
    }
}
