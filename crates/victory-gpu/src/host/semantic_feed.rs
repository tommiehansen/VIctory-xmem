// SPDX-License-Identifier: GPL-3.0-or-later
//! One persistent device-local graphics replica, backed by the unified
//! semantic registry and the existing CardPlan queue/retirement path.
//! Admission is separate from binding: the caller must establish the exact
//! registered resource and absence of legacy/UMA aliases before exposing it.

use super::{Host, send, fail};
use crate::shadow::Shadow;
use crate::semantic_heap::HeapProof;
use crate::semantic_memory::Span;
use windows::Win32::Graphics::Direct3D12::ID3D12Resource;
use std::sync::{Arc,Mutex,OnceLock};

pub(crate) struct Replica {
    pub(crate) shadow:Arc<Shadow>,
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
    let _making=MAKING.lock().unwrap_or_else(|e|e.into_inner());
    if let Some(replica)=REPLICA.get() {
        return (replica.proof.span==span
            && replica.shadow.buffer==buffer
            && crate::semantic_observer::graphics_current(&replica.proof)).then_some(replica);
    }
    // SAFETY: caller provides a live resource.
    if unsafe { buffer.GetDesc() }.Width < span.len() as u64 { return None; }
    let proof=crate::semantic_observer::begin_graphics(span,gpu_initialized,diagnostic)?;
    assert!(REPLICA.set(Replica{shadow:Arc::new(Shadow::semantic_replica(buffer,span)),proof,diagnostic}).is_ok(),"semantic replica published twice");
    REPLICA.get()
}

/// Route every admitted view to the same native resource; never mix replicas.
pub(crate) fn lookup(address:u64,len:u64)->Option<Arc<Shadow>> {
    let replica=REPLICA.get()?;
    let span=Span::new(address as usize,len.max(1) as usize)?;
    if !replica.proof.span.overlaps(span) { return None; }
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
    if let Some(replica)=REPLICA.get()
        && let Some(span)=Span::new(start as usize,len as usize)
        && replica.proof.span.overlaps(span) {
        fail(format_args!("legacy window overlaps the semantic graphics replica"));
    }
}

pub(crate) fn admitted()->bool {REPLICA.get().is_some()}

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

pub(crate) fn gpu_write(address:usize,len:usize) {
    read_proof(address,len,false);
    if len==0 { return; }
    let r=REPLICA.get().unwrap();
    let at=address-r.proof.span.start();
    if !r.proof.excluded.iter().any(|&(a,b)|a<=at && at+len<=b) {
        fail(format_args!("GPU write outside the exact semantic ownership proof"));
    }
}

/// The submission lock is held by Host::submit. Capture ordering is under
/// the registry lock, but allocation/staging happens after it is released.
/// A poisoned proof or allocation failure after publication is fatal;
/// no stale legacy destination can replace this replica.
pub(super) fn prepare(host:&Host)->Option<send::EventUpload> {
    let replica=REPLICA.get()?;
    let captured=crate::semantic_observer::take_graphics(&replica.proof)
        .unwrap_or_else(|_|fail(format_args!("semantic graphics proof or original submission boundary invalidated after admission")));
    if captured.writes.is_empty() { return None; }
    let upload=send::EventUpload::from_capture(host,captured,replica.shadow.buffer.clone())
        .unwrap_or_else(||fail(format_args!("semantic graphics staging allocation failed after admission")));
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
    assert!(producer.capture(host,2048,&[0x5d;1024]));
    let init=host.card_before_events(Some(send::EventUpload::new(producer,card.clone(),&[]))).unwrap();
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
    assert!(host.card_before().is_none(),"clean submission must not upload");
    title[1024..4096].fill(0x79);
    events::graphics_written(base+1024,3072,0);
    title[1536..3584].fill(0xab);
    events::graphics_written(base+1536,2048,5);
    assert!(events::check_graphics(span));
    let mut expected=title.clone();
    expected[2048..3072].fill(0x5d);
    // Deferred consumer uses bytes as announced, not later source changes.
    title.fill(0xff);
    let second=host.card_before().expect("event update");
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
        let completed=fence.GetCompletedValue();
        host.card_done(init,1,completed);host.card_done(first,1,completed);host.card_done(second,1,completed);
    }
    // Independent check must find the late write; it may never repair it.
    assert!(!events::check_graphics(span));
    assert!(!events::graphics_current(&replica.proof));
    println!("DR15_GRAPHICS_REPLICA_WARP_EXACT bytes={N} gpu_owned=1024 clean_uploads=0");
}
