use super::*;
use crate::watch::{self,TEXTURE_FILTER};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Memory::*;

fn make_staging(memory: *const u8, width: u32, mips: u32) -> Staging {
    let words: [u32;14] = [3,0,0,0,width,0,width,(mips<<16)|1,10,1,0,256,3_145_728,0];
    let desc: crate::resource::ResourceDesc = unsafe { std::mem::transmute(words) };
    let layout = crate::resource::texture_layout(&desc).unwrap().planes[0].layout.clone();
    let read = layout.size as usize;
    let mut total=0u64;
    let mut footprints=Vec::new();
    let mut rows=Vec::new();
    for mip in 0..mips {
        let side=(width>>mip).max(1);
        let pitch=(side*8).next_multiple_of(256);
        total=total.next_multiple_of(512);
        footprints.push(D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
            Offset:total,
            Footprint:D3D12_SUBRESOURCE_FOOTPRINT {
                Format:DXGI_FORMAT(10), Width:side, Height:side, Depth:1, RowPitch:pitch,
            },
        });
        rows.push(side);
        total+=u64::from(pitch)*u64::from(side);
    }
    let (buffer,data)=host().unwrap().texture_staging(total).unwrap();
    STAGED[0].fetch_add(1,Relaxed);
    STAGED[1].fetch_add(total,Relaxed);
    Staging {
        buffer, base:0, _piece:None, data, from_recheck:AtomicBool::new(false),
        footprints, rows, layout, mips, first:0, level0:0,
        partly_first:AtomicU32::new(0), valid_first:AtomicU32::new(0), read, serial:0,
        holds:Arc::new(Mutex::new(None)), once:AtomicBool::new(false), bytes:total,
        shape:desc.shape(), memory, last:Mutex::default(), dirty:AtomicBool::new(true),
        dirty_levels:AtomicU32::new(u32::MAX), uploaded:AtomicBool::new(false),
        staged:AtomicBool::new(false), used:AtomicU64::new(0), expected:AtomicU64::new(0),
    }
}

fn check(s:&Staging) {
    let tiled=unsafe {std::slice::from_raw_parts(s.memory,s.read)};
    let got=unsafe {std::slice::from_raw_parts(s.data,s.bytes as usize)};
    for (i,f) in s.footprints.iter().enumerate() {
        let pitch=f.Footprint.RowPitch as usize;
        let rows=s.rows[i] as usize;
        let row=f.Footprint.Width as usize*8;
        let mut expected=vec![0u8;pitch*rows];
        s.layout.detile(tiled,i as u32,0,&mut expected,pitch,pitch*rows).unwrap();
        let offset=f.Offset as usize;
        for y in 0..rows {
            assert_eq!(&got[offset+y*pitch..offset+y*pitch+row],&expected[y*pitch..y*pitch+row],"mip {i} row {y}");
        }
    }
    assert!(s.staged.load(Relaxed));
    assert_eq!(s.valid_first.load(Relaxed),0);
}
struct Allocation { at:*mut u8, size:usize, section:windows_sys::Win32::Foundation::HANDLE }
impl Allocation {
    fn new(view:bool, watched:bool) -> Self {
        let size=8*1024*1024;
        let mut section=std::ptr::null_mut();
        let at=unsafe {
            if view {
                section=CreateFileMappingW(INVALID_HANDLE_VALUE,std::ptr::null(),PAGE_READWRITE,0,size as u32,std::ptr::null());
                assert!(!section.is_null());
                MapViewOfFile(section,FILE_MAP_WRITE,0,0,size).Value
            } else {
                VirtualAlloc(std::ptr::null_mut(),size,MEM_COMMIT|MEM_RESERVE|if watched {0x20_0000}else{0},PAGE_READWRITE)
            }
        }.cast::<u8>();
        assert!(!at.is_null());
        unsafe {at.write_bytes(0x55,size);}
        Self{at,size,section}
    }
}
impl Drop for Allocation {
    fn drop(&mut self) {
        watch::title_memory_unmapping(self.at as usize,self.size);
        unsafe {
            if self.section.is_null() {assert_ne!(VirtualFree(self.at.cast(),0,MEM_RELEASE),0);}
            else {
                assert_ne!(UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS{Value:self.at.cast()}),0);
                CloseHandle(self.section);
            }
        }
    }
}
#[test]
fn texture_journal_refresh_controls() {
    for enabled in [false,true] {
        TEXTURE_FILTER.store(enabled,Relaxed);
        for view in [false,true] {
            let a=Allocation::new(view,!view);
            let s=make_staging(a.at,512,4);
            s.refresh_timed();check(&s);
            s.refresh_timed();check(&s);
            for i in 0..4 {
                let offset=(s.layout.mips[i].offset as usize+8).min(s.read-1);
                unsafe {a.at.add(offset).write_volatile(0x80+i as u8);}
                s.refresh_timed();check(&s);
            }
            if !view {
                watch::ask_once(&[(a.at as usize,a.at as usize+s.read)]);
                s.refresh_timed();check(&s);
                watch::ask_once_end();
            }
            let coming=watch::title_memory_coming(&[(a.at as usize,s.read)]);
            assert_eq!(s.refresh_timed(),0);
            assert_eq!(s.last.lock().unwrap().asked,0);
            drop(coming);
            watch::title_memory_remapped(a.at as usize,a.size);
            unsafe {a.at.write_bytes(0x6a,s.read);}
            s.refresh_timed();check(&s);
            // invalidated epoch must force a complete refresh
            s.last.lock().unwrap().asked=0;
            s.refresh_timed();check(&s);
        }
    }
    TEXTURE_FILTER.store(true,Relaxed);
    println!("TEX_JOURNAL_REFRESH_PASS modes=2 mappings=2 mips=4 coming=1 remap=1 zero_epoch=1");
}
fn matrix(blocks:usize,clean_reps:usize,dirty_reps:usize) {
    for width in [128u32,512] {
        for kind in ["view","watched","ahead","plain","dirty_view","dirty_watched"] {
            let view=kind=="view"||kind=="dirty_view";
            let dirty=kind.starts_with("dirty");
            let a=Allocation::new(view,kind!="plain"&&!view);
            let s=make_staging(a.at,width,1);
            for block in 0..blocks {
                for family in ["ab","aa"] {
                    for leg in 0..4 {
                        let enabled=family=="ab"&&((leg==1||leg==2)!=(block%2==1));
                        TEXTURE_FILTER.store(enabled,Relaxed);
                        watch::ask_once_end();
                        watch::title_memory_remapped(a.at as usize,a.size);
                        unsafe {a.at.write_bytes(0x51+(leg as u8),s.read);}
                        *s.last.lock().unwrap()=Last::default();
                        s.refresh_timed();check(&s);
                        if kind=="ahead" {watch::ask_once(&[(a.at as usize,a.at as usize+s.read)]);}
                        // identical warmup outside timed region
                        for _ in 0..16 {s.refresh_timed();}
                        let reps=if dirty {dirty_reps}else{clean_reps};
                        let mut ns=0u128;
                        let mut read=0usize;
                        if dirty {
                            for i in 0..reps {
                                unsafe {a.at.add((i*65536)%s.read).write_volatile(0x80+(i%63) as u8);}
                                let t=Instant::now();
                                read+=s.refresh_timed();
                                ns+=t.elapsed().as_nanos();
                                check(&s);
                            }
                        } else {
                            let t=Instant::now();
                            for _ in 0..reps {read+=s.refresh_timed();}
                            ns=t.elapsed().as_nanos();
                            check(&s);
                        }
                        watch::ask_once_end();
                        assert!(ns>0);
                        println!("TEX_JOURNAL_PAIR kind={kind} width={width} block={block} family={family} leg={leg} enabled={enabled} reps={reps} ns={ns} read={read} exact=1");
                    }
                }
            }
        }
    }
    TEXTURE_FILTER.store(true,Relaxed);
}
#[test]
fn texture_journal_smoke() {matrix(1,32,2);}
#[test]
#[ignore="native paired timing"]
fn texture_journal_paired() {matrix(12,2048,8);}

#[test]
fn texture_journal_registered_alias_audit() {
    struct FrameReset;
    impl Drop for FrameReset {
        fn drop(&mut self) {crate::frame::set_test_frame(None);}
    }
    let _reset=FrameReset;
    for enabled in [false,true] {
        TEXTURE_FILTER.store(enabled,Relaxed);
        crate::frame::set_test_frame(Some(10));
        let a=Allocation::new(true,false);
        let at=a.at as usize;
        let section=a.section as usize;
        let other=unsafe {MapViewOfFile(a.section,FILE_MAP_WRITE,0,0,a.size)};
        let alias=other.Value as usize;
        assert_ne!(alias,0);
        crate::inplace::title_memory_view(at,a.size,section,0);
        crate::inplace::title_memory_view(alias,a.size,section,0);
        let s=make_staging(a.at,512,4);
        assert!(s.refresh_timed()>0);
        check(&s);
        {
            let last=s.last.lock().unwrap();
            assert_eq!(last.levels.len(),4,"registered mip path must activate");
            assert!(last.levels.iter().all(|l|l.hash.is_some()&&l.version!=0));
            assert!(last.levels.iter().all(|l|l.checked==10));
        }
        crate::frame::set_test_frame(Some(11));
        assert_eq!(s.refresh_timed(),0,"clean registered levels must skip");
        assert!(s.last.lock().unwrap().levels.iter().all(|l|l.checked==10));
        crate::frame::set_test_frame(Some(10+AUDIT_FRAMES));
        assert!(s.refresh_timed()>0,"audit must read clean levels");
        check(&s);
        assert!(s.last.lock().unwrap().levels.iter().all(|l|l.checked==10+AUDIT_FRAMES));
        crate::frame::set_test_frame(Some(11+AUDIT_FRAMES));
        assert_eq!(s.refresh_timed(),0);
        for i in 0..4 {
            let off=(s.layout.mips[i].offset as usize+8).min(s.read-1);
            unsafe {((alias+off) as *mut u8).write_volatile(0xa1+i as u8);}
            assert!(s.refresh_timed()>0,"alias write must refresh mip {i}");
            check(&s);
        }
        watch::title_memory_unmapping(alias,a.size);
        unsafe {assert_ne!(UnmapViewOfFile(other),0);}
        let other=unsafe {MapViewOfFile(a.section,FILE_MAP_WRITE,0,0,a.size)};
        let alias=other.Value as usize;
        assert_ne!(alias,0);
        crate::inplace::title_memory_view(alias,a.size,section,0);
        unsafe {((alias+16) as *mut u8).write_volatile(0x9b);}
        s.refresh_timed();
        check(&s);
        drop(s);
        watch::title_memory_unmapping(alias,a.size);
        unsafe {assert_ne!(UnmapViewOfFile(other),0);}
    }
    TEXTURE_FILTER.store(true,Relaxed);
    println!("TEX_JOURNAL_ALIAS_AUDIT_PASS modes=2 mips=4 alias_writes=8 alias_remaps=2 audits=2");
}
