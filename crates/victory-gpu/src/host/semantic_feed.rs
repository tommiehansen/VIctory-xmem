// SPDX-License-Identifier: GPL-3.0-or-later
//! One persistent device-local graphics replica, backed by the unified
//! semantic registry and the existing CardPlan queue/retirement path.
//! Admission is separate from binding: the caller must establish the exact
//! registered resource and absence of legacy/UMA aliases before exposing it.

use super::{Host, send, fail};
use crate::shadow::Shadow;
use crate::semantic_heap::HeapProof;
use crate::semantic_memory::Span;
use windows::Win32::Graphics::Direct3D12::{ID3D12Resource,D3D12_RESOURCE_DIMENSION_BUFFER,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_HEAP_PROPERTIES,D3D12_HEAP_TYPE_DEFAULT};
use windows::core::{Interface,IUnknown};
use std::sync::{Arc,Mutex,OnceLock};

pub(crate) struct Replica {
    pub(crate) shadow:Arc<Shadow>,
    // Canonical COM identity; the live ID3D12Resource keeps it valid.
    identity:usize,
    diagnostic:bool,
    pub(crate) proof:HeapProof,
}

static REPLICA:OnceLock<Replica>=OnceLock::new();
static MAKING:Mutex<()>=Mutex::new(());

/// Attach a persistent resource whose caller has proved exclusive identity.
/// Host allocation happens before the registry lock; initial bytes are
/// captured before publication. GPU-owned bytes must already have been
/// initialized by an ordered producer, or the registry refuses admission.
/// # Safety
/// Caller proves no competing view/replica, exact resource extent, actual
/// producer ordering and initial GPU-owned bytes (not just a boolean guess).
pub(crate) unsafe fn admit(
    span:Span, buffer:ID3D12Resource, gpu_initialized:bool, diagnostic:bool,
) -> Option<&'static Replica> {
    unsafe{admit_impl(span,buffer,gpu_initialized,diagnostic,false)}
}

unsafe fn admit_impl(span:Span,buffer:ID3D12Resource,gpu_initialized:bool,diagnostic:bool,initial_full:bool)->Option<&'static Replica>{
    let _making=MAKING.lock().unwrap_or_else(|e|e.into_inner());
    if let Some(replica)=REPLICA.get() {
        return (replica.proof.span==span
            && replica.shadow.buffer==buffer
            && crate::semantic_observer::graphics_current(&replica.proof)).then_some(replica);
    }
    // SAFETY: caller provides a live resource. A texture, upload heap,
    // placed/shared heap or buffer without UAV permission is not a replica.
    let desc=unsafe {buffer.GetDesc()};
    let mut props=D3D12_HEAP_PROPERTIES::default();
    if desc.Dimension!=D3D12_RESOURCE_DIMENSION_BUFFER || desc.Width<span.len() as u64
        || desc.Flags.0 & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.0==0
        || unsafe {buffer.GetHeapProperties(Some(&mut props),None)}.is_err()
        || props.Type!=D3D12_HEAP_TYPE_DEFAULT || unsafe {buffer.GetGPUVirtualAddress()}==0
        || crate::inplace::shown_bytes(span.start(),span.len()).is_some() {
        return None;
    }
    let identity=buffer.cast::<IUnknown>().ok()?.as_raw() as usize;
    let arena=if diagnostic {None}else{
        super::host().and_then(|host|send::EventStaging::reserve_initial(host,span.len()))
    };
    let proof=if initial_full {crate::semantic_observer::begin_graphics_full(span,arena)?}
        else{crate::semantic_observer::begin_graphics(span,gpu_initialized,diagnostic,arena)?};
    assert!(REPLICA.set(Replica{shadow:Arc::new(Shadow::semantic_replica(buffer,span)),identity,proof,diagnostic}).is_ok(),"semantic replica published twice");
    REPLICA.get()
}

/// Reference first-use path: exact registered outer reservation, one
/// initial full fill, then only immutable engine announcements. Existing
/// legacy exposure, unknown ownership, aliasing and unknown budget refuse.
pub(crate) fn try_admit(span:Span)->Option<Arc<Shadow>>{
    if !crate::semantic_observer::graphics_candidate(span){return None;}
    let host=super::host()?;
    if !host.piece_budget_allows(span.len() as u64){return None;}
    let buffer=host.uav_buffer(span.len() as u64)?;
    let replica=unsafe{admit_impl(span,buffer,false,false,true)}?;
    tracing::info!(start=span.start(),bytes=span.len(),"semantic graphics heap admitted; event copy lane active");
    Some(replica.shadow.clone())
}

/// Route every admitted view to the same native resource; never mix replicas.
pub(crate) fn lookup(address:u64,len:u64)->Option<Arc<Shadow>> {
    let replica=REPLICA.get()?;
    if !overlaps(address,len) {return None;}
    let span=Span::new(address as usize,len.max(1) as usize)
        .unwrap_or_else(||fail(format_args!("invalid overlapping semantic graphics range")));
    if !replica.proof.span.contains(span) || !crate::semantic_observer::graphics_current(&replica.proof) {
        fail(format_args!("semantic graphics view straddles or outlives its admission"));
    }
    Some(replica.shadow.clone())
}

pub(crate) fn overlaps(start:u64,len:u64)->bool {
    REPLICA.get().is_some_and(|r| {
        let end=start.saturating_add(len.max(1));
        start < r.proof.span.end() as u64 && (r.proof.span.start() as u64)<end
    })
}

/// Directory mapping must be the same resource and exact offset as the root
/// bindings. Never turn a mixed-ownership page into a writable descriptor.
pub(crate) fn directory_page(start:u64,len:u64)->Option<(Arc<Shadow>,bool)> {
    if !overlaps(start,len) {return None;}
    let r=REPLICA.get().unwrap();
    let span=Span::new(start as usize,len as usize)
        .unwrap_or_else(||fail(format_args!("invalid semantic directory page")));
    let writable=r.proof.page_writable(span)
        .unwrap_or_else(||fail(format_args!("semantic directory page has mixed ownership or straddles the replica")));
    let shadow=lookup(start,len).expect("overlap was established");
    Some((shadow,writable))
}

pub(crate) fn reject_legacy_overlap(start:u64,len:u64) {
    if len!=0 && overlaps(start,len) {
        fail(format_args!("legacy window overlaps the semantic graphics replica"));
    }
}

pub(crate) fn admitted()->bool {REPLICA.get().is_some()}

/// Check the exact ownership epoch even for an upload-free consumer.
pub(super) fn validate_consumer() {
    let r=REPLICA.get().expect("marked semantic consumer");
    if !crate::semantic_observer::graphics_current(&r.proof) {
        fail(format_args!("semantic ownership changed before consumer execution"));
    }
}

pub(crate) fn is_resource(object:&IUnknown)->bool {
    REPLICA.get().is_some_and(|r|r.identity==object.as_raw() as usize)
}

pub(crate) fn diagnostic()->bool {
    REPLICA.get().is_some_and(|r|r.diagnostic)
}

pub(crate) fn read_proof(address:usize,len:usize,check:bool) {
    let r=REPLICA.get().expect("semantic replica");
    if len==0 { return; }
    let valid=Span::new(address,len).is_some_and(|span| {
        r.proof.span.contains(span)
            && crate::semantic_observer::graphics_current(&r.proof)
            && (!check || !r.diagnostic || crate::semantic_observer::check_graphics(span))
    });
    if !valid { fail(format_args!("semantic graphics read proof failed")); }
}

/// Any GPU-only byte in a source means title memory cannot supply the
/// complete range. A mixed source must likewise come from the replica.
pub(crate) fn gpu_owned_source(address:usize,len:usize)->bool {
    if len==0 || !overlaps(address as u64,len as u64) {return false;}
    read_proof(address,len,false);
    let r=REPLICA.get().unwrap();
    let at=address-r.proof.span.start();
    crate::semantic_ranges::intersection(&r.proof.excluded,at,at+len).is_some()
}

pub(crate) fn gpu_write(address:usize,len:usize) {
    read_proof(address,len,false);
    if len==0 { return; }
    let r=REPLICA.get().unwrap();
    let at=address-r.proof.span.start();
    if !crate::semantic_ranges::intersection(&r.proof.excluded,at,at+len).is_some_and(|(a,b)|a<=at && at+len<=b) {
        fail(format_args!("GPU write outside the exact semantic ownership proof"));
    }
}

/// The submission lock is held by Host::submit. Capture ordering is under
/// the registry lock, but allocation/staging happens after it is released.
/// A poisoned proof or allocation failure after publication is fatal;
/// no stale legacy destination can replace this replica.
pub(super) fn prepare(host:&Host)->Option<send::EventUpload> {
    let replica=REPLICA.get()?;
    if crate::semantic_observer::replica_clean_cut(&replica.proof){return None;}
    let captured=crate::semantic_observer::take_graphics(&replica.proof)
        .unwrap_or_else(|_|fail(format_args!("semantic graphics proof or original submission boundary invalidated after admission")));
    let captured=captured?;
    let replenish=captured.replenish;
    let upload=send::EventUpload::from_capture(host,captured,replica.shadow.buffer.clone())
        .unwrap_or_else(||fail(format_args!("semantic graphics staging allocation failed after admission")));
    if replenish {
        if let Some(arena)=send::EventStaging::reserve(host) {
            crate::semantic_observer::install_graphics_staging(&replica.proof,arena);
        }
    }
    if !crate::semantic_observer::graphics_current(&replica.proof) {
        fail(format_args!("semantic graphics ownership changed while staging"));
    }
    Some(upload)
}

#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore="requires explicit WARP adapter; run in a separate process"]
fn dr15_graphics_replica_warp_exact() {
    use super::*;
    use windows::core::Interface;
    use crate::semantic_observer as events;
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let host=super::host().expect("WARP device");
    let _submission=host.submitted.lock().unwrap_or_else(|e|e.into_inner());
    const N:usize=8192;
    let mut title=vec![0x31u8;N];
    let base=title.as_ptr() as usize;
    let span=Span::new(base,N).unwrap();
    let own=[(base+2048,base+3072)];
    let card=host.uav_buffer(N as u64).expect("persistent default resource");
    let back=host.read_back_buffer(N as u64).expect("readback");
    // Ordered producer establishes GPU-owned sentinel before the initial
    // CPU-owned snapshot. This is not a CPU read of the GPU-owned region.
    let mut producer=send::EventBatch::new(N,&[]);
    let mut gpu_seed=[0x5du8;1024];gpu_seed[..128].fill(0x71);
    assert!(producer.capture(host,2048,&gpu_seed));
    let init=host.card_before_events(Some(send::EventUpload::new(producer,card.clone(),&[])), false).unwrap();
    events::hooked();
    events::graphics_hooked();
    events::reserved(base,N,0,0x27,0);
    events::graphics_cards_own(&own);
    // SAFETY: this isolated resource has no other binding; its GPU-owned
    // producer was queued on the same direct queue above.
    let replica=unsafe { admit(span,card.clone(),true,true) }.expect("admission");
    assert_eq!(replica.proof.span,span);
    let bound=crate::shadow::find(base as u64,N as u64).unwrap();
    assert!(Arc::ptr_eq(&bound,&replica.shadow));
    assert!(Arc::ptr_eq(&bound,&crate::shadow::peek((base+128) as u64,256).unwrap()));
    assert!(Arc::ptr_eq(&bound,&crate::shadow::by_address(base as u64,N as u64).unwrap()));
    assert_eq!(bound.offset((base+128) as u64),128);
    assert!(!bound.asked_ahead());
    assert_eq!(bound.update(base,N),0);
    let first=host.card_before().expect("initial captured CPU bytes");
    let clean_boundary=events::submission_boundary();
    assert!(events::replica_clean_cut(&replica.proof));
    assert!(events::with_submission_boundary(clean_boundary,||
        events::replica_clean_cut(&replica.proof)));
    assert!(!events::with_submission_boundary(crate::semantic_heap::Boundary::default(),||
        events::replica_clean_cut(&replica.proof)));
    assert!(host.card_before().is_none(),"clean submission must not upload");
    title[1024..4096].fill(0x79);
    // Pause a real announcement inside the registry lock, before its
    // revision/bytes are changed. Even this unpublished mutation must
    // invalidate the previously drained cut, not wait or read stale data.
    let entered=std::sync::Barrier::new(2);
    let resume=std::sync::Barrier::new(2);
    std::thread::scope(|scope|{
        scope.spawn(||events::test_graphics_written_held(base+1024,3072,||{
            entered.wait();
            resume.wait();
        }));
        entered.wait();
        let rejected=!events::replica_clean_cut(&replica.proof);
        resume.wait();
        assert!(rejected,"unpublished in-progress producer must invalidate clean cut");
    });
    let early_boundary=events::submission_boundary();
    assert!(!events::replica_clean_cut(&replica.proof));
    let mut early_expected=title.clone();early_expected[2048..3072].copy_from_slice(&gpu_seed);
    title[1536..3584].fill(0xab);
    events::graphics_written(base+1536,2048,5);
    assert!(events::check_graphics(span));
    let mut expected=title.clone();
    expected[2048..3072].copy_from_slice(&gpu_seed);
    // Deferred consumer uses bytes as announced, not later source changes.
    title.fill(0xff);
    // An unrelated internal synchronous submission must not consume the
    // newer pending event revision ahead of the earlier title consumer.
    drop(_submission);
    let unrelated=host.new_list().expect("unrelated host list");
    unrelated.close();host.execute(&[&unrelated]);
    let _submission=host.submitted.lock().unwrap_or_else(|e|e.into_inner());
    let early_back=host.read_back_buffer(N as u64).expect("earlier consumer readback");
    let early=events::with_submission_boundary(early_boundary,||host.card_before()).expect("earlier event update");
    let (ea,el)=host.make_prelude().expect("earlier consumer list");
    unsafe {
        ea.Reset().unwrap();el.Reset(&ea,None).unwrap();
        el.CopyBufferRegion(&early_back,0,&bound.buffer,0,N as u64);el.Close().unwrap();
        host.queue.ExecuteCommandLists(&[Some(el.cast().unwrap())]);
    }
    let second=host.card_before().expect("event update");
    assert!(events::replica_clean_cut(&replica.proof));
    assert!(!events::with_submission_boundary(early_boundary,||
        events::replica_clean_cut(&replica.proof)));
    let (a,l)=host.make_prelude().expect("consumer list");
    unsafe {
        a.Reset().unwrap();l.Reset(&a,None).unwrap();
        l.CopyBufferRegion(&back,0,&bound.buffer,0,N as u64);l.Close().unwrap();
        host.queue.ExecuteCommandLists(&[Some(l.cast().unwrap())]);
        let fence:ID3D12Fence=host.device.CreateFence(0,D3D12_FENCE_FLAG_NONE).unwrap();
        let event=CreateEventW(None,false,false,None).unwrap();
        host.queue.Signal(&fence,1).unwrap();
        fence.SetEventOnCompletion(1,event).unwrap();
        assert_eq!(WaitForSingleObject(event,60_000).0,0);
        let _=windows::Win32::Foundation::CloseHandle(event);
        assert!(host.device.GetDeviceRemovedReason().is_ok());
        let mut data=std::ptr::null_mut();
        back.Map(0,None,Some(&mut data)).unwrap();
        assert!(!data.is_null());
        assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),N),expected.as_slice());
        back.Unmap(0,None);
        let mut early_data=std::ptr::null_mut();
        early_back.Map(0,None,Some(&mut early_data)).unwrap();
        assert!(!early_data.is_null());
        assert_eq!(std::slice::from_raw_parts(early_data.cast::<u8>(),N),early_expected.as_slice());
        early_back.Unmap(0,None);
        let completed=fence.GetCompletedValue();
        host.card_done(init,1,completed);host.card_done(first,1,completed);host.card_done(early,1,completed);host.card_done(second,1,completed);
    }
    // Actual list-time GPU copy from a GPU-owned source to a GPU-owned
    // destination. Title memory is deliberately wrong throughout.
    drop(_submission);
    let gpu_copy=host.new_list().expect("GPU-owned copy list");
    let _=crate::shadow::card_stats();
    assert!(gpu_copy.place_copy(base+2560,base+2048,128)==super::PlaceCopy::Copy);
    assert!(!gpu_copy.deferred().copies.iter().any(|step|matches!(step,super::Step::Placed(_))),
        "GPU-to-GPU semantic copies must not schedule CPU placed preparation");
    gpu_copy.keep(&back);
    unsafe {gpu_copy.list.CopyBufferRegion(&back,0,&bound.buffer,0,N as u64);}
    gpu_copy.close();host.execute(&[&gpu_copy]);
    let [uploaded,runs,_,_]=crate::shadow::card_stats();
    assert_eq!((uploaded,runs),(0,0),"GPU-only copy must not upload CPU bytes");
    expected[2560..2688].fill(0x71);
    unsafe {
        let mut data=std::ptr::null_mut();back.Map(0,None,Some(&mut data)).unwrap();
        assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),N),expected.as_slice());
        back.Unmap(0,None);
    }
    // A native-only recording can still have CPU completion obligations.
    // The empty landing shortcut must not discard callbacks, actual readback
    // or bottom-of-pipe values, even when there are no deferred CPU steps.
    let landing=host.new_list().expect("native completion list");
    let callbacks=Arc::new(std::sync::atomic::AtomicU64::new(0));
    let observed=callbacks.clone();
    let mut result=[0u8;16];
    let mut written=0u64;
    landing.mark_semantic_use();
    landing.keep(&bound.buffer);
    landing.keep(&back);
    unsafe{landing.list.CopyBufferRegion(&back,0,&bound.buffer,0,N as u64);}
    landing.after_gpu(move||{observed.fetch_add(1,std::sync::atomic::Ordering::Relaxed);});
    landing.defer_read_back(back.clone(),result.as_mut_ptr(),[16,1,16]);
    landing.defer_write((&mut written as *mut u64).cast(),crate::queue::Written::Value(0x1234),8);
    landing.close();
    assert!(landing.deferred().copies.is_empty());
    super::DR15_IDLE_EFFECTS_SKIPPED.set(0);
    super::DR15_IDLE_BVH_SKIPPED.set(0);
    host.execute(&[&landing]);
    assert_eq!(super::DR15_IDLE_EFFECTS_SKIPPED.replace(0),0,"nonempty completion work must retain the ordered scan");
    assert_eq!(super::DR15_IDLE_BVH_SKIPPED.replace(0),0,"nonempty completion work must retain the write scan");
    assert_eq!(callbacks.load(std::sync::atomic::Ordering::Relaxed),1);
    assert_eq!(result.as_slice(),&expected[..16]);
    assert_eq!(written,0x1234);
    println!("DR15_NATIVE_COMPLETION_EXACT callback=1 readback=16 write=8");

    // Mixed native heap and ordinary legacy buffer: the latter has a
    // separate committed DEFAULT destination. Its full raw run may join
    // the same COPY list, while a later short scatter run must stay direct.
    use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
    let other=unsafe {VirtualAlloc(std::ptr::null(),N,MEM_COMMIT|MEM_RESERVE|0x20_0000,PAGE_READWRITE)} as usize;
    assert_ne!(other,0);
    crate::watch::title_memory_allocated(other,N);
    let mut legacy_bytes=vec![0x5cu8;N];
    unsafe{std::ptr::copy_nonoverlapping(legacy_bytes.as_ptr(),other as *mut u8,N);}
    let legacy=crate::shadow::by_address(other as u64,N as u64).expect("independent legacy shadow");
    assert!(legacy.native_card_destination());
    let legacy_back=host.read_back_buffer(N as u64).expect("legacy readback");
    let _=super::DR15_MIXED_COPY_BATCHES.swap(0,std::sync::atomic::Ordering::Relaxed);
    for (i,(at,len)) in [(0,N),(128,4)].into_iter().enumerate(){
        legacy_bytes[at..at+len].fill(0x5c+i as u8);
        unsafe{std::ptr::copy_nonoverlapping(legacy_bytes[at..at+len].as_ptr(),(other+at) as *mut u8,len);}
        title[128..192].fill(0x90+i as u8);
        expected[128..192].fill(0x90+i as u8);
        events::graphics_written(base+128,64,0);
        let mixed=host.new_list().expect("mixed copy list");
        if i==0 {
            legacy.refresh(&mixed,other as u64,N as u64);
        }else{
            // Exercise the actual exact CPU-copy notification. A whole-buffer
            // refresh can expand a four-byte store to a page-sized raw run.
            crate::shadow::send_copied(other+at,len);
        }
        mixed.mark_semantic_use();
        mixed.keep(&bound.buffer);mixed.keep(&back);
        mixed.keep(&legacy.buffer);mixed.keep(&legacy_back);
        unsafe{
            mixed.list.CopyBufferRegion(&back,0,&bound.buffer,0,N as u64);
            mixed.list.CopyBufferRegion(&legacy_back,0,&legacy.buffer,0,N as u64);
        }
        let scatter_before=super::send::DR15_SCATTER_DISPATCHES.load(std::sync::atomic::Ordering::Relaxed);
        mixed.close();host.execute(&[&mixed]);
        assert_eq!(super::send::DR15_SCATTER_DISPATCHES.load(std::sync::atomic::Ordering::Relaxed)-scatter_before,
            u64::from(i==1),"the exact four-byte update must dispatch scatter on DIRECT");
        assert_eq!(super::DR15_MIXED_COPY_BATCHES.swap(0,std::sync::atomic::Ordering::Relaxed),
            u64::from(i==0),"raw-only batching must not admit scatter");
        unsafe{
            for (resource,bytes) in [(&back,expected.as_slice()),(&legacy_back,legacy_bytes.as_slice())]{
                let mut data=std::ptr::null_mut();
                resource.Map(0,None,Some(&mut data)).unwrap();
                assert!(!data.is_null());
                assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),N),bytes);
                resource.Unmap(0,None);
            }
        }
    }
    println!("DR15_MIXED_COPY_BATCH_EXACT raw=1 scatter_fallback=1 bytes=16384");
    // Independent check must find the late write; it may never repair it.
    assert!(!events::check_graphics(span));
    assert!(!events::graphics_current(&replica.proof));
    assert!(!events::replica_clean_cut(&replica.proof));
    println!("DR15_CLEAN_CUT_EXACT drained=1 in_progress_rejected=1 pending_rejected=1 historical_rejected=1 poisoned_rejected=1");
    println!("DR15_GRAPHICS_REPLICA_WARP_EXACT bytes={N} gpu_owned=1024 clean_uploads=0");
}


// Same allocation, independent concurrent writes followed by overlapping
// ordered writes, then an actual remap while a writer's generation is open.
// Exact GPU readback before invalidation; no unsafe concurrent writes to the
// same bytes (the title must establish a statement boundary for those).
#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore="explicit WARP adapter; separate process"]
fn dr15_same_resource_concurrent_remap_warp_exact(){
    use super::*;
    use crate::semantic_observer as events;
    use windows_sys::Win32::System::Memory::*;
    use std::sync::Barrier;
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let host=super::host().expect("WARP");
    const PAGE:usize=4096;
    const N:usize=4*PAGE;
    let base=unsafe{VirtualAlloc(std::ptr::null(),N,MEM_RESERVE|MEM_COMMIT,PAGE_READWRITE)} as usize;
    assert_ne!(base,0);
    unsafe{std::ptr::write_bytes(base as *mut u8,0x31,N);}
    events::hooked();events::graphics_hooked();
    events::reserved(base,N,0,0x27,0);events::graphics_cards_own(&[]);
    let replica=unsafe{admit(Span::new(base,N).unwrap(),host.uav_buffer(N as u64).unwrap(),false,false)}.unwrap();
    let back=host.read_back_buffer(N as u64).unwrap();
    let list=host.new_list().unwrap();
    // Four exact adjacent announcements share one source arena. A gap
    // remains untouched even when title memory has already changed there.
    replica.shadow.refresh(&list,base as u64,N as u64);
    list.keep(&back);
    unsafe{list.list.CopyBufferRegion(&back,0,&replica.shadow.buffer,0,N as u64);}
    list.close();host.execute(&[&list]);list.reset();
    let _=crate::shadow::card_stats();
    for i in 0..4usize{
        unsafe{std::ptr::write_bytes((base+i*64) as *mut u8,0x70+i as u8,64);}
        events::graphics_written(base+i*64,64,0);
    }
    unsafe{std::ptr::write_bytes((base+256) as *mut u8,0xee,64);}
    unsafe{std::ptr::write_bytes((base+320) as *mut u8,0x99,64);}
    events::graphics_written(base+320,64,0);
    replica.shadow.refresh(&list,base as u64,N as u64);
    list.keep(&back);
    unsafe{list.list.CopyBufferRegion(&back,0,&replica.shadow.buffer,0,N as u64);}
    list.close();host.execute(&[&list]);
    assert_eq!(crate::shadow::card_stats()[..2],[320,2],"five events must become two exact native commands");
    unsafe{
        let mut p=std::ptr::null_mut();back.Map(0,None,Some(&mut p)).unwrap();
        let bytes=std::slice::from_raw_parts(p.cast::<u8>(),N);
        for i in 0..4usize{assert!(bytes[i*64..(i+1)*64].iter().all(|&x|x==0x70+i as u8));}
        assert!(bytes[256..320].iter().all(|&x|x==0x31));
        assert!(bytes[320..384].iter().all(|&x|x==0x99));
        assert!(bytes[384..].iter().all(|&x|x==0x31));
        back.Unmap(0,None);
    }
    list.reset();
    println!("DR18_EXACT_COALESCE events=5 copies=2 bytes=320 gap=64");
    for frame in 0..32u8{
        let gate=Barrier::new(2);
        let a=frame.wrapping_add(0x40);let b=frame.wrapping_add(0x80);
        std::thread::scope(|scope|{
            let gate=&gate;
            scope.spawn(move||{
                unsafe{std::ptr::write_bytes(base as *mut u8,a,2*PAGE);}
                events::graphics_written(base,2*PAGE,0);
                gate.wait();
                // This overlaps both earlier statements, but happens after
                // the other thread's earlier statement has completed.
                unsafe{std::ptr::write_bytes((base+PAGE) as *mut u8,0xa5,2*PAGE);}
                events::graphics_written(base+PAGE,2*PAGE,5);
                gate.wait();
            });
            unsafe{std::ptr::write_bytes((base+2*PAGE) as *mut u8,b,2*PAGE);}
            events::graphics_written(base+2*PAGE,2*PAGE,0);
            gate.wait();gate.wait();
        });
        replica.shadow.refresh(&list,base as u64,N as u64);
        list.keep(&back);
        unsafe{list.list.CopyBufferRegion(&back,0,&replica.shadow.buffer,0,N as u64);}
        list.close();host.execute(&[&list]);
        unsafe{
            let mut p=std::ptr::null_mut();back.Map(0,None,Some(&mut p)).unwrap();
            let bytes=std::slice::from_raw_parts(p.cast::<u8>(),N);
            assert!(bytes[..PAGE].iter().all(|&x|x==a));
            assert!(bytes[PAGE..3*PAGE].iter().all(|&x|x==0xa5));
            assert!(bytes[3*PAGE..].iter().all(|&x|x==b));
            back.Unmap(0,None);
        }
        list.reset();
    }
    // Remapping a page of the very same admitted resource revokes the
    // proof before decommit. A future consumer must not reuse that proof.
    std::thread::scope(|scope|{
        scope.spawn(move||{
            let _changing=crate::watch::title_memory_remapping();
            crate::watch::title_memory_unmapping(base+PAGE,PAGE);
            assert!(!events::graphics_current(&replica.proof));
            unsafe{
                assert_ne!(VirtualFree((base+PAGE) as *mut _,PAGE,MEM_DECOMMIT),0);
                assert_eq!(VirtualAlloc((base+PAGE) as *const _,PAGE,MEM_COMMIT,PAGE_READWRITE) as usize,base+PAGE);
            }
            crate::watch::title_memory_remapped(base+PAGE,PAGE);
        });
    });
    assert!(!events::graphics_current(&replica.proof));
    assert!(events::take_graphics(&replica.proof).is_err());
    println!("DR15_SAME_RESOURCE_REMAP_EXACT frames=32 bytes={N}");
}

#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore="explicit WARP adapter; separate process"]
fn dr18_unlocked_capture_warp_exact(){
    use super::*;
    use crate::semantic_observer as events;
    use crate::semantic_heap::{Boundary,UNLOCKED_WAIT_STARTED};
    use std::sync::{Barrier,mpsc};
    use std::sync::atomic::Ordering;
    use std::time::{Duration,Instant};
    use windows_sys::Win32::System::Memory::*;
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    const PAGE:usize=64<<10;
    const N:usize=4*PAGE;
    let host=super::host().expect("WARP");
    let base=unsafe{VirtualAlloc(std::ptr::null(),N,MEM_RESERVE|MEM_COMMIT,PAGE_READWRITE)} as usize;
    assert_ne!(base,0);
    unsafe{std::ptr::write_bytes(base as *mut u8,0x31,N);}
    events::hooked();events::graphics_hooked();
    events::reserved(base,N,0,0x27,0);events::graphics_cards_own(&[]);
    let replica=unsafe{admit(Span::new(base,N).unwrap(),host.uav_buffer(N as u64).unwrap(),false,false)}.unwrap();

    let read=|boundary:Boundary,list:&super::HostList,back:&ID3D12Resource|{
        replica.shadow.refresh(list,base as u64,N as u64);
        list.keep(back);
        unsafe{list.list.CopyBufferRegion(back,0,&replica.shadow.buffer,0,N as u64);}
        list.close();
        events::with_submission_boundary(boundary,||host.execute(&[list]));
        let mut p=std::ptr::null_mut();
        let data=unsafe{
            back.Map(0,None,Some(&mut p)).unwrap();
            assert!(!p.is_null());
            let data=std::slice::from_raw_parts(p.cast::<u8>(),N).to_vec();
            back.Unmap(0,None);data
        };
        list.reset();data
    };
    let list=host.new_list().unwrap();
    let back=host.read_back_buffer(N as u64).unwrap();
    assert!(read(events::submission_boundary(),&list,&back).iter().all(|&b|b==0x31));
    unsafe{std::ptr::write_bytes(base as *mut u8,0x71,PAGE);}
    let first=events::test_reserve_graphics(base,PAGE).expect("first unlocked reservation");
    let cut=events::submission_boundary();
    unsafe{std::ptr::write_bytes((base+2*PAGE) as *mut u8,0x93,PAGE);}
    let later=events::test_reserve_graphics(base+2*PAGE,PAGE).expect("disjoint reservation");
    let before=UNLOCKED_WAIT_STARTED.load(Ordering::Acquire);
    let early=std::thread::scope(|s|{
        let (done_tx,done_rx)=mpsc::channel();
        let read=&read;
        let worker=s.spawn(move||{
            let list=host.new_list().unwrap();
            let back=host.read_back_buffer(N as u64).unwrap();
            let bytes=read(cut,&list,&back);
            let _=done_tx.send(());
            bytes
        });
        let until=Instant::now()+Duration::from_secs(10);
        while UNLOCKED_WAIT_STARTED.load(Ordering::Acquire)==before && Instant::now()<until{
            std::thread::yield_now();
        }
        let waited=UNLOCKED_WAIT_STARTED.load(Ordering::Acquire)>before;
        let first_ok=first.finish();
        // An older boundary must not wait for an unfinished later event.
        let early_done=done_rx.recv_timeout(Duration::from_secs(10)).is_ok();
        let later_ok=later.finish();
        let bytes=worker.join().unwrap();
        assert!(waited && first_ok && early_done && later_ok);
        bytes
    });
    assert!(early[..PAGE].iter().all(|&b|b==0x71));
    assert!(early[PAGE..].iter().all(|&b|b==0x31));
    let bytes=read(events::submission_boundary(),&list,&back);
    assert!(bytes[..PAGE].iter().all(|&b|b==0x71));
    assert!(bytes[PAGE..2*PAGE].iter().all(|&b|b==0x31));
    assert!(bytes[2*PAGE..3*PAGE].iter().all(|&b|b==0x93));
    assert!(bytes[3*PAGE..].iter().all(|&b|b==0x31));

    // Same replica, real event capture and complete consumer. Four
    // persistent producers per block write disjoint exact 64 KiB spans.
    const FRAMES:usize=12;
    for (block,unlocked) in [false,true,true,false,true,false,false,true].into_iter().enumerate(){
        let start=Barrier::new(5);let end=Barrier::new(5);
        let mut announce=0u128;let mut wall=0u128;
        let mut exact=true;
        std::thread::scope(|s|{
            for thread in 0..4usize{
                let start=&start;let end=&end;
                s.spawn(move||{
                    for frame in 0..FRAMES{
                        start.wait();
                        let value=(block*FRAMES+frame+thread+1) as u8;
                        let at=base+thread*PAGE;
                        unsafe{std::ptr::write_bytes(at as *mut u8,value,PAGE);}
                        if unlocked{events::graphics_written(at,PAGE,0);}
                        else{events::test_graphics_written_serial(at,PAGE);}
                        end.wait();
                    }
                });
            }
            for frame in 0..FRAMES{
                let began=Instant::now();
                start.wait();end.wait();
                announce+=began.elapsed().as_nanos();
                let bytes=read(events::submission_boundary(),&list,&back);
                wall+=began.elapsed().as_nanos();
                for thread in 0..4usize{
                    let value=(block*FRAMES+frame+thread+1) as u8;
                    exact &= bytes[thread*PAGE..(thread+1)*PAGE].iter().all(|&b|b==value);
                }
            }
        });
        assert!(exact,"four-producer readback mismatch");
        println!("DR18_UNLOCKED_AB mode={} block={block} frames={FRAMES} announce_ns={announce} wall_ns={wall}",
            if unlocked{"unlocked"}else{"locked"});
    }
    let abandoned=events::test_reserve_graphics(base,PAGE).expect("abandon negative control");
    drop(abandoned);
    assert!(events::take_graphics(&replica.proof).is_err());
    assert!(!events::graphics_current(&replica.proof));
    println!("DR18_UNLOCKED_CAPTURE_EXACT frames=96 bytes={N} producers=4");
}

// larp-amd #248: actual callback, native uploads and every byte read back.
#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore="explicit WARP adapter; separate dedup modes"]
fn dr15_heap_dedup_warp_exact(){
    use super::*;
    use crate::semantic_observer as events;
    use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
    const CHUNK:usize=4<<20;
    const N:usize=3*CHUNK;
    let enabled=std::env::var("VICTORY_HEAP_DEDUP").as_deref()==Ok("1");
    // Match XMemVirtualAlloc's actual private write-watched reservation
    // in an additional arm. The original untracked fixture is unchanged.
    let watched=std::env::var("DR15_WATCHED_HEAP").as_deref()==Ok("1");
    let profile=std::env::var("DR15_DEDUP_PROFILE").as_deref()==Ok("1");
    events::dedup_profile::ON.store(profile,std::sync::atomic::Ordering::Relaxed);
    let report_profile=|scenario:&str|{
        let (ns,count)=events::dedup_profile::take();
        if profile{
            println!("DR15_DEDUP_PROFILE enabled={} scenario={scenario} ticket_ns={} capture_ns={} publish_ns={} legacy_reserve_ns={} legacy_copy_ns={} tickets={} captures={} publications={} legacy_reserves={} legacy_copies={}",
                u8::from(enabled),ns[0],ns[1],ns[2],ns[3],ns[4],count[0],count[1],count[2],count[3],count[4]);
        }
    };
    let host=super::host().expect("WARP device");
    const MEM_WRITE_WATCH:u32=0x20_0000;
    let flags=MEM_COMMIT|MEM_RESERVE|if watched{MEM_WRITE_WATCH}else{0};
    let base=unsafe{VirtualAlloc(std::ptr::null(),N,flags,PAGE_READWRITE)} as usize;
    assert_ne!(base,0);
    let mut expected=vec![0x31u8;N];
    unsafe{std::ptr::copy_nonoverlapping(expected.as_ptr(),base as *mut u8,N);}
    events::hooked();events::graphics_hooked();
    events::reserved(base,N,0,0x27,0);events::graphics_cards_own(&[]);
    let card=host.uav_buffer(N as u64).unwrap();
    let replica=unsafe{admit(Span::new(base,N).unwrap(),card,false,false)}.unwrap();
    let back=host.read_back_buffer(N as u64).unwrap();
    let list=host.new_list().unwrap();
    let consume=|expected:&[u8]|{
        list.mark_semantic_use();
        list.keep(&replica.shadow.buffer);list.keep(&back);
        unsafe{list.list.CopyBufferRegion(&back,0,&replica.shadow.buffer,0,N as u64);}
        list.close();host.execute(&[&list]);
        let upload=crate::shadow::card_stats()[0];
        unsafe{
            let mut data=std::ptr::null_mut();
            back.Map(0,None,Some(&mut data)).unwrap();
            assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),N),expected);
            back.Unmap(0,None);
        }
        list.reset();upload
    };
    assert_eq!(consume(&expected),N as u64);
    for chunk in 0..3{events::graphics_written(base+chunk*CHUNK,CHUNK,0);}
    assert_eq!(consume(&expected),N as u64);
    crate::safecopy::FUSED_EVENT_BYTES.store(0,std::sync::atomic::Ordering::Relaxed);
    let asks_before=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed);
    let _=events::dedup_profile::take();
    let mut announce=0u128;let mut wall=0u128;let mut uploaded=0u64;
    for frame in 0..16usize{
        let start=std::time::Instant::now();
        for chunk in 0..3{
            let at=chunk*CHUNK+frame*4096+128;
            if frame%4!=0{
                expected[at]=frame as u8;
                unsafe{(base as *mut u8).add(at).write(frame as u8);}
            }
            events::graphics_written(base+chunk*CHUNK,CHUNK,0);
        }
        announce+=start.elapsed().as_nanos();
        let bytes=consume(&expected);
        wall+=start.elapsed().as_nanos();
        assert_eq!(bytes,if enabled{if frame%4==0{0}else{3*4096}}else{N as u64});
        uploaded+=bytes;
    }
    report_profile("sparse");
    let fused=crate::safecopy::FUSED_EVENT_BYTES.swap(0,std::sync::atomic::Ordering::Relaxed);
    if watched{
        let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed)-asks_before;
        if enabled{
            assert!(std::is_x86_feature_detected!("avx2"));
            assert_eq!(asks,48,"actual write-watched WARP callback activation");
            assert_eq!(fused,12*3*4096,"only the actual dirty pages are compared");
        }else{assert_eq!(asks,0);assert_eq!(fused,0);}
        println!("DR15_WATCHED_HEAP_ACTIVATION enabled={} asks={asks} compared={fused} exact=1",u8::from(enabled));
    }else{
        assert_eq!(fused,if enabled && std::is_x86_feature_detected!("avx2"){(16*N) as u64}else{0},
            "the recurring announcement fixture must exercise the actual fused native path when available");
    }
    expected[32]=0x9a;unsafe{(base as *mut u8).add(32).write(0x9a);}
    events::graphics_written(base+32,1,0);
    assert_eq!(consume(&expected),1);
    events::graphics_written(base,CHUNK,0);
    assert_eq!(consume(&expected),CHUNK as u64);
    println!("DR15_HEAP_DEDUP_EXACT enabled={} frames=16 announced={} uploaded={uploaded} announce_ns={announce} wall_ns={wall} fused_bytes={fused}",
        u8::from(enabled),16*N);
    // Keep the measured recurring workload unchanged. Independently
    // qualify actual native dense-to-sparse transitions, a coalesced gap,
    // and a repeated event after the new cache was published.
    expected[..CHUNK/2].fill(0x55);
    unsafe{(base as *mut u8).write_bytes(0x55,CHUNK/2);}
    events::graphics_written(base,CHUNK,0);
    assert_eq!(consume(&expected),if enabled{(CHUNK/2) as u64}else{CHUNK as u64});
    for at in [17usize,16*4096+17]{
        expected[at]=0x96;
        unsafe{(base as *mut u8).add(at).write(0x96);}
    }
    events::graphics_written(base,CHUNK,0);
    assert_eq!(consume(&expected),if enabled{17*4096}else{CHUNK as u64});
    events::graphics_written(base,CHUNK,0);
    assert_eq!(consume(&expected),if enabled{0}else{CHUNK as u64});
    println!("DR15_HEAP_DEDUP_DENSITY_EXACT enabled={} bytes={CHUNK}",u8::from(enabled));

    // Measure both high-density and changing-density announcements through
    // the real callback. Keep the original sparse benchmark above intact.
    let _=events::dedup_profile::take();
    let staged_before=send::STAGED_BYTES.load(std::sync::atomic::Ordering::Relaxed);
    let inplace_before=crate::safecopy::INPLACE_EVENT_BYTES.load(std::sync::atomic::Ordering::Relaxed);
    let dense_asks_before=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed);
    let parallel_before=send::PARALLEL_SNAPSHOT_BYTES.load(std::sync::atomic::Ordering::Relaxed);
    let serial_before=send::SERIAL_SNAPSHOT_BYTES.load(std::sync::atomic::Ordering::Relaxed);
    let cached_before=send::CACHED_SNAPSHOT_BYTES.load(std::sync::atomic::Ordering::Relaxed);
    let mut mapped_dense=0;
    let mut announce=0u128;
    let mut wall=0u128;
    let mut uploaded=0u64;
    for frame in 0..16usize{
        let value=0x60+frame as u8;
        let len=if frame%2==0{CHUNK}else{CHUNK/2};
        for chunk in 0..3{
            let at=chunk*CHUNK;
            expected[at..at+len].fill(value);
            unsafe{(base as *mut u8).add(at).write_bytes(value,len);}
        }
        let start=std::time::Instant::now();
        for chunk in 0..3{events::graphics_written(base+chunk*CHUNK,CHUNK,0);}
        announce+=start.elapsed().as_nanos();
        let bytes=consume(&expected);
        wall+=start.elapsed().as_nanos();
        assert_eq!(bytes,if enabled{(3*len) as u64}else{N as u64});
        uploaded+=bytes;
    }
    report_profile("dense");
    if enabled{
        // Ordered dense updates must use the existing reserved staging
        // arena, rather than silently exercise only the CPU fallback.
        let staged=send::STAGED_BYTES.load(std::sync::atomic::Ordering::Relaxed)-staged_before;
        assert_eq!(staged,uploaded,"dense snapshot arena activation");
        let inplace=crate::safecopy::INPLACE_EVENT_BYTES.load(std::sync::atomic::Ordering::Relaxed)-inplace_before;
        if std::is_x86_feature_detected!("avx2"){
            // Two warm high-density queries per chunk, then exact full
            // compare for the alternating 100%/50% producer. Only the
            // second warm update can omit half of each chunk.
            let compared=if watched{(16*N-N/2) as u64}else{(16*N) as u64};
            assert_eq!(inplace,compared,"recurring dense events must compare exactly the selected exclusive pages");
            if watched{
                let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed)-dense_asks_before;
                assert_eq!(asks,6,"sustained 50%-100% updates must stop repeated kernel queries");
            }
        }
        let parallel=send::PARALLEL_SNAPSHOT_BYTES.load(std::sync::atomic::Ordering::Relaxed)-parallel_before;
        let serial=send::SERIAL_SNAPSHOT_BYTES.load(std::sync::atomic::Ordering::Relaxed)-serial_before;
        mapped_dense=send::CACHED_SNAPSHOT_BYTES.load(std::sync::atomic::Ordering::Relaxed)-cached_before;
        if mapped_dense==0{
            assert_eq!(parallel,uploaded,"all fallback dense reservations exceed the bounded parallel staging threshold");
            assert_eq!(serial,0);
        }else{
            // A directly consumed mapped source replaces, rather than
            // merely skips counting, the original second staging copy.
            assert_eq!(mapped_dense+parallel+serial,uploaded,"every dense byte has an actual native source");
        }
        println!("DR15_DEDUP_INPLACE_EXACT bytes={inplace} parallel_snapshot_bytes={parallel} cached_snapshot_bytes={mapped_dense} serial_snapshot_bytes={serial}");
    }
    println!("DR15_HEAP_DEDUP_WORKLOAD_EXACT scenario=dense enabled={} frames=16 announced={} uploaded={uploaded} announce_ns={announce} wall_ns={wall}",
        u8::from(enabled),16*N);

    // Independent producer threads own disjoint source ranges. A historical
    // revision conflict may conservatively upload a full chunk, but cannot
    // change the bytes consumed after all three announcements have returned.
    let mut announce=0u128;
    let mut wall=0u128;
    let mut uploaded=0u64;
    let barrier=std::sync::Barrier::new(4);
    std::thread::scope(|scope|{
        for chunk in 0..3{
            let barrier=&barrier;
            scope.spawn(move||{
                for frame in 0..16usize{
                    barrier.wait();
                    let at=chunk*CHUNK+frame*4096+128;
                    unsafe{(base as *mut u8).add(at).write(0xB0+frame as u8);}
                    events::graphics_written(base+chunk*CHUNK,CHUNK,0);
                    barrier.wait();
                }
            });
        }
        for frame in 0..16usize{
            for chunk in 0..3{
                expected[chunk*CHUNK+frame*4096+128]=0xB0+frame as u8;
            }
            let start=std::time::Instant::now();
            barrier.wait();
            barrier.wait();
            announce+=start.elapsed().as_nanos();
            let bytes=consume(&expected);
            wall+=start.elapsed().as_nanos();
            if enabled{assert!((3*4096..=N as u64).contains(&bytes));}
            else{assert_eq!(bytes,N as u64);}
            uploaded+=bytes;
        }
    });
    report_profile("concurrent");
    println!("DR15_HEAP_DEDUP_WORKLOAD_EXACT scenario=concurrent enabled={} frames=16 announced={} uploaded={uploaded} announce_ns={announce} wall_ns={wall}",
        u8::from(enabled),16*N);
    if enabled{
        // Check the actual host's WRITE_BACK support and GPU lease
        // after all measured intervals, not a synthetic capability flag.
        let supported=crate::semantic_heap::cached_snapshot_lease_warp_exact();
        if supported{assert!(mapped_dense>0,"supported cached backing must activate in the measured dense callback");}
        else{assert_eq!(mapped_dense,0);}
        println!("DR15_CACHED_SNAPSHOT_ACTIVATION supported={} bytes={mapped_dense}",u8::from(supported));
    }
}

// Conservative dirty-page capture versus ordinary immutable upload.
// This is a separate candidate, not a replacement for forced exact-dedup
// assertions. All bytes are checked at every actual GPU consumer.
#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore="explicit isolated journal mode, native D3D12 consumer"]
fn dr15_heap_journal_warp_exact(){
    use super::*;
    use crate::semantic_observer as events;
    use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
    const CHUNK:usize=4<<20;
    const N:usize=3*CHUNK;
    let enabled=std::env::var("VICTORY_HEAP_JOURNAL").as_deref()==Ok("1");
    let watched=std::env::var("DR15_WATCHED_HEAP").as_deref()==Ok("1");
    assert_ne!(std::env::var("VICTORY_HEAP_DEDUP").as_deref(),Ok("1"));
    let host=super::host().expect("native D3D12 device");
    let flags=MEM_COMMIT|MEM_RESERVE|if watched{0x20_0000}else{0};
    let base=unsafe{VirtualAlloc(std::ptr::null(),N,flags,PAGE_READWRITE)} as usize;
    assert_ne!(base,0);
    let mut expected=vec![0x31u8;N];
    unsafe{std::ptr::copy_nonoverlapping(expected.as_ptr(),base as *mut u8,N);}
    events::hooked();events::graphics_hooked();
    events::reserved(base,N,0,0x27,0);events::graphics_cards_own(&[]);
    let replica=unsafe{admit(Span::new(base,N).unwrap(),host.uav_buffer(N as u64).unwrap(),false,false)}.unwrap();
    let effective=events::test_heap_mode();
    assert_eq!(effective,if enabled&&watched{2}else{0});
    println!("DR15_JOURNAL_ADMISSION_EXACT effective={effective}");
    let back=host.read_back_buffer(N as u64).unwrap();
    let list=host.new_list().unwrap();
    let consume=|expected:&[u8]|{
        list.mark_semantic_use();
        list.keep(&replica.shadow.buffer);list.keep(&back);
        unsafe{list.list.CopyBufferRegion(&back,0,&replica.shadow.buffer,0,N as u64);}
        list.close();host.execute(&[&list]);
        let upload=crate::shadow::card_stats()[0];
        unsafe{
            let mut data=std::ptr::null_mut();
            back.Map(0,None,Some(&mut data)).unwrap();
            assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),N),expected);
            back.Unmap(0,None);
        }
        list.reset();upload
    };
    assert_eq!(consume(&expected),N as u64);
    for chunk in 0..3{events::graphics_written(base+chunk*CHUNK,CHUNK,0);}
    assert_eq!(consume(&expected),N as u64);
    let sparse_before=crate::semantic_heap::JOURNAL_CAPTURED_BYTES.load(std::sync::atomic::Ordering::Relaxed);
    let fallback_before=events::JOURNAL_FAST_FALLBACKS.load(std::sync::atomic::Ordering::Relaxed);
    let mut announce=0u128;let mut wall=0u128;let mut uploaded=0u64;
    for frame in 0..16usize{
        let start=std::time::Instant::now();
        for chunk in 0..3{
            let at=chunk*CHUNK+frame*4096+128;
            if frame%4!=0{
                // Include same-value dirty stores; a journal is not a
                // byte-difference proof, so these still upload one page.
                let value=if frame%4==1{expected[at]}else{frame as u8};
                expected[at]=value;
                unsafe{((base+at) as *mut u8).write_volatile(value);}
            }
            events::graphics_written(base+chunk*CHUNK,CHUNK,0);
        }
        announce+=start.elapsed().as_nanos();
        let bytes=consume(&expected);wall+=start.elapsed().as_nanos();
        assert_eq!(bytes,if enabled&&watched{if frame%4==0{0}else{3*4096}}else{N as u64});
        uploaded+=bytes;
    }
    let sparse=crate::semantic_heap::JOURNAL_CAPTURED_BYTES.load(std::sync::atomic::Ordering::Relaxed)-sparse_before;
    assert_eq!(sparse,if enabled&&watched{147456}else{0});
    println!("DR15_JOURNAL_WORKLOAD_EXACT scenario=sparse enabled={} frames=16 announced={} uploaded={uploaded} announce_ns={announce} wall_ns={wall} producer_wall_ns={wall}",
        u8::from(enabled),16*N);
    let asks_before=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed);
    let declines_before=crate::watch::SEMANTIC_EVENT_DENSE_DECLINES.load(std::sync::atomic::Ordering::Relaxed);
    let probes_before=crate::watch::SEMANTIC_EVENT_PROBE_ASKS.load(std::sync::atomic::Ordering::Relaxed);
    let mut announce=0u128;let mut wall=0u128;let mut uploaded=0u64;let mut producer=0u128;
    for frame in 0..16usize{
        let value=0x60+frame as u8;let len=if frame%2==0{CHUNK}else{CHUNK/2};
        for chunk in 0..3{
            let at=chunk*CHUNK;expected[at..at+len].fill(value);
            let write_start=std::time::Instant::now();
            unsafe{((base+at) as *mut u8).write_bytes(value,len);}
            producer+=write_start.elapsed().as_nanos();
        }
        let start=std::time::Instant::now();
        for chunk in 0..3{events::graphics_written(base+chunk*CHUNK,CHUNK,0);}
        announce+=start.elapsed().as_nanos();
        let bytes=consume(&expected);wall+=start.elapsed().as_nanos();
        assert_eq!(bytes,N as u64);uploaded+=bytes;
    }
    let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed)-asks_before;
    let declines=crate::watch::SEMANTIC_EVENT_DENSE_DECLINES.load(std::sync::atomic::Ordering::Relaxed)-declines_before;
    let probes=crate::watch::SEMANTIC_EVENT_PROBE_ASKS.load(std::sync::atomic::Ordering::Relaxed)-probes_before;
    assert_eq!(asks,0,"no full reset during established dense mode");
    assert_eq!(declines,if enabled&&watched{3}else{0});
    assert_eq!(probes,if enabled&&watched{18}else{0});
    println!("DR15_JOURNAL_WORKLOAD_EXACT scenario=dense enabled={} frames=16 announced={} uploaded={uploaded} announce_ns={announce} wall_ns={wall} producer_wall_ns={}",
        u8::from(enabled),16*N,wall+producer);
    // Transition to sparse again; full fallback may persist during the
    // finite cooldown, but at least one later cut must be sparse.
    let mut announce=0u128;let mut wall=0u128;let mut uploaded=0u64;
    let mut recovered=0usize;let mut producer=0u128;
    for frame in 0..16usize{
        for chunk in 0..3{
            let at=chunk*CHUNK+frame*4096+128;
            expected[at]=0xa0+frame as u8;
            let write_start=std::time::Instant::now();
            unsafe{((base+at) as *mut u8).write_volatile(expected[at]);}
            producer+=write_start.elapsed().as_nanos();
        }
        let start=std::time::Instant::now();
        for chunk in 0..3{events::graphics_written(base+chunk*CHUNK,CHUNK,0);}
        announce+=start.elapsed().as_nanos();
        let bytes=consume(&expected);wall+=start.elapsed().as_nanos();
        assert!((3*4096..=N as u64).contains(&bytes));
        if bytes==3*4096{recovered+=1;}
        if !enabled||!watched{assert_eq!(bytes,N as u64);}
        uploaded+=bytes;
    }
    assert_eq!(recovered,if enabled&&watched{15}else{0});
    let fast_fallbacks=events::JOURNAL_FAST_FALLBACKS.load(std::sync::atomic::Ordering::Relaxed)-fallback_before;
    assert_eq!(fast_fallbacks,if enabled&&watched{45}else{0});
    println!("DR15_JOURNAL_FAST_FALLBACK_EXACT count={fast_fallbacks}");
    println!("DR15_JOURNAL_WORKLOAD_EXACT scenario=recovery enabled={} frames=16 announced={} uploaded={uploaded} announce_ns={announce} wall_ns={wall} producer_wall_ns={}",
        u8::from(enabled),16*N,wall+producer);
    println!("DR15_JOURNAL_GPU_EXACT enabled={} watched={} dense_asks={asks} dense_declines={declines} dense_probes={probes} recovered={recovered} sparse_bytes={sparse}",
        u8::from(enabled),u8::from(watched));
    // Sustained dense fallback remains mandatory, with exact full
    // consumer bytes. Run outside the original measured workloads.
    let before=events::JOURNAL_FAST_FALLBACKS.load(std::sync::atomic::Ordering::Relaxed);
    for frame in 0..11usize{
        let value=0xc0+frame as u8;
        expected.fill(value);
        unsafe{(base as *mut u8).write_bytes(value,N);}
        for chunk in 0..3{events::graphics_written(base+chunk*CHUNK,CHUNK,0);}
        assert_eq!(consume(&expected),N as u64);
    }
    let fallbacks=events::JOURNAL_FAST_FALLBACKS.load(std::sync::atomic::Ordering::Relaxed)-before;
    assert_eq!(fallbacks,if enabled&&watched{30}else{0});
    // Four ordinary fallbacks, arm and check the bounded sentinel,
    // then a full rearm and exact sparse captures. Never omit on a probe.
    for frame in 0..10usize{
        expected[17]=0x90+frame as u8;
        unsafe{((base+17) as *mut u8).write_volatile(expected[17]);}
        for chunk in 0..3{events::graphics_written(base+chunk*CHUNK,CHUNK,0);}
        assert_eq!(consume(&expected),if enabled&&watched&&frame>=6{4096}else{N as u64});
    }
    println!("DR15_JOURNAL_SUSTAINED_EXACT fallbacks={fallbacks} rearmed=1");
    // Disjoint dense pages deliberately miss both sentinels. An incorrect
    // clean prediction may rearm, but must never omit the real bytes.
    for frame in 0..20usize{
        for chunk in 0..3{
            let at=chunk*CHUNK;let len=CHUNK/4;
            expected[at..at+len].fill(0x20+frame as u8);
            expected[at+2*len..at+3*len].fill(0x40+frame as u8);
            unsafe{
                ((base+at) as *mut u8).write_bytes(0x20+frame as u8,len);
                ((base+at+2*len) as *mut u8).write_bytes(0x40+frame as u8,len);
            }
            events::graphics_written(base+at,CHUNK,0);
        }
        consume(&expected);
    }
    println!("DR15_JOURNAL_PROBE_MISS_EXACT frames=20");
}

/// Paired native replay. Separate processes run the baseline and candidate
/// because the title's semantic admission is deliberately process-lifetime.
/// Both execute actual HostList::refresh/Host::execute/CardPlan and a GPU
/// copy consumer, with independent exact readback on every frame.
#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore="explicit WARP adapter; separate baseline/semantic process"]
fn dr15_submission_replay_exact() {
    use super::*;
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
    use crate::semantic_observer as events;
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let mode=std::env::var("DR15_REPLAY_MODE").expect("baseline or semantic");
    assert!(mode=="baseline" || mode=="semantic");
    let semantic=mode=="semantic";
    let blocking=match std::env::var("DR15_REPLAY_BLOCKING").as_deref(){
        Ok("0")|Err(_)=>false,
        Ok("1")=>true,
        _=>panic!("invalid native fence control"),
    };
    super::DR15_BLOCKING_FENCE.set(blocking);
    let idle_proof=match std::env::var("DR15_REPLAY_IDLE_PROOF").as_deref(){
        Ok("0")=>false,
        Ok("1")|Err(_)=>true,
        _=>panic!("invalid idle proof control"),
    };
    super::DR15_REUSE_IDLE_PROOF.set(idle_proof);
    let forced_separate=std::env::var("DR15_REPLAY_SEPARATE").ok().map(|value|{
        assert!(value=="0" || value=="1");
        value=="1"
    });
    let separate=forced_separate.unwrap_or(false);
    // Timestamp controls must retain their original queue policy so
    // existing phase reports remain comparable. Strict replay is native.
    let timing_control=std::env::var("DR15_REPLAY_TIMESTAMPS").as_deref()==Ok("1");
    super::DR15_SEPARATE_UPLOAD.set(forced_separate.or(timing_control.then_some(false)));
    // Historical timestamp pairs use the direct queue clock. The strict
    // uninstrumented replay qualifies the actual copy-lane default.
    let copy_queue=std::env::var_os("DR15_REPLAY_SEPARATE").is_none()
        && std::env::var("DR15_REPLAY_TIMESTAMPS").as_deref()!=Ok("1");
    super::DR15_COPY_QUEUE.set(copy_queue);
    let host=super::host().expect("WARP device");
    let mib=std::env::var("DR15_REPLAY_MIB").ok().map(|s|s.parse::<usize>().unwrap()).unwrap_or(1);
    assert!([1,64,256].contains(&mib));
    let n=mib<<20;
    let stride=n/16;
    let dense=(2*stride).min(1<<20);
    const WARM:usize=16;
    let frames=if let Some(value)=std::env::var_os("DR15_REPLAY_FRAMES") {
        assert_eq!(mib,1);
        assert!(value=="1024");
        1024
    }else if mib==1 {256}else{32};
    const MEM_WRITE_WATCH:u32=0x20_0000;
    let base=unsafe {VirtualAlloc(std::ptr::null(),n,MEM_COMMIT|MEM_RESERVE|MEM_WRITE_WATCH,PAGE_READWRITE)} as usize;
    assert_ne!(base,0);
    // Title allocation is kept for the process, just as the refresh fixture.
    crate::watch::title_memory_allocated(base,n);
    let mut expected=vec![0x31u8;n];
    unsafe {std::ptr::copy_nonoverlapping(expected.as_ptr(),base as *mut u8,n);}
    let span=Span::new(base,n).unwrap();
    send::DIRECT_CAPTURE_BYTES.store(0,Ordering::Relaxed);
    let shadow=if semantic {
        events::hooked();events::graphics_hooked();
        events::reserved(base,n,0,0x27,0);
        events::graphics_cards_own(&[]);
        let card=host.uav_buffer(n as u64).expect("device-local candidate");
        unsafe {admit(span,card,false,false)}.expect("isolated admission").shadow.clone()
    }else{
        crate::shadow::by_address(base as u64,n as u64).expect("normal shadow")
    };
    assert!(shadow.device_local_copy(),"both paths require default-heap destinations");
    let back=host.read_back_buffer(n as u64).expect("readback");
    let list=host.new_list().expect("consumer list");
    let mut metrics=[[0u64;13];4];
    let mut samples:[Vec<u64>;4]=std::array::from_fn(|_|Vec::with_capacity(frames/4));
    // Keep runner stdout out of the replay loop; CI log backpressure can
    // perturb the following submission even outside its timed interval.
    let mut trace=Vec::with_capacity(frames);
    let timed=std::env::var("DR15_REPLAY_TIMESTAMPS").as_deref()==Ok("1");
    if timed {super::stamps::replay_enable();}
    let mut gpu_trace=Vec::with_capacity(frames);
    let mut policy_counts=[0u64;3];
    for frame in 0..WARM+frames {
        let kind=frame%4;
        let ranges:Vec<(usize,usize)>=match kind {
            0=>Vec::new(),
            1=>vec![((frame%16)*stride+128,64)],
            2=>vec![((frame%7)*stride,dense)],
            // Exercise a larger direct mapped batch in warm-up only.
            _ if frame==3=>(0..32).map(|i|(i*(stride/2)+256,64)).collect(),
            _=>(0..16).map(|i|(i*stride+256+(frame%8)*64,64)).collect(),
        };
        let _=crate::shadow::card_stats();
        for v in &send::STATS {v.store(0,Ordering::Relaxed);}
        send::STAGED_BYTES.store(0,Ordering::Relaxed);
        super::SUBMISSION_US[0].store(0,Ordering::Relaxed);
        super::SUBMISSION_US[1].store(0,Ordering::Relaxed);
        super::DR15_EMPTY_PREP_SKIPPED.store(0,Ordering::Relaxed);
        super::DR15_EMPTY_DEFERRED_SKIPPED.store(0,Ordering::Relaxed);
        let stamp_start=if timed {super::stamps::replay_begin()}else{0};
        let begin=std::time::Instant::now();
        let mut announce_calls=0u64;
        for (at,len) in ranges {
            announce_calls+=1;
            let value=(frame+64) as u8;
            expected[at..at+len].fill(value);
            unsafe {std::ptr::write_bytes((base+at) as *mut u8,value,len);}
            if semantic {events::graphics_written(base+at,len,0);}
        }
        let raw_announce_ns=begin.elapsed().as_nanos() as u64;
        assert_eq!(announce_calls,match kind {0=>0,1|2=>1,3 if frame==3=>32,_=>16});
        // Clean has no announcement or title write to time. Preserve
        // the measured empty interval separately; do not ascribe clock
        // resolution/scheduling jitter to a nonexistent production call.
        let announce_ns=if announce_calls==0{0}else{raw_announce_ns};
        if frame==0 {
            // Warm-up only: the aside-discovered view is the sole semantic
            // marker; do not mask it with keep() on the persistent resource.
            let view=shadow.clone();
            list.refreshes_coming(move || vec![(view,base as u64,(base+n) as u64)]);
        }else{
            shadow.refresh(&list,base as u64,n as u64);
            list.keep(&shadow.buffer);
        }
        list.keep(&back);
        unsafe {list.list.CopyBufferRegion(&back,0,&shadow.buffer,0,n as u64);}
        list.close();
        if semantic && frame==0 {
            assert!(list.deferred().semantic_uses);
        }
        // Full host submission path, including real legacy refresh planning,
        // CardPlan/event preparation, queue execution and consumer fence.
        let clock_watch_before=super::DR15_CLOCK_WATCH_STARTS.load(Ordering::Relaxed);
        super::DR15_IDLE_EFFECTS_SKIPPED.set(0);
        super::DR15_IDLE_BVH_SKIPPED.set(0);
        host.execute(&[&list]);
        let clock_watch_after=super::DR15_CLOCK_WATCH_STARTS.load(Ordering::Relaxed);
        if semantic {
            assert_eq!(clock_watch_after,clock_watch_before,
                "native synchronous submissions must not start a dedicated clock waiter");
        }else{
            assert_eq!(clock_watch_after,1,"legacy path must retain its clock waiter");
        }
        let wall_ns=begin.elapsed().as_nanos() as u64;
        assert_eq!(super::DR15_IDLE_BVH_SKIPPED.replace(0),usize::from(semantic && idle_proof),"write scan must follow the same closed idle proof");
        assert_eq!(super::DR15_IDLE_EFFECTS_SKIPPED.replace(0),usize::from(semantic && idle_proof),
            "exact idle proof must activate only on native recordings without publication effects");
        if timed {
            let (upload,consumer,gap,wait)=super::stamps::replay_end(stamp_start);
            if frame>=WARM {gpu_trace.push((frame,kind,upload,consumer,gap,wait,super::stamps::replay_cpu()));}
        }
        assert_eq!(super::DR15_EMPTY_PREP_SKIPPED.swap(0,Ordering::Relaxed),u64::from(semantic),
            "only native-only semantic submissions omit the empty watch/refresh plan");
        assert_eq!(super::DR15_EMPTY_DEFERRED_SKIPPED.swap(0,Ordering::Relaxed),u64::from(semantic),
            "native-only submission must not execute empty CPU deferred preparation");
        assert_eq!(super::DR15_BLOCKING_WAITS.swap(0,Ordering::Relaxed),u64::from(semantic && blocking),
            "native synchronous submissions must exercise the blocking D3D12 fence");
        assert_eq!(super::DR15_EARLY_EVENTS.swap(0,Ordering::Relaxed),u64::from(semantic && !blocking),
            "native synchronous explicit waits must register exactly one early completion event");
        assert_eq!(super::DR15_SHARED_CLOCK.swap(0,Ordering::Relaxed),u64::from(semantic),
            "native-only synchronous consumers must reuse their real completion fence for the clock");
        if semantic {
            let clock=host.card_clock().expect("consumer clock");
            let state=clock.state.lock().unwrap_or_else(|e|e.into_inner());
            assert!(state.2.is_some() && state.1.is_some(),
                "synchronous consumer must publish completed idle observation without watcher");
        }
        let prep_us=super::SUBMISSION_US[0].swap(0,Ordering::Relaxed);
        let gpu_interval_us=super::SUBMISSION_US[1].swap(0,Ordering::Relaxed);
        let [raw_bytes,raw_runs,scatter_words,pack_us]=send::STATS.each_ref().map(|v|v.swap(0,Ordering::Relaxed));
        let [bytes,runs,_,_]=crate::shadow::card_stats();
        // This replay executes synchronously. The production policy uses
        // the direct queue's implicit decay boundary for native heap updates.
        // Async replay independently requires the large-update COPY lane.
        let separate_event=super::event_separate(true,bytes,runs);
        let inline=semantic && bytes>0 && !separate_event && (!copy_queue || super::event_inline(true,bytes));
        let lane=semantic && bytes>0 && copy_queue && !separate_event && !super::event_inline(true,bytes);
        assert_eq!(super::DR15_INLINE_UPLOADS.swap(0,Ordering::Relaxed),u64::from(inline),
            "small direct prelude or historical inline control must actually execute");
        assert_eq!(super::DR15_COPY_UPLOADS.swap(0,Ordering::Relaxed),u64::from(lane),
            "large reference copy-lane path must actually execute");
        if semantic && frame>=WARM && bytes>0{
            policy_counts[if inline{0}else if lane{1}else{2}]+=1;
        }
        if semantic && frame==3 {
            assert_eq!((bytes,runs,raw_bytes,raw_runs,scatter_words),(2048,32,2048,32,0));
        }
        if semantic {
            assert_eq!(send::STAGED_BYTES.swap(0,Ordering::Relaxed),bytes,
                "initial fill and every announced byte in this bounded replay must use event-time upload memory");
            assert_eq!(send::DIRECT_CAPTURE_BYTES.swap(0,Ordering::Relaxed),bytes,
                "readable mapped event payloads must avoid kernel copies");
        }
        unsafe {
            assert!(host.device.GetDeviceRemovedReason().is_ok());
            let mut data=std::ptr::null_mut();
            back.Map(0,None,Some(&mut data)).unwrap();
            assert!(!data.is_null());
            assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),n),expected.as_slice(),"mode={mode} frame={frame}");
            back.Unmap(0,None);
        }
        if frame>=WARM {
            let m=&mut metrics[kind];
            m[0]+=1;m[1]+=announce_ns;m[2]+=prep_us;m[3]+=wall_ns;m[4]+=bytes;m[5]+=runs;
            m[6]+=gpu_interval_us;m[7]+=raw_bytes;m[8]+=raw_runs;m[9]+=scatter_words;m[10]+=pack_us;
            m[11]+=raw_announce_ns;m[12]+=announce_calls;
            samples[kind].push(wall_ns);
            trace.push((kind,frame,wall_ns,announce_ns,prep_us,gpu_interval_us,pack_us,raw_announce_ns,announce_calls));
        }
        list.reset();
    }
    // Untimed actual production capture, after every original replay
    // sample. Three immutable small announcements retain only final
    // destination bytes, even if title memory changes after announcing.
    if semantic && mib==1{
        let before_direct=send::DIRECT_CAPTURE_BYTES.load(Ordering::Relaxed);
        let before_staged=send::STAGED_BYTES.load(Ordering::Relaxed);
        let _=crate::shadow::card_stats();
        for (from,to,value) in [(256usize,320usize,0x81u8),(320,384,0x82),(272,336,0x83)]{
            unsafe{std::ptr::write_bytes((base+from) as *mut u8,value,to-from);}
            expected[from..to].fill(value);
            events::graphics_written(base+from,to-from,0);
        }
        unsafe{std::ptr::write_bytes((base+256) as *mut u8,0xff,128);}
        let packed=host.new_list().expect("packed immutable values");
        packed.mark_semantic_use();packed.keep(&shadow.buffer);packed.keep(&back);
        unsafe{packed.list.CopyBufferRegion(&back,0,&shadow.buffer,0,n as u64);}
        packed.close();host.execute(&[&packed]);
        let [uploaded,runs,_,_]=crate::shadow::card_stats();
        assert_eq!((uploaded,runs),(128,3),"disjoint final staged ranges, no obsolete bytes");
        assert_eq!(send::DIRECT_CAPTURE_BYTES.load(Ordering::Relaxed)-before_direct,192);
        assert_eq!(send::STAGED_BYTES.load(Ordering::Relaxed)-before_staged,128);
        unsafe{
            let mut data=std::ptr::null_mut();back.Map(0,None,Some(&mut data)).unwrap();
            assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),n),expected.as_slice());
            back.Unmap(0,None);
        }
        println!("DR15_STAGED_OVERLAY_EXACT captured=192 uploaded=128 regions=3");
    }
    for (frame,kind,upload,consumer,gap,wait,[pre_queue,body_queue,signal]) in gpu_trace {
        println!("DR15_GPU_SAMPLE mode={mode} scenario={kind} frame={frame} upload_ns={upload} consumer_ns={consumer} queue_gap_ns={gap} cpu_wait_ns={wait} pre_queue_cpu_ns={pre_queue} body_queue_cpu_ns={body_queue} signal_cpu_ns={signal} separate={}",u8::from(separate));
    }
    for (kind,frame,wall_ns,announce_ns,prep_us,gpu_interval_us,pack_us,raw_announce_ns,announce_calls) in trace {
        println!("DR15_SAMPLE mode={mode} scenario={kind} frame={frame} wall_ns={wall_ns} announce_ns={announce_ns} prep_us={prep_us} gpu_interval_us={gpu_interval_us} pack_us={pack_us} raw_announce_ns={raw_announce_ns} announce_calls={announce_calls}");
    }
    for (i,(kind,m)) in ["clean","sparse","dense","burst"].iter().zip(metrics).enumerate() {
        assert_eq!(m[0],(frames/4) as u64);
        let sample=&mut samples[i];sample.sort_unstable();
        let median=(sample[sample.len()/2-1]+sample[sample.len()/2])/2;
        let p95=sample[(sample.len()*95).div_ceil(100)-1];
        if semantic && *kind=="clean" {assert_eq!((m[4],m[5]),(0,0));}
        if semantic && (*kind=="sparse" || *kind=="burst") {
            // Native direct copies for small batches, no scatter dispatch.
            let runs=if *kind=="sparse" {m[0]}else{16*m[0]};
            assert_eq!((m[4],m[5],m[7],m[8],m[9]),(64*runs,runs,64*runs,runs,0));
        }
        println!("DR15_REPLAY mode={mode} scenario={kind} frames={} announce_ns={} prep_us={} wall_ns={} logical_bytes={} ranges={} gpu_interval_us={} raw_bytes={} raw_runs={} scatter_words={} pack_us={} raw_announce_ns={} announce_calls={} p50_wall_ns={median} p95_wall_ns={p95} exact=1",
            m[0],m[1],m[2],m[3],m[4],m[5],m[6],m[7],m[8],m[9],m[10],m[11],m[12]);
    }
    println!("DR15_FENCE_CONTROL mode={mode} blocking={} frames={frames}",u8::from(blocking));
    println!("DR15_IDLE_PROOF_CONTROL mode={mode} enabled={} frames={frames} exact=1",u8::from(idle_proof));
    if semantic && forced_separate.is_none() && !timing_control{
        assert_eq!(policy_counts,[0,0,(frames*3/4) as u64],
            "strict replay must execute the synchronous direct decay policy");
    }
    println!("DR15_REPLAY_POLICY mode={mode} inline={} copy_lane={} separate={}",policy_counts[0],policy_counts[1],policy_counts[2]);
    println!("DR15_REPLAY_EXACT mode={mode} frames={frames} warmup={WARM} bytes={n}");
}

#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore="explicit WARP adapter; separate baseline/semantic process"]
fn dr15_async_replay_exact() {
    use super::*;
    use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
    use crate::semantic_observer as events;
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let mode=std::env::var("DR15_REPLAY_MODE").expect("baseline or semantic");
    assert!(mode=="baseline" || mode=="semantic");
    let semantic=mode=="semantic";
    super::DR15_COPY_QUEUE.set(true);
    let host=super::host().expect("WARP device");
    const N:usize=1<<20;
    const MEM_WRITE_WATCH:u32=0x20_0000;
    let base=unsafe {VirtualAlloc(std::ptr::null(),N,MEM_COMMIT|MEM_RESERVE|MEM_WRITE_WATCH,PAGE_READWRITE)} as usize;
    assert_ne!(base,0);
    crate::watch::title_memory_allocated(base,N);
    unsafe {std::ptr::write_bytes(base as *mut u8,0x31,N);}
    let shadow=if semantic {
        events::hooked();events::graphics_hooked();
        events::reserved(base,N,0,0x27,0);
        events::graphics_cards_own(&[]);
        unsafe {admit(Span::new(base,N).unwrap(),host.uav_buffer(N as u64).unwrap(),false,false)}
            .expect("isolated admission").shadow.clone()
    }else{
        crate::shadow::by_address(base as u64,N as u64).unwrap()
    };
    assert!(shadow.device_local_copy());
    let lists:Vec<_>=(0..4).map(|_|host.new_list().unwrap()).collect();
    let backs:Vec<_>=(0..4).map(|_|host.read_back_buffer(N as u64).unwrap()).collect();
    let mut expected=vec![0x31u8;N];
    for depth in [2usize,4] {
        let mut maximum_outstanding=0u64;
        let mut send_ns=0u64;
        let mut drain_ns=0u64;
        let mut flight_samples=Vec::new();
        for batch in 0..17 {
            let begin=std::time::Instant::now();
            let mut snapshots=Vec::with_capacity(depth);
            let mut last=0;
            for i in 0..depth {
                let value=(depth*32+batch*4+i) as u8;
                // Overlapping generations, including the same range in
                // adjacent flights. Every consumer gets its own version.
                let at=((batch+i/2)%8)*65536;
                let len=131072;
                expected[at..at+len].fill(value);
                unsafe {std::ptr::write_bytes((base+at) as *mut u8,value,len);}
                if semantic {events::graphics_written(base+at,len,0);}
                let list=&lists[i];
                shadow.refresh(list,base as u64,N as u64);
                list.keep(&shadow.buffer);
                list.keep(&backs[i]);
                unsafe {list.list.CopyBufferRegion(&backs[i],0,&shadow.buffer,0,N as u64);}
                list.close();
                let boundary=events::submission_boundary();
                super::DR15_COPY_UPLOADS.store(0,std::sync::atomic::Ordering::Relaxed);
                let number=events::with_submission_boundary(boundary,||host.execute_own(list));
                assert_eq!(super::DR15_COPY_UPLOADS.swap(0,std::sync::atomic::Ordering::Relaxed),u64::from(semantic),"actual copy queue per flight");
                assert!(number>last,"every consumer must be independently sent ahead");
                last=number;
                let submitted=*host.submitted.lock().unwrap_or_else(|e|e.into_inner());
                let completed=unsafe{host.fence.GetCompletedValue()};
                assert_ne!(completed,u64::MAX);
                maximum_outstanding=maximum_outstanding.max(submitted.saturating_sub(completed));
                snapshots.push(expected.clone());
            }
            let sent=begin.elapsed().as_nanos() as u64;
            // No synchronous fence wait between consumers. Keep the lists,
            // replica and distinct readbacks alive until the relay lands all.
            let wait=std::time::Instant::now();
            host.settle(super::WHY_SYNC);
            let drained=wait.elapsed().as_nanos() as u64;
            assert!(super::submissions().1>=last);
            for i in 0..depth {
                unsafe {
                    let mut data=std::ptr::null_mut();
                    backs[i].Map(0,None,Some(&mut data)).unwrap();
                    assert!(!data.is_null());
                    assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),N),snapshots[i].as_slice(),
                        "mode={mode} depth={depth} batch={batch} flight={i}");
                    backs[i].Unmap(0,None);
                }
                lists[i].reset();
            }
            if batch!=0 {send_ns+=sent;drain_ns+=drained;flight_samples.push(sent+drained);}
        }
        flight_samples.sort_unstable();
        println!("DR15_ASYNC_EXACT mode={mode} depth={depth} batches=16 max_outstanding={maximum_outstanding} send_ns={send_ns} drain_ns={drain_ns} p50_batch_ns={} max_batch_ns={}",
            flight_samples[7],flight_samples[15]);
    }
}
