// SPDX-License-Identifier: GPL-3.0-or-later
//! Graphics-heap admission and immutable announcement capture.
//! Adapted from Larp a02f9164 heapfeed.rs and Mandy #151. This state is
//! owned by the unified Registry, not a second global ownership map.
//! Host upload allocation is deliberately outside the registry lock.

use crate::semantic_ranges::{intersection, joined, outside, outside_iter, Copies, CopyRange};
use crate::semantic_memory::Span;
use std::collections::VecDeque;
use std::sync::Arc;

// D3D12's removed-device sentinel is not a completed fence.
pub(crate) fn fence_complete(required:u64,completed:u64)->bool {
    required!=0 && completed!=u64::MAX && completed>=required
}

pub(crate) const MAX_PENDING: usize = 512 << 20;
const MAX_EVENTS: usize = 262_144;
#[cfg(windows)]
const MIN_UNLOCKED:usize=64<<10;
const AUDIT_BYTES:usize=64<<20;
const AUDIT_EVENTS:usize=65_536;

// Diagnostics only: bounded event-time bytes, never used to repair title memory.
// A reset loses evidence, not correctness. Unknown bytes are counted separately.
#[derive(Default)]
struct Audit {
    pieces:Copies,
    snapshots:Vec<Vec<u8>>,
    bytes:usize,
    stats:[u64;8],
    flip_stats:[u64;8],
    regions:Vec<(&'static str,usize,usize)>,
    transient:Option<(usize,usize)>,
}

impl Audit {
    fn clear(&mut self) {
        self.pieces=Copies::default(); self.snapshots.clear(); self.bytes=0;
        self.stats[6]=self.stats[6].saturating_add(1);
    }
    fn capture(&mut self, from:usize, to:usize, mut read:impl FnMut(usize,&mut[u8])->bool) {
        let n=to-from;
        if n>AUDIT_BYTES || self.bytes.checked_add(n).is_none_or(|v|v>AUDIT_BYTES)
            || self.snapshots.len()>=AUDIT_EVENTS { self.clear(); }
        if n>AUDIT_BYTES { self.stats[5]=self.stats[5].saturating_add(n as u64);return; }
        let mut bytes=Vec::new();
        if bytes.try_reserve_exact(n).is_err() || self.snapshots.try_reserve(1).is_err() {
            self.clear();self.stats[5]=self.stats[5].saturating_add(n as u64);return;
        }
        bytes.resize(n,0);
        if !read(from,&mut bytes) { self.clear();self.stats[5]=self.stats[5].saturating_add(n as u64);return; }
        let source=self.snapshots.len();
        assert!(self.pieces.insert(CopyRange{at:from,end:to,source,offset:0}));
        self.snapshots.push(bytes); self.bytes+=n;
    }
    fn compare(&mut self, from:usize,to:usize, mut read:impl FnMut(usize,&mut[u8])->bool) {
        self.stats[0]=self.stats[0].saturating_add((to-from) as u64);
        let mut known=0usize;
        let mut scratch=[0u8;4096];
        for r in self.pieces.intersecting(from,to) {
            let a=r.at.max(from);let b=r.end.min(to);
            known+=b-a;
            for start in (a..b).step_by(scratch.len()) {
                let n=(b-start).min(scratch.len());
                let offset=r.offset+(start-r.at);
                if read(start,&mut scratch[..n]) {
                    let expected=&self.snapshots[r.source][offset..offset+n];
                    let mismatch=scratch[..n].iter().zip(expected).filter(|(x,y)|x!=y).count() as u64;
                    self.stats[1]=self.stats[1].saturating_add(n as u64);
                    self.stats[2]=self.stats[2].saturating_add(mismatch);
                } else {self.stats[3]=self.stats[3].saturating_add(n as u64);}
            }
        }
        self.stats[4]=self.stats[4].saturating_add((to-from-known) as u64);
        self.stats[7]=self.stats[7].saturating_add(1);
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HeapProof {
    pub(crate) span: Span,
    pub(crate) epoch: u64,
    pub(crate) excluded: Vec<(usize, usize)>,
}

impl HeapProof {
    // A directory entry grants write access to an entire page. Mixed CPU/GPU
    // ownership cannot be represented, even if a particular bind is smaller.
    pub(crate) fn page_writable(&self,span:Span)->Option<bool> {
        if !self.span.contains(span) {return None;}
        let a=span.start()-self.span.start();let b=span.end()-self.span.start();
        match intersection(&self.excluded,a,b) {
            Some((x,y)) if x<=a && b<=y=>Some(true),
            Some(_)=>None,
            None=>Some(false),
        }
    }
}

/// Event revisions at the original title submission boundaries, preserved
/// through delayed translation, splitting and joining. Zero means unknown.
#[derive(Clone,Copy,Debug,Default,Eq,PartialEq)]
pub(crate) struct Boundary {
    pub(crate) first:u64,
    pub(crate) last:u64,
}
impl Boundary {
    pub(crate) fn at(revision:u64)->Self {Self{first:revision,last:revision}}
    pub(crate) fn merge(self,other:Self)->Self {
        Self{first:self.first.min(other.first),last:self.last.max(other.last)}
    }
    pub(crate) fn exact(self,revision:u64)->bool {
        revision!=0 && self.first==revision && self.last==revision
    }
}

// Small announcements are common (descriptor records and constants).
// Keep their immutable bytes with the revision rather than allocating a
// separate heap buffer per event. MAX_EVENTS bounds inline metadata.
const INLINE_CAPTURE:usize=64;

pub(crate) enum CaptureBytes {
    Inline {len:u8,data:[u8;INLINE_CAPTURE]},
    Heap(Vec<u8>),
}

impl CaptureBytes {
    fn new(n:usize)->Option<Self> {
        if n<=INLINE_CAPTURE {
            return Some(Self::Inline{len:n as u8,data:[0;INLINE_CAPTURE]});
        }
        let mut bytes=Vec::new();
        bytes.try_reserve_exact(n).ok()?;
        bytes.resize(n,0);
        Some(Self::Heap(bytes))
    }

    fn as_mut_slice(&mut self)->&mut [u8] {
        match self {
            Self::Inline{len,data}=>&mut data[..usize::from(*len)],
            Self::Heap(bytes)=>bytes,
        }
    }
}

impl std::ops::Deref for CaptureBytes {
    type Target=[u8];
    fn deref(&self)->&[u8] {
        match self {
            Self::Inline{len,data}=>&data[..usize::from(*len)],
            Self::Heap(bytes)=>bytes,
        }
    }
}

// A mapped event is already its payload. Do not initialize a dummy
// 64-byte CPU snapshot or carry both representations in each queue entry.
// Cached byte snapshots are revisited by the native 128-byte AVX2
// scanner. Align the allocation, not the title address or logical range.
// Every split/shared payload retains the original byte offsets.
#[repr(C,align(64))]
#[derive(Clone,Copy)]
struct SnapshotLine([u8;64]);

#[derive(Default)]
struct SnapshotBytes {
    lines:Vec<std::mem::MaybeUninit<SnapshotLine>>,
    len:usize,
    // Optional explicit WRITE_BACK mapping is also the immutable GPU
    // copy source. It never uses the ordinary write-combined upload pool.
    #[cfg(windows)]
    mapped:Option<crate::host::send::StagedCapture>,
}

impl Clone for SnapshotBytes{
    fn clone(&self)->Self{
        // A historical reader may still own the mapping. Clones are
        // independent ordinary CPU storage, never writable mapped aliases.
        let mut bytes=Self::new();
        bytes.extend_from_slice(self.as_slice());
        bytes
    }
}
impl std::fmt::Debug for SnapshotBytes{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.debug_struct("SnapshotBytes").field("len",&self.len).field("capacity",&self.capacity()).finish()
    }
}

impl SnapshotBytes {
    fn new()->Self{Self::default()}
    fn len(&self)->usize{self.len}
    fn capacity(&self)->usize{
        #[cfg(windows)]
        if let Some(mapped)=&self.mapped{return mapped.len();}
        self.lines.capacity()*64
    }
    fn is_empty(&self)->bool{self.len==0}

    #[cfg(windows)]
    fn mapped(len:usize)->Option<Self>{
        Some(Self{lines:Vec::new(),len:0,mapped:Some(crate::host::send::cached_snapshot(len)?)})
    }
    #[cfg(windows)]
    fn is_mapped(&self)->bool{self.mapped.is_some()}
    #[cfg(windows)]
    fn writable(&self)->bool{self.mapped.as_ref().is_none_or(|m|m.cached_unique())}
    #[cfg(windows)]
    fn demote(&mut self,need:usize)->Result<(),std::collections::TryReserveError>{
        let mut bytes=Self::new();
        bytes.try_reserve_exact(need.max(self.len))?;
        bytes.extend_from_slice(self.as_slice());
        *self=bytes;
        Ok(())
    }
    #[cfg(windows)]
    fn mapped_source(&self,from:usize,to:usize)->Option<crate::host::send::StagedCapture>{
        if to>self.len{return None;}
        self.mapped.as_ref()?.cached_slice(from,to)
    }

    fn ptr(&self)->*const u8{
        #[cfg(windows)]
        if let Some(mapped)=&self.mapped{return mapped.cached_ptr();}
        self.lines.as_ptr().cast()
    }
    fn mut_ptr(&mut self)->*mut u8{
        #[cfg(windows)]
        if let Some(mapped)=&self.mapped{
            assert!(mapped.cached_unique(),"cached snapshot still has a GPU reader");
            return mapped.cached_ptr();
        }
        self.lines.as_mut_ptr().cast()
    }

    fn try_reserve_exact(&mut self,additional:usize)->Result<(),std::collections::TryReserveError>{
        let bytes=self.len.saturating_add(additional);
        #[cfg(windows)]
        if self.mapped.is_some(){
            if bytes<=self.capacity() && self.writable(){return Ok(());}
            return self.demote(bytes);
        }
        let need=bytes.div_ceil(64);
        self.lines.try_reserve_exact(need.saturating_sub(self.lines.len()))
    }

    // Only the logical byte prefix is initialized; padding is never
    // exposed, compared, uploaded or counted as a logical write.
    fn storage_len(&mut self,len:usize){
        #[cfg(windows)]
        if self.mapped.is_some(){
            if len<=self.capacity() && self.writable(){return;}
            self.demote(len).expect("snapshot storage allocation");
        }
        let need=len.div_ceil(64);
        if need>self.lines.len(){
            self.lines.reserve_exact(need-self.lines.len());
        }
        // SAFETY: MaybeUninit elements need no initialization or drop.
        // Capacity is sufficient, and callers initialize all new logical
        // bytes before changing self.len.
        unsafe{self.lines.set_len(need);}
    }

    fn resize(&mut self,len:usize,value:u8){
        self.storage_len(len);
        if len>self.len{
            unsafe{self.mut_ptr().add(self.len).write_bytes(value,len-self.len);}
        }
        self.len=len;
    }

    // A cold full capture overwrites every logical byte. Do not zero
    // newly reserved storage before that copy. Partial failure leaves
    // no initialized logical prefix available to callers.
    // SAFETY: a true result from write must initialize all len bytes.
    #[cfg(any(windows,test))]
    unsafe fn overwrite_exact(&mut self,len:usize,write:impl FnOnce(*mut u8,usize)->bool)->bool{
        if self.try_reserve_exact(len.saturating_sub(self.len)).is_err(){return false;}
        self.len=0;
        self.storage_len(len);
        if !write(self.mut_ptr(),len){return false;}
        self.len=len;
        true
    }

    fn clear(&mut self){self.lines.clear();self.len=0;}

    fn extend_from_slice(&mut self,bytes:&[u8]){
        let len=self.len.checked_add(bytes.len()).expect("snapshot length");
        self.storage_len(len);
        // SAFETY: source cannot alias a mutable snapshot. All appended
        // bytes fit in the reserved, correctly aligned allocation.
        unsafe{std::ptr::copy_nonoverlapping(bytes.as_ptr(),self.mut_ptr().add(self.len),bytes.len());}
        self.len=len;
    }

    fn as_slice(&self)->&[u8]{
        // SAFETY: every byte in the logical prefix is initialized.
        unsafe{std::slice::from_raw_parts(self.ptr(),self.len)}
    }

    #[cfg(test)]
    fn filled(len:usize,value:u8)->Self{
        let mut bytes=Self::new();bytes.resize(len,value);bytes
    }
}

impl std::ops::Deref for SnapshotBytes{
    type Target=[u8];
    fn deref(&self)->&[u8]{self.as_slice()}
}
impl std::ops::DerefMut for SnapshotBytes{
    fn deref_mut(&mut self)->&mut[u8]{
        // SAFETY: exclusive borrow and initialized logical prefix.
        #[cfg(windows)]
        if !self.writable(){self.storage_len(self.len);}
        unsafe{std::slice::from_raw_parts_mut(self.mut_ptr(),self.len)}
    }
}

// The actual WARP consumer reads the old mapping after the CPU cache
// has already been updated. A GPU source lease must force copy-on-write.
#[cfg(all(windows,test,feature="diagnostics"))]
pub(crate) fn cached_snapshot_lease_warp_exact()->bool{
    const N:usize=1<<20;
    let Some(mut bytes)=SnapshotBytes::mapped(N)else{return false;};
    bytes.resize(N,0x31);
    assert!(bytes.writable());
    let source=bytes.mapped_source(0,N).expect("initialized mapped snapshot");
    assert!(!bytes.writable());
    let host=crate::host::host().expect("WARP device");
    let back=host.read_back_buffer(N as u64).unwrap();
    let list=host.new_list().unwrap();
    list.keep(&back);
    unsafe{source.copy_range_to(&list.list,&back,0,0,N);}
    list.close();
    bytes[0]=0x77;
    bytes[N-1]=0x99;
    assert!(!bytes.is_mapped());
    assert_eq!((bytes[0],bytes[N-1]),(0x77,0x99));
    host.execute(&[&list]);
    unsafe{
        let mut data=std::ptr::null_mut();
        back.Map(0,None,Some(&mut data)).unwrap();
        assert!(!data.is_null());
        assert!(std::slice::from_raw_parts(data.cast::<u8>(),N).iter().all(|&b|b==0x31));
        back.Unmap(0,None);
        source.finished();
    }
    list.reset();

    // Charge rounded capacity, not just the logical interval, when a
    // partial drain retires an older direct source. A pending GPU lease
    // also forbids detachment even when the CPU cache Arc is exclusive.
    let len=N+65;
    let span=Span::new(0x10000,len).unwrap();
    let mut graphics=Graphics::default();
    graphics.reserve(span);graphics.cards_own(&[]);
    let proof=graphics.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
    graphics.take(&proof).unwrap();
    let mut first=SnapshotBytes::mapped(len).expect("same supported cached backing");
    first.resize(len,0x31);
    let capacity=first.capacity();
    assert!(capacity>=len);
    let ticket=graphics.dedup_ticket(span).unwrap();
    assert!(graphics.publish_dedup(DedupCapture{ticket,bytes:first,runs:vec![(0,len)],sparse:false,compact:false}));
    assert_eq!(graphics.pending_bytes,capacity);
    let cut=Boundary::at(graphics.revision());
    let ticket=graphics.dedup_ticket(span).unwrap();
    let ticket=graphics.detach_dedup_ticket(ticket);
    assert!(!ticket.detached);
    let second=ticket.capture(|_,b|{b.fill(0x55);true}).unwrap();
    let second_capacity=second.bytes.capacity();
    assert!(graphics.publish_dedup(second));
    assert_eq!(graphics.pending_bytes,capacity+second_capacity);
    let historical=graphics.take_at(&proof,Some(cut)).unwrap();
    assert_eq!(graphics.pending_bytes,second_capacity);
    let old=historical.writes[0].staged().expect("direct cached historical source");
    assert_eq!(old.retained_bytes(),capacity);
    let latest=graphics.take(&proof).unwrap();
    assert_eq!(graphics.pending_bytes,0);
    assert!(latest.writes[0].cpu_bytes().unwrap().iter().all(|&b|b==0x55));
    let back=host.read_back_buffer(len as u64).unwrap();
    list.keep(&back);
    unsafe{old.copy_range_to(&list.list,&back,0,0,len);}
    list.close();host.execute(&[&list]);
    unsafe{
        let mut data=std::ptr::null_mut();
        back.Map(0,None,Some(&mut data)).unwrap();
        assert!(!data.is_null());
        assert!(std::slice::from_raw_parts(data.cast::<u8>(),len).iter().all(|&b|b==0x31));
        back.Unmap(0,None);
    }
    list.reset();
    println!("DR15_CACHED_SNAPSHOT_LEASE_EXACT bytes={N} historical={len} capacity={capacity}");
    true
}

enum Payload {
    Cpu(CaptureBytes),
    // Dense event and comparison cache share a single immutable allocation.
    Shared{bytes:Arc<SnapshotBytes>,from:usize,to:usize,
        #[cfg(windows)] reserved:Option<crate::host::send::StagedCapture>},
    #[cfg(windows)]
    Staged(crate::host::send::StagedCapture),
}

pub(crate) struct Capture {
    revision:u64,
    // only the first fill of a never-exposed reference heap may seed GPU-owned bytes
    pub(crate) initial_full:bool,
    pub(crate) offset: usize,
    payload:Payload,
}

// A detached immutable source and exclusive mapped reservation. Both
// remain alive until the synchronous staging join returns.
#[cfg(windows)]
pub(crate) struct ReservedSnapshot{
    staged:crate::host::send::StagedCapture,
    bytes:Arc<SnapshotBytes>,
    from:usize,
    to:usize,
}

#[cfg(windows)]
impl ReservedSnapshot{
    pub(crate) fn len(&self)->usize{self.to-self.from}
    pub(crate) fn finish(&self){
        // The reservation is disjoint from all other staging writes and
        // is not available to the GPU until the entire copy batch joins.
        unsafe{self.staged.write_snapshot(&self.bytes[self.from..self.to]);}
    }
}

impl Capture {
    pub(crate) fn len(&self)->usize {
        match &self.payload {
            Payload::Cpu(bytes)=>bytes.len(),
            Payload::Shared{from,to,..}=>to-from,
            #[cfg(windows)]
            Payload::Staged(s)=>s.len(),
        }
    }

    // Charge the complete allocation, including unused capacity, rather
    // than only the logical upload range. A shared capture has one run.
    fn retained_bytes(&self)->usize{
        match &self.payload{
            Payload::Shared{bytes,..}=>bytes.capacity(),
            #[cfg(windows)]
            Payload::Staged(s)=>s.retained_bytes(),
            _=>self.len(),
        }
    }

    pub(crate) fn cpu_bytes(&self)->Option<&[u8]> {
        match &self.payload {
            Payload::Cpu(bytes)=>Some(bytes),
            Payload::Shared{bytes,from,to,..}=>Some(&bytes[*from..*to]),
            #[cfg(windows)]
            Payload::Staged(_)=>None,
        }
    }

    #[cfg(windows)]
    fn reserve_shared_snapshot(&mut self,arena:&mut crate::host::send::EventStaging)->usize{
        if let Payload::Shared{from,to,reserved,..}=&mut self.payload{
            debug_assert!(reserved.is_none());
            let len=*to-*from;
            *reserved=arena.reserve_snapshot(len);
            if reserved.is_some(){return len;}
        }
        0
    }

    // Serial reservations need neither an extra Arc lease nor a work item.
    #[cfg(windows)]
    pub(crate) fn finish_reserved_snapshot(&mut self){
        if let Payload::Shared{bytes,from,to,reserved}=&mut self.payload{
            if let Some(staged)=reserved.take(){
                // The detached event owns this exclusive reservation.
                unsafe{staged.write_snapshot(&bytes[*from..*to]);}
                self.payload=Payload::Staged(staged);
            }
        }
    }

    #[cfg(windows)]
    pub(crate) fn take_reserved_snapshot(&mut self)->Option<ReservedSnapshot>{
        let Payload::Shared{bytes,from,to,reserved}=&mut self.payload else{return None;};
        let staged=reserved.take()?;
        let work=ReservedSnapshot{staged:staged.clone(),bytes:bytes.clone(),from:*from,to:*to};
        self.payload=Payload::Staged(staged);
        Some(work)
    }

    #[cfg(windows)]
    pub(crate) fn staged(&self)->Option<&crate::host::send::StagedCapture> {
        match &self.payload {
            Payload::Cpu(_)|Payload::Shared{..}=>None,
            Payload::Staged(s)=>Some(s),
        }
    }

    #[cfg(windows)]
    pub(crate) fn into_staged(self)->Option<crate::host::send::StagedCapture> {
        match self.payload {
            Payload::Cpu(_)|Payload::Shared{..}=>None,
            Payload::Staged(s)=>Some(s),
        }
    }
}

pub(crate) struct Captured {
    pub(crate) proof: HeapProof,
    pub(crate) writes: Vec<Capture>,
    #[cfg(windows)]
    pub(crate) replenish: bool,
    // Exact successful reservations, counted during the existing drain.
    #[cfg(windows)]
    pub(crate) reserved: (usize,usize),
}

// Only outstanding large captures are tracked. They already own a
// position in pending, and do not form another ownership registry.
#[cfg(all(windows,test))]
pub(crate) static UNLOCKED_WAIT_STARTED:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

#[cfg(windows)]
struct UnlockedEvent {
    span:Span,
    revision:u64,
    ready:std::sync::Arc<std::sync::OnceLock<bool>>,
}

// larp-amd #248 (GPL-3.0-or-later): exact large-range snapshots,
// 4 KiB comparisons and at most 64 KiB between changed pages.
// XMEM requires unchanged ownership and the same exact cached generation.
// Disjoint writes may advance the global revision without invalidating
// a retained cache entry; overlapping writes always retire that entry.
const DEDUP_MIN:usize=1<<20;
const DEDUP_MAX:usize=8<<20;
const DEDUP_ENTRIES:usize=8;

#[cfg(windows)]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct JournalEntry {
    span:Span,
    revision:u64,
    cut:u64,
    cooldown:u8,
    full_streak:u8,
}

#[cfg(windows)]
pub(crate) struct JournalTicket {
    span:Span,
    revision:u64,
    epoch:u64,
    previous:Option<JournalEntry>,
}

#[cfg(windows)]
pub(crate) struct JournalCapture {
    ticket:JournalTicket,
    // None means full ordinary capture. An empty Vec is a clean cut.
    runs:Option<Vec<(usize,usize)>>,
    cut:u64,
    cooldown:u8,
    full_streak:u8,
    unavailable:bool,
}

#[cfg(windows)]
impl JournalTicket {
    pub(crate) fn capture(self)->JournalCapture{
        let previous=self.previous;
        if let Some(old)=previous.filter(|e|e.cooldown!=0){
            return JournalCapture{ticket:self,runs:None,cut:0,cooldown:old.cooldown-1,full_streak:0,unavailable:false};
        }
        let prior=previous.map_or(0,|e|e.cut);
        let (cut,masks)=match crate::watch::semantic_journal_cut(self.span.start(),self.span.end(),prior){
            Some(crate::watch::SemanticJournalCut::Exact(cut,masks))=>(cut,masks),
            Some(crate::watch::SemanticJournalCut::DenseWithoutReset)=>{
                return JournalCapture{ticket:self,runs:None,cut:0,cooldown:8,full_streak:0,unavailable:false};
            }
            None=>{
                return JournalCapture{ticket:self,runs:None,cut:0,cooldown:0,full_streak:0,unavailable:true};
            }
        };
        // A rearm is a full capture, not evidence of high density.
        if prior==0{
            return JournalCapture{ticket:self,runs:None,cut,cooldown:0,full_streak:0,unavailable:false};
        }
        let selected=masks.iter().map(|m|m.count_ones() as usize).sum::<usize>();
        // Full and half-full alternating writes are common. A full
        // update is not sufficient evidence to bypass the next cut.
        // Copy exact selected pages, including equal-value stores.
        // Only consecutive full or fragmented cuts enter the cooldown.
        let runs=if selected==self.span.len()/4096{None}else{journal_runs(&masks,self.span.len())};
        let full_streak=if runs.is_none(){previous.map_or(0,|e|e.full_streak).saturating_add(1)}else{0};
        JournalCapture{ticket:self,runs,cut,cooldown:if full_streak>=2{8}else{0},full_streak,unavailable:false}
    }
}

#[cfg(windows)]
impl JournalCapture {
    pub(crate) fn full(&self)->bool{self.runs.is_none()}
    // Only a conservative full-copy hint. Never authorizes skipping bytes.
    pub(crate) fn bypass_hint(&self)->u8{
        if self.unavailable{u8::MAX}else{self.cooldown}
    }
}

// Never bridge a clean gap with newly read live bytes. A later write
// to that gap belongs to a later cut. Bound fragmentation before capture.
#[cfg(any(windows,test))]
fn journal_runs(masks:&[u16],len:usize)->Option<Vec<(usize,usize)>>{
    if len==0 || len%(64<<10)!=0 || masks.len()!=len/(64<<10){return None;}
    let mut runs:Vec<(usize,usize)>=Vec::new();
    for (block,&mask) in masks.iter().enumerate(){
        let mut bits=mask;
        while bits!=0{
            let first=bits.trailing_zeros() as usize;
            let count=(bits>>first).trailing_ones() as usize;
            bits&=!((((1u32<<count)-1)<<first) as u16);
            let at=(block*16+first)*4096;
            let end=at+count*4096;
            if let Some(last)=runs.last_mut().filter(|r|r.1==at){last.1=end;}
            else{
                if runs.len()>=64{return None;}
                runs.push((at,end));
            }
        }
    }
    Some(runs)
}

#[cfg(all(windows,test))]
pub(crate) static JOURNAL_CAPTURED_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
#[cfg(all(windows,test))]
pub(crate) static JOURNAL_FULL_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);


struct LastSent {
    span:Span,
    bytes:Arc<SnapshotBytes>,
    revision:u64,
    #[cfg(windows)]
    watch_cut:Option<u64>,
    #[cfg(windows)]
    watch_dense_streak:u8,
}

pub(crate) struct DedupTicket {
    span:Span,
    revision:u64,
    epoch:u64,
    last:Option<Arc<SnapshotBytes>>,
    cached_revision:Option<u64>,
    scratch:SnapshotBytes,
    detached:bool,
    #[cfg(windows)]
    mapped_candidate:bool,
    #[cfg(windows)]
    watch_cut:Option<u64>,
    #[cfg(windows)]
    watch_dense_streak:u8,
}

pub(crate) struct DedupCapture {
    ticket:DedupTicket,
    bytes:SnapshotBytes,
    runs:Vec<(usize,usize)>,
    sparse:bool,
    compact:bool,
}

#[cfg(any(windows,test))]
impl DedupCapture {
    // A competing ticket may have acquired the prior snapshot after the
    // initial capture chose sparse reconstruction. Materialize its gaps
    // outside the registry lock rather than cloning the entire Arc there.
    pub(crate) fn into_full(mut self)->Option<Self>{
        if self.sparse{
            let last=self.ticket.last.as_ref().expect("sparse capture requires prior snapshot");
            if self.compact{
                self.bytes=expand_compact_snapshot(&self.bytes,last,&self.runs)?;
                self.compact=false;
            }else{
                complete_sparse_snapshot(&mut self.bytes,last,&self.runs);
            }
            self.sparse=false;
        }
        Some(self)
    }
}

impl DedupTicket {
    // Read exactly once outside the registry lock; never re-read a live
    // gap while constructing changed runs or later preparing a submission.
    pub(crate) fn capture(self,read:impl FnMut(usize,&mut[u8])->bool)->Option<DedupCapture>{
        self.capture_impl(read,false)
    }

    #[cfg(windows)]
    pub(crate) fn capture_native(self,read:impl FnMut(usize,&mut[u8])->bool)->Option<DedupCapture>{
        self.capture_impl(read,true)
    }

    fn capture_impl(mut self,mut read:impl FnMut(usize,&mut[u8])->bool,_native:bool)->Option<DedupCapture>{
        // A fresh kernel cut precedes the snapshot. Writes during a
        // later capture remain dirty for its successor. Unsupported or
        // contended watch queries use the exact full compare; no cut is
        // retained from a failed query.
        #[cfg(windows)]
        let ask_watch=_native && (self.last.is_none() || (self.detached && self.watch_dense_streak<2))
            && self.watch_cut.is_some();
        #[cfg(windows)]
        let watched=if ask_watch{
            self.watch_cut.and_then(|prior|crate::watch::semantic_event_cut(self.span.start(),self.span.end(),prior))
        }else{None};
        #[cfg(windows)]
        {
            // Sustained high-density events take the original full compare.
            // A sparse event resets the streak so low-density and mixed
            // updates retain exact dirty-page selection. An older cut only
            // over-reports dirtiness.
            // A failed attempted query never leaves an armed proof.
            if ask_watch{self.watch_cut=watched.as_ref().map(|(cut,_)|*cut);}
            else if !_native{self.watch_cut=None;}
        }
        // A detached cache entry is represented in the registry only by
        // its empty generation marker. The original bytes are exclusively
        // owned by this ticket. Faults discard them and use normal fallback.
        #[cfg(windows)]
        if self.detached{
            let mut bytes=std::mem::take(&mut self.scratch);
            let masks=if let Some((_,dirty))=watched{
                crate::safecopy::compare_event_inplace_watched(&mut bytes,self.span.start(),&dirty)?
            }else{
                crate::safecopy::compare_event_inplace(&mut bytes,self.span.start())?
            };
            // Count actual changed pages during run construction. A
            // coalesced upload can bridge clean gaps and overstate density.
            // Two consecutive dense cuts preserve the half-dense warm
            // update before selecting the existing untracked path.
            let (runs,changed)=dedup_mask_runs_counted(&masks,bytes.len());
            self.watch_dense_streak=if self.watch_cut.is_some() && changed>= (bytes.len()/4096).div_ceil(2){
                self.watch_dense_streak.saturating_add(1).min(2)
            }else{0};
            return Some(DedupCapture{ticket:self,bytes,runs,sparse:false,compact:false});
        }
        // When another producer has checked out the bounded scratch pool,
        // compare one group at a time instead of zeroing a full heap chunk.
        // Dense or contended results are expanded before publication.
        #[cfg(windows)]
        if _native && self.scratch.capacity()<self.span.len()
            && self.last.as_ref().is_some_and(|last|Arc::strong_count(last)<=2)
            && self.span.len()%4096==0{
            let last=self.last.as_ref().unwrap();
            let spare=std::mem::take(&mut self.scratch);
            if let Some((bytes,runs))=compact_native_delta(self.span.start(),last,spare){
                let sparse=runs.is_empty() || (bytes.len()<self.span.len()/2 && Arc::strong_count(last)<=2);
                if sparse{return Some(DedupCapture{ticket:self,bytes,runs,sparse:true,compact:true});}
                let full=if runs.as_slice()==[(0,last.len())] && bytes.len()==last.len(){bytes}
                    else{expand_compact_snapshot(&bytes,last,&runs)?};
                return Some(DedupCapture{ticket:self,bytes:full,runs,sparse:false,compact:false});
            }
            // Failed native comparison: overwrite with the existing exact
            // kernel/direct fallback, never publish a partial compact delta.
        }
        let mut bytes=std::mem::take(&mut self.scratch);
        #[cfg(windows)]
        if _native && self.last.is_none() && self.mapped_candidate
            && bytes.capacity()<self.span.len(){
            // Cold first capture only. Allocation and capability check
            // are outside the registry; the original CPU path remains
            // the fallback on unsupported/budget-limited devices.
            if let Some(mapped)=SnapshotBytes::mapped(self.span.len()){bytes=mapped;}
        }
        #[cfg(windows)]
        if _native && self.last.is_none() && bytes.len()<self.span.len() && crate::safecopy::on(){
            let len=self.span.len();
            let src=self.span.start() as *const u8;
            // SAFETY: copy_event initializes exactly len bytes on success.
            // A fault leaves the scratch logically empty; the ordinary
            // initialized exact-copy fallback below overwrites it.
            if unsafe{bytes.overwrite_exact(len,|dst,n|crate::safecopy::copy_event(dst,src,n))}{
                return Some(DedupCapture{ticket:self,bytes,runs:vec![(0,len)],sparse:false,compact:false});
            }
        }
        // A competing reader requires a full immutable replacement.
        // The full scanner writes every byte; avoid zeroing fresh scratch
        // before immediately overwriting it. Sparse scanners still need
        // initialized storage and retain the original path.
        #[cfg(windows)]
        if _native && bytes.len()<self.span.len()
            && let Some(last)=&self.last
            && Arc::strong_count(last)>2 && last.len()==self.span.len(){
            let len=self.span.len();
            let src=self.span.start();
            let mut masks=None;
            // SAFETY: the owned output is disjoint from the immutable
            // prior and title source. Success initializes the entire span.
            if unsafe{bytes.overwrite_exact(len,|dst,_|{
                masks=crate::safecopy::compare_event_raw(dst,src,last);
                masks.is_some()
            })}{
                let runs=dedup_mask_runs(&masks.unwrap(),len);
                return Some(DedupCapture{ticket:self,bytes,runs,sparse:false,compact:false});
            }
            // Failure exposes no partial bytes; existing fallback below
            // initializes its output before use.
        }
        bytes.try_reserve_exact(self.span.len().saturating_sub(bytes.len())).ok()?;
        bytes.resize(self.span.len(),0);
        #[cfg(windows)]
        if _native && let Some(last)=&self.last{
            // A prior dense event does not predict where the next
            // page differs. The adaptive leaf uses actual late/dense
            // mismatches within the current capture instead. A known
            // competing reader still needs a complete replacement.
            let full=Arc::strong_count(last)>2;
            let masks=if full{
                crate::safecopy::compare_event(&mut bytes,self.span.start(),last)
            }else{
                crate::safecopy::compare_event_sparse(&mut bytes,self.span.start(),last)
            };
            if let Some(masks)=masks{
                let runs=dedup_mask_runs(&masks,bytes.len());
                if full{return Some(DedupCapture{ticket:self,bytes,runs,sparse:false,compact:false});}
                // Changed pages are captured from the live source. Coalesced
                // gaps use immutable, exactly compared prior bytes, never a
                // second live read. The other scratch pages remain unused.
                complete_sparse_runs(&mut bytes,last,&masks,&runs);
                // Large changes or a known competing snapshot reader
                // use the original full replacement path. Reconstruct
                // the untouched gaps outside the ownership lock.
                let changed:usize=runs.iter().map(|&(a,b)|b-a).sum();
                let sparse=runs.is_empty() || (changed<bytes.len()/2 && Arc::strong_count(last)<=2);
                if !sparse{complete_sparse_snapshot(&mut bytes,last,&runs);}
                return Some(DedupCapture{ticket:self,bytes,runs,sparse,compact:false});
            }
        }
        if !read(self.span.start(),&mut bytes){return None;}
        let runs=if let Some(last)=&self.last {
            dedup_changed_runs(last,&bytes)
        }else{vec![(0,bytes.len())]};
        Some(DedupCapture{ticket:self,bytes,runs,sparse:false,compact:false})
    }
}

#[cfg(any(windows,test))]
fn append_compact_run(bytes:&mut SnapshotBytes,runs:&mut Vec<(usize,usize)>,last:&[u8],at:usize,page:&[u8])->Option<()>{
    let end=at.checked_add(page.len())?;
    if end>last.len(){return None;}
    let gap=runs.last().and_then(|r|at.checked_sub(r.1)).filter(|&n|n<=64<<10);
    let additional=page.len().checked_add(gap.unwrap_or(0))?;
    let needed=bytes.len().checked_add(additional)?;
    if needed>last.len(){return None;}
    if needed>bytes.capacity(){
        let cap=needed.next_power_of_two().min(last.len());
        bytes.try_reserve_exact(cap-bytes.len()).ok()?;
    }
    if let Some(gap)=gap{
        bytes.extend_from_slice(&last[at-gap..at]);
        runs.last_mut().unwrap().1=end;
    }else{
        runs.try_reserve(1).ok()?;
        runs.push((at,end));
    }
    bytes.extend_from_slice(page);
    Some(())
}

#[cfg(windows)]
fn compact_native_delta(src:usize,last:&[u8],mut bytes:SnapshotBytes)->Option<(SnapshotBytes,Vec<(usize,usize)>)>{
    bytes.clear();
    let mut runs=Vec::new();
    let mut group=[0u8;64<<10];
    crate::safecopy::visit_event_sparse(&mut group,src,last,|at,mut bits,group|{
        while bits!=0{
            let page=bits.trailing_zeros() as usize;
            let count=(bits>>page).trailing_ones() as usize;
            bits&=!((((1u32<<count)-1)<<page) as u16);
            let from=page*4096;
            let to=from+count*4096;
            append_compact_run(&mut bytes,&mut runs,last,at+from,&group[from..to])?;
        }
        Some(())
    })?;
    Some((bytes,runs))
}

#[cfg(any(windows,test))]
fn expand_compact_snapshot(bytes:&[u8],last:&[u8],runs:&[(usize,usize)])->Option<SnapshotBytes>{
    let mut full=SnapshotBytes::new();
    full.try_reserve_exact(last.len()).ok()?;
    let mut offset=0;
    let mut at=0;
    for &(from,to) in runs{
        full.extend_from_slice(last.get(at..from)?);
        let end=offset+(to-from);
        full.extend_from_slice(bytes.get(offset..end)?);
        offset=end;
        at=to;
    }
    full.extend_from_slice(last.get(at..)?);
    if offset!=bytes.len() || full.len()!=last.len(){return None;}
    Some(full)
}

#[cfg(any(windows,test))]
fn dedup_mask_runs(masks:&[u16],len:usize)->Vec<(usize,usize)>{
    dedup_mask_runs_counted(masks,len).0
}

#[cfg(any(windows,test))]
fn dedup_mask_runs_counted(masks:&[u16],len:usize)->(Vec<(usize,usize)>,usize){
    debug_assert_eq!(masks.len(),len.div_ceil(64<<10));
    let mut runs:Vec<(usize,usize)>=Vec::new();
    let mut changed_pages=0;
    for (block,&mask) in masks.iter().enumerate(){
        let mut bits=mask;
        while bits!=0{
            let page=bits.trailing_zeros() as usize;
            // Consume a complete contiguous changed-page run at once.
            // A dense 16-page mask requires one iteration, not sixteen.
            let count=(bits>>page).trailing_ones() as usize;
            let changed=((1u32<<count)-1)<<page;
            bits&=!(changed as u16);
            let at=(block*16+page)*4096;
            let end=(at+count*4096).min(len);
            debug_assert!(at<end);
            changed_pages+=(end-at).div_ceil(4096);
            match runs.last_mut(){
                Some(run) if at-run.1<=64<<10=>run.1=end,
                _=>runs.push((at,end)),
            }
        }
    }
    (runs,changed_pages)
}

#[cfg(any(windows,test))]
fn complete_sparse_runs(bytes:&mut[u8],last:&[u8],masks:&[u16],runs:&[(usize,usize)]){
    for &(from,to) in runs{
        for at in (from..to).step_by(4096){
            let page=at/4096;
            if masks[page/16]&(1u16<<(page%16))==0{
                let end=(at+4096).min(to);
                bytes[at..end].copy_from_slice(&last[at..end]);
            }
        }
    }
}

#[cfg(any(windows,test))]
fn complete_sparse_snapshot(bytes:&mut[u8],last:&[u8],runs:&[(usize,usize)]){
    let mut at=0;
    for &(from,to) in runs{
        bytes[at..from].copy_from_slice(&last[at..from]);
        at=to;
    }
    bytes[at..].copy_from_slice(&last[at..]);
}

// Compare larger contiguous blocks first. On the common mostly
// unchanged announcement this replaces sixteen small comparisons with
// one memcmp. Changed blocks still use exactly the reference page and
// coalescing rules; no hashes, sampled bytes or inferred equality.
fn dedup_changed_runs(last:&[u8],now:&[u8])->Vec<(usize,usize)>{
    assert_eq!(last.len(),now.len());
    let mut runs:Vec<(usize,usize)>=Vec::new();
    for block in (0..now.len()).step_by(64<<10){
        let limit=(block+(64<<10)).min(now.len());
        if last[block..limit]==now[block..limit]{continue;}
        for at in (block..limit).step_by(4096){
            let end=(at+4096).min(limit);
            if now[at..end]!=last[at..end]{
                match runs.last_mut(){
                    Some(run) if at-run.1<=64<<10=>run.1=end,
                    _=>runs.push((at,end)),
                }
            }
        }
    }
    runs
}

#[derive(Default)]
pub(crate) struct Graphics {
    // Successful XMem reservations/commits with the reference's flags.
    parts: Vec<(usize, usize)>,
    // Legacy exposure is sticky until shutdown; never replace a previously
    // handed-out GPU resource with another replica behind its consumers.
    legacy:Vec<(usize,usize)>,
    // Exact GPU-only ranges announced by the engine's frame-heap flip.
    owned: Option<Vec<(usize, usize)>>,
    epoch: u64,
    revision:u64,
    last_boundary:u64,
    boundary_stats:[u64;4],
    proof: Option<HeapProof>,
    pending: VecDeque<Capture>,
    last_sent:VecDeque<LastSent>,
    #[cfg(windows)] journal_cuts:VecDeque<JournalEntry>,
    #[cfg(windows)] journal_unavailable:VecDeque<Span>,
    // Up to two reusable allocations within the original aggregate
    // 8 MiB spare limit. Disjoint producer tickets can take separate
    // scratch without allocating/zeroing a multi-megabyte Vec each time.
    dedup_scratch:[SnapshotBytes;2],
    #[cfg(windows)]
    staging: Option<crate::host::send::EventStaging>,
    #[cfg(windows)]
    unlocked:Vec<UnlockedEvent>,
    admission_revision:u64,
    submitted_revision:u64,
    pending_bytes: usize,
    poisoned: bool,
    // Optional independent byte oracle; never allocated in normal operation.
    model: Option<Vec<u8>>,
    audit: Option<Audit>,
    pub(crate) statements: u64,
    pub(crate) announced_bytes: u64,
    pub(crate) flips: u64,
}

impl Graphics {
    pub(crate) fn enable_audit(&mut self) { self.audit.get_or_insert_with(Audit::default); }
    fn changed(&mut self) {self.revision=self.revision.checked_add(1).expect("semantic event revision exhausted");}
    pub(crate) fn revision(&self)->u64 {self.revision}
    pub(crate) fn boundary_stats(&self)->[u64;4] {self.boundary_stats}
    pub(crate) fn note_boundary(&mut self,b:Boundary) {
        if self.audit.is_none() || b.last==0 {return;}
        self.boundary_stats[0]=self.boundary_stats[0].saturating_add(1);
        if !b.exact(self.revision) {self.boundary_stats[1]=self.boundary_stats[1].saturating_add(1);}
        if b.first!=b.last {self.boundary_stats[2]=self.boundary_stats[2].saturating_add(1);}
        if b.first<self.last_boundary {self.boundary_stats[3]=self.boundary_stats[3].saturating_add(1);}
        self.last_boundary=self.last_boundary.max(b.last);
    }

    pub(crate) fn audit_stats(&self)->[u64;8] { self.audit.as_ref().map_or([0;8],|a|a.stats) }

    pub(crate) fn flip_audit_stats(&self)->[u64;8] { self.audit.as_ref().map_or([0;8],|a|a.flip_stats) }

    pub(crate) fn audit_regions(&mut self,named:&[(&'static str,usize,usize)]) {
        if let Some(a)=&mut self.audit {
            a.regions.clear();
            // The pinned title supplies at most 16 named heap/pool regions.
            // Malformed or unexpected layouts never create coverage.
            if named.len()<=32 && named.iter().all(|&(_,a,b)|a!=0 && a<b) {
                a.regions.extend_from_slice(named);
            }
        }
    }

    pub(crate) fn audit_transient(&mut self,from:usize,to:usize) {
        if let Some(a)=&mut self.audit {a.transient=(from!=0 && from<to).then_some((from,to));}
    }

    /// The frame flip runs with rendering idle in the pinned engine contract.
    /// The transient pool may have contexts still recording: exclude it here,
    /// but not at the actual submission's read audit. Keep the two scopes separate.
    pub(crate) fn audit_flip(&mut self,mut read:impl FnMut(usize,&mut[u8])->bool) {
        if self.proof.is_some() {return;}
        let Some(a)=&self.audit else{return;};
        let ranges=joined(&a.regions.iter().flat_map(|&(_,from,to)| {
            self.audit_ranges(Span::new(from,to-from).expect("validated region"))
        }).collect::<Vec<_>>());
        let skip=a.transient.into_iter().collect::<Vec<_>>();
        let audit=self.audit.as_mut().unwrap();
        // Compare known bytes only; unknown bytes are counted. The stored
        // snapshot cap bounds the bytes read at a flip.
        std::mem::swap(&mut audit.stats,&mut audit.flip_stats);
        for (from,to) in ranges {
            for (a,b) in outside_iter(from,to,&skip) {audit.compare(a,b,&mut read);}
        }
        std::mem::swap(&mut audit.stats,&mut audit.flip_stats);
    }

    // Only successful graphics reservations with known CPU ownership are sampled.
    fn audit_ranges(&self,span:Span)->Vec<(usize,usize)> {
        let Some(own)=&self.owned else {return Vec::new()};
        self.parts.iter().flat_map(|&(a,b)| {
            let a=a.max(span.start());let b=b.min(span.end());
            if a>=b {Vec::new()} else {outside(a,b,own)}
        }).collect()
    }
    pub(crate) fn audit_read(&mut self,span:Span,mut read:impl FnMut(usize,&mut[u8])->bool) {
        if self.audit.is_none() || self.proof.is_some() {return;}
        let ranges=self.audit_ranges(span);
        let audit=self.audit.as_mut().unwrap();
        for (a,b) in ranges {audit.compare(a,b,&mut read);}
    }

    pub(crate) fn reserve(&mut self, span: Span) {
        if self.covered(span) { return; }
        self.changed();
        if self.proof.as_ref().is_some_and(|p| p.span.overlaps(span)) {
            self.poisoned = true;
        }
        self.parts.push((span.start(), span.end()));
        self.parts = joined(&self.parts);
    }

    pub(crate) fn note_legacy(&mut self,span:Span)->bool {
        if let Some(proof)=&self.proof{return !proof.span.overlaps(span);}
        // The intervals are already sorted and disjoint. Only the touched
        // intervals need merging, not a sort of all prior legacy views.
        let first=self.legacy.partition_point(|&(_,end)|end<span.start());
        let last=self.legacy.partition_point(|&(start,_)|start<=span.end());
        let from=self.legacy.get(first).filter(|_|first<last).map_or(span.start(),|(start,_)|span.start().min(*start));
        let to=last.checked_sub(1).filter(|&i|i>=first).map_or(span.end(),|i|span.end().max(self.legacy[i].1));
        self.legacy.splice(first..last,std::iter::once((from,to)));
        true
    }

    // Reference heap_buffer selection, conservatively restricted to the
    // exact contiguous reservation and known, page-aligned GPU ownership.
    pub(crate) fn initial_outer(&self,span:Span)->Option<Span>{
        let (a,b)=intersection(&self.parts,span.start(),span.end())?;
        if a>span.start() || b<span.end(){return None;}
        let outer=Span::new(a,b-a)?;
        self.initial_candidate(outer).then_some(outer)
    }

    pub(crate) fn initial_candidate(&self,span:Span)->bool {
        self.proof.is_none() && !self.poisoned && span.len()<=MAX_PENDING
            && self.parts.iter().any(|&(a,b)|a==span.start() && b==span.end())
            && span.start().is_multiple_of(65536) && span.end().is_multiple_of(65536)
            && self.owned.as_ref().is_some_and(|own|Self::relative(span,own).iter().all(|&(a,b)|a.is_multiple_of(65536)&&b.is_multiple_of(65536)))
            && intersection(&self.legacy,span.start(),span.end()).is_none()
    }

    pub(crate) fn covered(&self, span: Span) -> bool {
        intersection(&self.parts,span.start(),span.end()).is_some_and(|(a,b)|a<=span.start() && span.end()<=b)
    }

    pub(crate) fn forget(&mut self, span: Span) {
        self.invalidate(span);
        // Keep only the portions whose reservation is still established.
        self.parts = self.parts.iter().flat_map(|&(a,b)| {
            outside(a,b,&[(span.start(),span.end())])
        }).collect();
    }

    pub(crate) fn invalidate(&mut self, span: Span) {
        if intersection(&self.parts,span.start(),span.end()).is_some() {
            self.changed();
            if let Some(audit)=&mut self.audit {audit.pieces.remove(span.start(),span.end());}
        }
        if self.proof.as_ref().is_some_and(|p| p.span.overlaps(span)) {
            self.poisoned = true;
        }
    }

    /// A declared GPU write in a GPU-only region cannot invalidate unrelated
    /// CPU announcements. Still poison a live semantic replica if an ordinary
    /// GPU resource rather than its own binding writes into its range.
    pub(crate) fn legacy_gpu_write(&mut self,span:Span) {
        if self.proof.as_ref().is_some_and(|p|p.span.overlaps(span)) {
            self.invalidate(span);
            return;
        }
        if self.owned.as_ref().is_some_and(|ranges|ranges.iter().any(|&(a,b)|a<=span.start() && span.end()<=b)) {
            return;
        }
        self.invalidate(span);
    }

    pub(crate) fn invalidate_all(&mut self) {
        self.changed();
        if self.proof.is_some() { self.poisoned = true; }
        self.parts.clear();
        self.owned = None;
        if let Some(audit)=&mut self.audit {audit.clear();}
    }

    pub(crate) fn cards_own(&mut self, ranges: &[(usize,usize)]) {
        if ranges.iter().any(|&(a,b)| a == 0 || a >= b) {
            self.changed();
            self.owned = None;
            if let Some(audit)=&mut self.audit {audit.clear();}
            if self.proof.is_some() { self.poisoned = true; }
            return;
        }
        let ranges = joined(ranges);
        if self.owned.as_ref()!=Some(&ranges) {
            self.changed();
            if let Some(audit)=&mut self.audit {audit.clear();}
        }
        if let Some(proof) = &self.proof {
            // A GPU->CPU handoff requires an explicit fence/readback or a
            // complete new producer write. Never silently upload stale CPU bytes.
            if proof.excluded != Self::relative(proof.span,&ranges) {
                self.poisoned = true;
            }
        }
        self.owned = Some(ranges);
    }

    fn relative(span: Span, ranges: &[(usize,usize)]) -> Vec<(usize,usize)> {
        ranges.iter().filter_map(|&(a,b)| {
            let from=a.max(span.start());
            let to=b.min(span.end());
            (from < to).then(|| (from-span.start(),to-span.start()))
        }).collect()
    }

    /// Begin once, after the caller establishes one persistent destination,
    /// the exact registered outer buffer, no competing placed/legacy replica,
    /// and initial GPU-owned bytes produced on the same ordered queue.
    /// No destination is exposed until the initial capture succeeds.
    pub(crate) fn begin(
        &mut self,span:Span,gpu_initialized:bool,diagnostic:bool,read:impl FnMut(usize,&mut[u8])->bool,
    )->Option<HeapProof>{self.begin_impl(span,gpu_initialized,diagnostic,false,read)}

    fn begin_impl(
        &mut self, span: Span, gpu_initialized: bool, diagnostic: bool, initial_full:bool,
        mut read: impl FnMut(usize,&mut [u8])->bool,
    ) -> Option<HeapProof> {
        if initial_full && !self.initial_candidate(span){return None;}
        if self.proof.is_some() || self.poisoned || !self.covered(span) { return None; }
        let excluded = Self::relative(span,self.owned.as_ref()?);
        if !gpu_initialized && !initial_full && !excluded.is_empty() { return None; }
        if span.len() > MAX_PENDING { return None; }
        let epoch=self.epoch.checked_add(1)?;
        let proof=HeapProof {span,epoch,excluded};
        if diagnostic {
            let mut model=Vec::new();
            model.try_reserve_exact(span.len()).ok()?;
            model.resize(span.len(),0);
            self.model=Some(model);
        }
        self.proof=Some(proof.clone());
        if !self.capture_impl(span,initial_full,&mut read) {
            // No binding has escaped; initial failure may retain the legacy path.
            self.proof=None;
            self.pending.clear();
            self.pending_bytes=0;
            self.model=None;
            self.poisoned=false;
            return None;
        }
        self.epoch=epoch;
        self.admission_revision=self.revision;
        Some(proof)
    }

    #[cfg(windows)]
    pub(crate) fn begin_staged(
        &mut self,span:Span,gpu_initialized:bool,diagnostic:bool,
        arena:Option<crate::host::send::EventStaging>,
        read:impl FnMut(usize,&mut[u8])->bool,
    )->Option<HeapProof> {
        if self.proof.is_some() || self.staging.is_some() {return None;}
        // Install before initial capture, under the same registry lock as
        // admission. Diagnostic models must remain independently readable.
        if !diagnostic {self.staging=arena;}
        let result=self.begin(span,gpu_initialized,diagnostic,read);
        if result.is_none() {self.staging=None;}
        result
    }

    #[cfg(windows)]
    pub(crate) fn begin_staged_full(&mut self,span:Span,arena:Option<crate::host::send::EventStaging>,read:impl FnMut(usize,&mut[u8])->bool)->Option<HeapProof>{
        if !self.initial_candidate(span) || self.staging.is_some(){return None;}
        self.staging=arena;
        let result=self.begin_impl(span,false,false,true,read);
        if result.is_none(){self.staging=None;}
        result
    }

    #[cfg(windows)]
    pub(crate) fn install_staging(&mut self,proof:&HeapProof,arena:crate::host::send::EventStaging) {
        if self.current(proof) && self.model.is_none() && self.staging.is_none() {
            self.staging=Some(arena);
        }
    }

    pub(crate) fn announced(&mut self, span: Span, mut read: impl FnMut(usize,&mut[u8])->bool) -> bool {
        self.forget_sent(span);
        if intersection(&self.parts,span.start(),span.end()).is_some() {self.changed();}
        self.statements=self.statements.saturating_add(1);
        self.announced_bytes=self.announced_bytes.saturating_add(span.len() as u64);
        if self.audit.is_some() && self.proof.is_none() {
            let ranges=self.audit_ranges(span);
            let audit=self.audit.as_mut().unwrap();
            for (a,b) in ranges {audit.capture(a,b,&mut read);}
        }
        self.capture(span,read)
    }

    fn forget_sent(&mut self,span:Span){
        self.last_sent.retain(|entry|!entry.span.overlaps(span));
        #[cfg(windows)]
        self.journal_cuts.retain(|entry|!entry.span.overlaps(span));
    }

    #[cfg(windows)]
    pub(crate) fn journal_ticket(&mut self,span:Span)->Option<JournalTicket>{
        // Retire finished ordinary captures without waiting for any
        // disjoint producer. An unfinished overlap takes the legacy wait.
        if !self.wait_unlocked(None,None) || self.unlocked.iter().any(|e|e.span.overlaps(span)){return None;}
        let proof=self.proof.as_ref()?;
        if self.poisoned || self.model.is_some() || !proof.span.contains(span) ||
            !(DEDUP_MIN..=DEDUP_MAX).contains(&span.len()) ||
            span.start()%(64<<10)!=0 || span.end()%(64<<10)!=0{return None;}
        let offset=span.start()-proof.span.start();
        if intersection(&proof.excluded,offset,offset+span.len()).is_some() ||
            self.journal_unavailable.iter().any(|s|*s==span){return None;}
        let previous=self.journal_cuts.iter().find(|e|e.span==span).copied();
        Some(JournalTicket{span,revision:self.revision,epoch:proof.epoch,previous})
    }

    #[cfg(windows)]
    pub(crate) fn publish_journal(&mut self,capture:JournalCapture,
        arena:Option<crate::host::send::EventStaging>,mut read:impl FnMut(usize,&mut[u8])->bool)
        ->Option<Option<crate::host::send::DeferredEventCopy>>{
        let JournalCapture{ticket,runs,cut,cooldown,full_streak,unavailable}=capture;
        let span=ticket.span;
        if self.poisoned || !self.proof.as_ref().is_some_and(|p|p.epoch==ticket.epoch){return None;}
        if let Some(previous)=ticket.previous{
            if !self.journal_cuts.iter().any(|e|*e==previous){return None;}
        }else if self.revision!=ticket.revision{return None;}
        let owed=if let Some(runs)=runs{
            self.forget_sent(span);
            self.changed();
            self.statements=self.statements.saturating_add(1);
            self.announced_bytes=self.announced_bytes.saturating_add(span.len() as u64);
            for (from,to) in runs{
                let piece=Span::new(span.start().checked_add(from)?,to-from)?;
                if !self.capture(piece,&mut read){return Some(None);}
                #[cfg(test)]
                JOURNAL_CAPTURED_BYTES.fetch_add((to-from) as u64,std::sync::atomic::Ordering::Relaxed);
            }
            None
        }else{
            // The same ordinary unlocked copy and fallback, not a second
            // write-back snapshot. Its readiness still protects the cut.
            let owed=self.announced_staged(span,arena,&mut read);
            #[cfg(test)]
            JOURNAL_FULL_BYTES.fetch_add(span.len() as u64,std::sync::atomic::Ordering::Relaxed);
            owed
        };
        if !self.poisoned{
            if unavailable{
                if self.journal_unavailable.len()>=DEDUP_ENTRIES{self.journal_unavailable.pop_front();}
                self.journal_unavailable.push_back(span);
            }else{
                if self.journal_cuts.len()>=DEDUP_ENTRIES{self.journal_cuts.pop_front();}
                self.journal_cuts.push_back(JournalEntry{span,revision:self.revision,cut,cooldown,full_streak});
            }
        }
        Some(owed)
    }

    fn take_dedup_scratch(&mut self,len:usize)->SnapshotBytes{
        let [a,b]=self.dedup_scratch.each_ref().map(SnapshotBytes::capacity);
        let index=match (a>=len,b>=len){
            (true,true)=>usize::from(b<a),
            (true,false)=>0,
            (false,true)=>1,
            (false,false)=>usize::from(b>a),
        };
        std::mem::take(&mut self.dedup_scratch[index])
    }

    fn recycle_dedup_scratch(&mut self,bytes:SnapshotBytes){
        // The existing CPU spare pool never keeps GPU-visible mappings.
        #[cfg(windows)]
        if bytes.is_mapped(){return;}
        let size=bytes.capacity();
        if size==0 || size>DEDUP_MAX{return;}
        let [a,b]=self.dedup_scratch.each_ref().map(SnapshotBytes::capacity);
        let small=usize::from(b<a);
        let other=self.dedup_scratch[1-small].capacity();
        if other+size<=DEDUP_MAX{
            if size>=self.dedup_scratch[small].capacity(){
                self.dedup_scratch[small]=bytes;
            }
        }else if size>other{
            // Keep the larger single buffer rather than exceed the
            // original total spare capacity.
            self.dedup_scratch=[bytes,SnapshotBytes::new()];
        }
        debug_assert!(self.dedup_scratch.iter().map(SnapshotBytes::capacity).sum::<usize>()<=DEDUP_MAX);
    }

    pub(crate) fn dedup_ticket(&mut self,span:Span)->Option<DedupTicket>{
        let proof=self.proof.as_ref()?;
        if self.poisoned || self.model.is_some() || !proof.span.contains(span) ||
            !(DEDUP_MIN..=DEDUP_MAX).contains(&span.len()){return None;}
        let at=span.start()-proof.span.start();
        if intersection(&proof.excluded,at,at+span.len()).is_some(){return None;}
        #[cfg(windows)]
        if !self.unlocked.is_empty(){return None;}
        let entry=self.last_sent.iter().find(|entry|entry.span==span);
        // An empty marker is never a readable prior snapshot. Overlapping
        // producers take the ordinary path and invalidate that marker.
        if entry.is_some_and(|entry|entry.bytes.is_empty()){return None;}
        let last=entry.map(|entry|entry.bytes.clone());
        let cached_revision=entry.map(|entry|entry.revision);
        #[cfg(windows)]
        let watch_cut=entry.map_or(Some(0),|entry|entry.watch_cut);
        #[cfg(windows)]
        let watch_dense_streak=entry.map_or(0,|entry|entry.watch_dense_streak);
        let epoch=proof.epoch;
        let scratch=self.take_dedup_scratch(span.len());
        Some(DedupTicket{span,revision:self.revision,epoch,last,cached_revision,scratch,detached:false,
            #[cfg(windows)] mapped_candidate:self.staging.is_some(),
            #[cfg(windows)] watch_cut,
            #[cfg(windows)] watch_dense_streak})
    }

    #[cfg(any(windows,test))]
    fn detach_dedup_ticket(&mut self,mut ticket:DedupTicket)->DedupTicket{
        // The only two references must be the current registry entry
        // and this ticket. Earlier cuts and concurrent readers prevent
        // detachment. Keep an exact Arc identity marker at the same revision.
        let Some(last)=ticket.last.take()else{return ticket;};
        if Arc::strong_count(&last)!=2{
            ticket.last=Some(last);
            return ticket;
        }
        #[cfg(windows)]
        if !last.writable(){
            // A GPU source lease can outlive the snapshot's CPU Arc.
            // Never mutate it until the real consumer fence retires it.
            ticket.last=Some(last);
            return ticket;
        }
        let entry=self.last_sent.iter_mut().find(|entry|entry.span==ticket.span
            && Some(entry.revision)==ticket.cached_revision && Arc::ptr_eq(&entry.bytes,&last))
            .expect("current dedup ticket");
        let marker=Arc::new(SnapshotBytes::new());
        entry.bytes=marker.clone();
        let bytes=Arc::try_unwrap(last).expect("exclusive detached cache");
        ticket.last=Some(marker);
        let scratch=std::mem::replace(&mut ticket.scratch,bytes);
        self.recycle_dedup_scratch(scratch);
        ticket.detached=true;
        ticket
    }

    #[cfg(windows)]
    pub(crate) fn dedup_native_ticket(&mut self,span:Span,inplace_supported:bool)->Option<DedupTicket>{
        let ticket=self.dedup_ticket(span)?;
        if inplace_supported && span.len()%4096==0{
            Some(self.detach_dedup_ticket(ticket))
        }else{Some(ticket)}
    }

    // An existing exact snapshot is also the proof that no overlapping
    // producer intervened. Every overlapping announcement removes or
    // advances that entry, including unchanged announcements. First
    // captures have no such proof and retain the original global check.
    fn dedup_current(&self,ticket:&DedupTicket)->bool{
        if self.poisoned || !self.proof.as_ref().is_some_and(|p|p.epoch==ticket.epoch){return false;}
        if let Some(revision)=ticket.cached_revision{
            self.last_sent.iter().any(|entry|entry.span==ticket.span && entry.revision==revision &&
                ticket.last.as_ref().is_some_and(|last|Arc::ptr_eq(last,&entry.bytes)))
        }else{self.revision==ticket.revision}
    }

    // Called with the registry locked: no new ticket can acquire a
    // reference between this check and publication. Only defer a still
    // current, nonempty sparse capture; stale captures take the existing
    // revision rejection path without further reconstruction.
    #[cfg(any(windows,test))]
    pub(crate) fn dedup_requires_full(&self,capture:&DedupCapture)->bool{
        capture.sparse && !capture.runs.is_empty()
            && capture.ticket.last.as_ref().is_some_and(|last|Arc::strong_count(last)>2)
            && self.dedup_current(&capture.ticket)
    }

    // Commit at the normal announcement boundary only if the exact prior
    // generation remains current. Never replace or merge older revisions:
    // a queued historical consumer still owns its immutable payload.
    pub(crate) fn publish_dedup(&mut self,capture:DedupCapture)->bool{
        let DedupCapture{ticket,bytes,runs,sparse,compact}=capture;
        let Some(proof)=self.proof.as_ref()else{return false;};
        if !self.dedup_current(&ticket){return false;}
        #[cfg(windows)]
        if !self.unlocked.is_empty(){return false;}
        let base=proof.span.start();
        let total:usize=runs.iter().map(|&(a,b)|b-a).sum();
        #[cfg(windows)]
        let watch_dense_streak=if ticket.watch_cut.is_some() && ticket.detached{
            ticket.watch_dense_streak
        }else{0};
        debug_assert!(!compact || (sparse && total==bytes.len()));
        // Only a fully materialized, dense, single-run capture is shared.
        // Sparse deltas retain their compact staged/CPU payload path.
        #[cfg(windows)]
        let direct=!compact && !sparse && runs.len()==1 && total>=bytes.len()/2
            && bytes.is_mapped() && bytes.capacity()<=DEDUP_MAX;
        #[cfg(not(windows))]
        let direct=false;
        let share=!direct && ticket.last.is_some() && !sparse && runs.len()==1 && total>=bytes.len()/2
            && bytes.capacity()<=DEDUP_MAX;
        // A mapped source retains its whole allocation just like a
        // shared CPU snapshot. Charge the real capacity on partial drains.
        let retained=if direct || share{bytes.capacity()}else{total};
        if self.pending_bytes.checked_add(retained).is_none_or(|v|v>MAX_PENDING) ||
            self.pending.len().checked_add(runs.len()).is_none_or(|v|v>MAX_EVENTS) ||
            self.pending.try_reserve(runs.len()).is_err(){return false;}
        self.changed();
        self.statements=self.statements.saturating_add(1);
        self.announced_bytes=self.announced_bytes.saturating_add(ticket.span.len() as u64);
        // An identical announcement needs a new revision but not a new
        // cache entry, reference-count allocation or staging reservation.
        if runs.is_empty(){
            debug_assert!(ticket.last.is_some());
            if let Some(entry)=self.last_sent.iter_mut().find(|entry|entry.span==ticket.span){
                entry.revision=self.revision;
                #[cfg(windows)]
                {entry.watch_cut=ticket.watch_cut;entry.watch_dense_streak=watch_dense_streak;}
                if ticket.detached{
                    entry.bytes=Arc::new(bytes);
                    return true;
                }
            }
            self.recycle_dedup_scratch(bytes);
            return true;
        }
        self.forget_sent(ticket.span);
        if share{
            let (from,to)=runs[0];
            let snapshot=Arc::new(bytes);
            self.pending.push_back(Capture{revision:self.revision,initial_full:false,
                offset:ticket.span.start()-base+from,
                payload:Payload::Shared{bytes:snapshot.clone(),from,to,#[cfg(windows)] reserved:None}});
            self.pending_bytes+=retained;
            if self.last_sent.len()>=DEDUP_ENTRIES{self.last_sent.pop_front();}
            self.last_sent.push_back(LastSent{span:ticket.span,bytes:snapshot,revision:self.revision,#[cfg(windows)] watch_cut:ticket.watch_cut,#[cfg(windows)] watch_dense_streak});
            if let Some(old)=ticket.last.and_then(|last|Arc::try_unwrap(last).ok()){
                self.recycle_dedup_scratch(old);
            }
            // Final-range overlay stages only bytes actually consumed.
            // Earlier revisions retain their Arc and cannot be mutated.
            return true;
        }
        #[cfg(windows)]
        if !direct && self.pending.is_empty(){
            if let Some(arena)=&mut self.staging{arena.rewind_if_idle();}
        }
        let mut compact_at=0;
        for &(from,to) in &runs{
            let payload_bytes=if compact{
                let end=compact_at+(to-from);
                let slice=&bytes[compact_at..end];
                compact_at=end;
                slice
            }else{&bytes[from..to]};
            #[cfg(windows)]
            let staged=if direct{
                let source=bytes.mapped_source(from,to).expect("validated cached snapshot slice");
                #[cfg(test)]
                crate::host::send::CACHED_SNAPSHOT_BYTES.fetch_add((to-from) as u64,std::sync::atomic::Ordering::Relaxed);
                Some(source)
            }else{self.staging.as_mut().and_then(|arena|arena.capture_snapshot(payload_bytes))};
            // Charge the exact retained payload, not the entire snapshot.
            let cpu=||{
                let mut payload=CaptureBytes::new(to-from)?;
                payload.as_mut_slice().copy_from_slice(payload_bytes);
                Some(Payload::Cpu(payload))
            };
            #[cfg(windows)]
            let payload=staged.map(Payload::Staged).or_else(cpu);
            #[cfg(not(windows))]
            let payload=cpu();
            let Some(payload)=payload else{self.poisoned=true;return true;};
            self.pending.push_back(Capture{revision:self.revision,initial_full:false,
                offset:ticket.span.start()-base+from,payload});
        }
        self.pending_bytes+=retained;
        if self.last_sent.len()>=DEDUP_ENTRIES{self.last_sent.pop_front();}
        if sparse{
            // The old entry was removed above. Reuse its allocation only
            // when exclusively owned; Arc::make_mut preserves concurrent
            // tickets' immutable snapshots if another reader is alive.
            let mut last=ticket.last.expect("sparse capture requires prior snapshot");
            let updated=Arc::make_mut(&mut last);
            let mut compact_at=0;
            for &(from,to) in &runs{
                let payload_bytes=if compact{
                    let end=compact_at+(to-from);
                    let slice=&bytes[compact_at..end];
                    compact_at=end;
                    slice
                }else{&bytes[from..to]};
                updated[from..to].copy_from_slice(payload_bytes);
            }
            self.last_sent.push_back(LastSent{span:ticket.span,bytes:last,revision:self.revision,#[cfg(windows)] watch_cut:ticket.watch_cut,#[cfg(windows)] watch_dense_streak});
            self.recycle_dedup_scratch(bytes);
            return true;
        }
        self.last_sent.push_back(LastSent{span:ticket.span,bytes:Arc::new(bytes),revision:self.revision,#[cfg(windows)] watch_cut:ticket.watch_cut,#[cfg(windows)] watch_dense_streak});
        // Earlier captures own only their exact changed bytes, never this
        // cache allocation. A competing ticket may still own the old
        // snapshot; in that case do not reuse it.
        if let Some(old)=ticket.last.and_then(|last|Arc::try_unwrap(last).ok()){
            self.recycle_dedup_scratch(old);
        }
        true
    }

    // LARP #1309: a waiter holds the registry lock, so a new reservation
    // cannot cross its boundary. Completion itself never takes that lock.
    // Wait only for overlapping announcements or revisions the consumer
    // actually drains; a later disjoint producer cannot delay an old cut.
    #[cfg(windows)]
    fn wait_unlocked(&mut self,span:Option<Span>,through:Option<u64>)->bool {
        if self.unlocked.is_empty(){return !self.poisoned;}
        let mut ok=true;
        self.unlocked.retain(|event|{
            let wait=span.is_some_and(|s|s.overlaps(event.span)) ||
                through.is_some_and(|r|event.revision<=r);
            #[cfg(test)]
            if wait && event.ready.get().is_none(){
                UNLOCKED_WAIT_STARTED.fetch_add(1,std::sync::atomic::Ordering::Release);
            }
            let ready=if wait{Some(*event.ready.wait())}else{event.ready.get().copied()};
            match ready {
                Some(done)=>{ok &= done;false},
                None=>true,
            }
        });
        if !ok{self.poisoned=true;}
        !self.poisoned
    }

    // Large, completely CPU-owned spans may copy into their reserved WC
    // range with the registry unlocked. Initial, small, clipped, diagnostic,
    // or capacity-limited captures keep the original synchronous path.
    // The title producer must keep its announced bytes stable until this
    // callback returns, as for the original event-time capture.
    #[cfg(windows)]
    fn reserve_unlocked(&mut self,span:Span,dedicated:Option<&mut crate::host::send::EventStaging>)
        ->Option<crate::host::send::DeferredEventCopy>{
        let proof=self.proof.as_ref()?;
        let n=span.len();
        if self.poisoned || self.model.is_some() || n<MIN_UNLOCKED || !proof.span.contains(span){
            return None;
        }
        let offset=span.start()-proof.span.start();
        if intersection(&proof.excluded,offset,offset+n).is_some() ||
            self.pending_bytes.checked_add(n).is_none_or(|v|v>MAX_PENDING) ||
            self.pending.len()>=MAX_EVENTS || self.pending.try_reserve(1).is_err() ||
            self.unlocked.try_reserve(1).is_err(){return None;}
        let idle=self.pending.is_empty();
        let arena=dedicated.or(self.staging.as_mut())?;
        if idle{arena.rewind_if_idle();}
        let (staged,copy)=arena.reserve_deferred(span.start(),n)?;
        self.forget_sent(span);
        // Fix the original event revision before exposing the unfinished
        // copy. Later overlapping events cannot overtake its capture.
        self.changed();
        self.statements=self.statements.saturating_add(1);
        self.announced_bytes=self.announced_bytes.saturating_add(n as u64);
        self.pending.push_back(Capture{revision:self.revision,initial_full:false,offset,
            payload:Payload::Staged(staged)});
        self.pending_bytes+=n;
        self.unlocked.push(UnlockedEvent{span,revision:self.revision,ready:copy.completion()});
        Some(copy)
    }

    #[cfg(windows)]
    pub(crate) fn announced_staged(&mut self,span:Span,mut arena:Option<crate::host::send::EventStaging>,read:impl FnMut(usize,&mut[u8])->bool)
        ->Option<crate::host::send::DeferredEventCopy>{
        if span.len()>=MIN_UNLOCKED{
            if !self.wait_unlocked(Some(span),None){return None;}
            if let Some(copy)=self.reserve_unlocked(span,arena.as_mut()){return Some(copy);}
        }
        // Small events go directly to the original capture path, which
        // checks conflicting unfinished copies once, not twice.
        // A dedicated upload was made with the registry unlocked. Recheck
        // current admission, then capture at this announcement boundary.
        if self.proof.is_none() || self.model.is_some() || arena.is_none(){
            self.announced(span,read);
            return None;
        }
        let regular=std::mem::replace(&mut self.staging,arena);
        self.announced(span,read);
        self.staging=regular;
        None
    }

    fn capture(&mut self,span:Span,read:impl FnMut(usize,&mut[u8])->bool)->bool{self.capture_impl(span,false,read)}

    fn capture_impl(&mut self, span: Span, initial_full:bool, mut read: impl FnMut(usize,&mut[u8])->bool) -> bool {
        if self.poisoned { return false; }
        #[cfg(windows)]
        if !self.wait_unlocked(Some(span),None){return false;}
        let Some(proof)=&self.proof else { return true; };
        let base=proof.span.start();
        let from=span.start().max(base);
        let to=span.end().min(proof.span.end());
        if from>=to { return true; }
        // One exclusivity check per newly opened capture batch, rather
        // than each individual event. Multiple in-flight revisions keep
        // their exact bytes while already retired batches reuse hot space.
        #[cfg(windows)]
        if self.pending.is_empty() {
            if let Some(arena)=&mut self.staging {arena.rewind_if_idle();}
        }
        let excluded=if initial_full {&[][..]}else{proof.excluded.as_slice()};
        for (a,b) in outside_iter(from-base,to-base,excluded) {
            let n=b-a;
            if self.pending_bytes.checked_add(n).is_none_or(|v| v>MAX_PENDING)
                || self.pending.len()>=MAX_EVENTS {
                self.poisoned=true;
                return false;
            }
            if self.pending.try_reserve(1).is_err() {
                self.poisoned=true;
                return false;
            }
            #[cfg(windows)]
            if let Some(arena)=&mut self.staging {
                match arena.capture(base+a,n) {
                    Ok(Some(staged))=>{
                        self.pending.push_back(Capture{revision:self.revision,initial_full,offset:a,
                            payload:Payload::Staged(staged)});
                        self.pending_bytes+=n;
                        continue;
                    }
                    Ok(None)=>{},
                    Err(())=>{self.poisoned=true;return false;}
                }
            }
            let Some(mut bytes)=CaptureBytes::new(n) else {
                self.poisoned=true;
                return false;
            };
            // Capture now, under the announcement lock; never store a live
            // title pointer or call host GPU allocation while holding it.
            if !read(base+a,bytes.as_mut_slice()) {
                self.poisoned=true;
                return false;
            }
            if let Some(model)=&mut self.model {
                model[a..b].copy_from_slice(&bytes);
            }
            self.pending.push_back(Capture {revision:self.revision,initial_full,offset:a,payload:Payload::Cpu(bytes)});
            self.pending_bytes+=n;
        }
        true
    }

    pub(crate) fn published_epoch(&self) -> u64 {
        if self.poisoned { 0 } else { self.proof.as_ref().map_or(0, |p| p.epoch) }
    }

    // A nonzero cut is safe to publish only after the actual drain
    // validated ownership and waited for every pending producer.
    pub(crate) fn clean_cut(&self)->u64 {
        if self.published_epoch()==0 || self.submitted_revision!=self.revision
            || !self.pending.is_empty(){return 0;}
        #[cfg(windows)]
        if !self.unlocked.is_empty(){return 0;}
        self.submitted_revision
    }

    pub(crate) fn current(&self, proof: &HeapProof) -> bool {
        !self.poisoned && self.proof.as_ref()==Some(proof)
    }

    pub(crate) fn take(&mut self, proof: &HeapProof) -> Result<Captured,()> {
        self.take_at(proof,None)
    }

    pub(crate) fn take_at(&mut self,proof:&HeapProof,boundary:Option<Boundary>)->Result<Captured,()> {
        Ok(self.take_upload_at(proof,boundary)?.unwrap_or_else(||Captured{proof:proof.clone(),writes:Vec::new(),#[cfg(windows)] replenish:false,#[cfg(windows)] reserved:(0,0)}))
    }

    pub(crate) fn take_upload_at(&mut self,proof:&HeapProof,boundary:Option<Boundary>)->Result<Option<Captured>,()> {
        if !self.current(proof) {return Err(());}
        let target=match boundary {
            None=>self.revision,
            Some(b) if b.exact(b.last)=>b.last,
            Some(_)=>return Err(()),
        };
        // One persistent replica: advancing in queue order is safe, but
        // rewinding after a newer consumer would require an explicit inverse
        // snapshot. Keep later immutable bytes pending, never read title again.
        if target<self.admission_revision || target<self.submitted_revision || target>self.revision {
            return Err(());
        }
        // A consumer cannot detach a partially written staging slice.
        #[cfg(windows)]
        if !self.wait_unlocked(None,Some(target)){return Err(());}
        // A clean submission does not allocate or clone ownership exclusions.
        if self.pending.front().is_none_or(|w|w.revision>target) {
            self.submitted_revision=target;
            return Ok(None);
        }
        // larp-amd HeapFeed::take_for_send (GPL-3.0-or-later): detach
        // the complete queued allocation instead of allocating another
        // vector and moving each capture under the producer mutex.
        // VecDeque -> Vec reuses the allocation, including wrapped queues.
        // Historical cuts still keep later immutable captures in place.
        let mut writes=if self.pending.back().is_some_and(|w|w.revision<=target){
            self.pending_bytes=0;
            Vec::from(std::mem::take(&mut self.pending))
        }else{
            let count=self.pending.partition_point(|w|w.revision<=target);
            let mut writes=Vec::new();
            writes.try_reserve_exact(count).map_err(|_|())?;
            for _ in 0..count {
                let w=self.pending.pop_front().expect("counted capture");
                self.pending_bytes-=w.retained_bytes();
                writes.push(w);
            }
            writes
        };
        self.submitted_revision=target;
        #[cfg(windows)]
        let mut reserved=(0usize,0usize);
        #[cfg(windows)]
        let replenish={
            // Dense shared snapshots only need a staging slice if they
            // survived the drain. For disjoint ordered writes reserve
            // from the existing arena; actual copies occur outside the
            // registry lock. Overlapping/unordered writes keep the
            // original final-range overlay path, avoiding stale uploads.
            if writes.iter().any(|w|matches!(&w.payload,Payload::Shared{..})){
                let mut end=0;
                let ordered=writes.iter().all(|w|{
                    if w.offset<end{return false;}
                    let Some(next)=w.offset.checked_add(w.len())else{return false;};
                    end=next;
                    true
                });
                if ordered{
                    if let Some(arena)=&mut self.staging{
                        if self.pending.is_empty(){arena.rewind_if_idle();}
                        for w in &mut writes{
                            let bytes=w.reserve_shared_snapshot(arena);
                            if bytes!=0{reserved.0+=1;reserved.1+=bytes;}
                        }
                    }
                }
            }
            // Keep the append-only arena across consumers. Only capacity
            // exhaustion rotates it; older versions/flight references
            // prevent reuse until the real fence has completed.
            if self.staging.as_ref().is_some_and(|arena|arena.exhausted()) {
                self.staging=None;
            }
            self.model.is_none() && self.staging.is_none()
        };
        Ok(Some(Captured {proof:proof.clone(),writes,#[cfg(windows)] replenish,#[cfg(windows)] reserved}))
    }

    /// Independent diagnostic comparison, not a production refresh path.
    /// Compare live bytes against the announcement model, ignoring only the
    /// exact GPU-owned bytes. A missed or late write poisons the proof.
    pub(crate) fn check(&mut self, span: Span, mut read: impl FnMut(usize,&mut[u8])->bool) -> bool {
        let Some(model)=&self.model else { return !self.poisoned; };
        let Some(proof)=&self.proof else { return false; };
        if !proof.span.contains(span) { return false; }
        let at=span.start()-proof.span.start();
        let mut scratch=[0u8;4096];
        // Never allocate a full heap-sized temporary for a diagnostic read.
        // The same CPU-only clipping applies to every independent chunk.
        for (a,b) in outside_iter(at,at+span.len(),&proof.excluded) {
            for from in (a..b).step_by(scratch.len()) {
                let n=(b-from).min(scratch.len());
                if !read(proof.span.start()+from,&mut scratch[..n])
                    || scratch[..n]!=model[from..from+n] {
                    self.poisoned=true;
                    return false;
                }
            }
        }
        !self.poisoned
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(a:usize,n:usize)->Span { Span::new(a,n).unwrap() }
    fn fixture()->Graphics {
        let mut g=Graphics::default();
        g.reserve(s(100,50));g.reserve(s(150,50));
        g.cards_own(&[(130,140)]);
        g
    }

    #[test]
    fn journal_runs_do_not_copy_clean_gaps(){
        assert_eq!(journal_runs(&[0x8001,0x0001],128<<10),Some(vec![(0,4096),(15*4096,17*4096)]));
        assert_eq!(journal_runs(&[0,0],128<<10),Some(vec![]));
        assert_eq!(journal_runs(&[0xffff,0xffff],128<<10),Some(vec![(0,128<<10)]));
        assert!(journal_runs(&[0x5555;16],1<<20).is_none());
        assert!(journal_runs(&[1],1<<20).is_none());
        println!("DR15_JOURNAL_RUNS_EXACT gaps=1 contiguous=1 bounded=1");
    }

    #[cfg(windows)]
    #[test]
    #[ignore="requires isolated Windows write-watch journal"]
    fn dr15_journal_only_history_exact(){
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,MEM_RESERVE,MEM_COMMIT,MEM_RELEASE,PAGE_READWRITE};
        let n=1<<20;
        let base=unsafe{VirtualAlloc(std::ptr::null(),n,MEM_RESERVE|MEM_COMMIT|0x20_0000,PAGE_READWRITE)} as usize;
        assert_ne!(base,0);
        let live=unsafe{std::slice::from_raw_parts_mut(base as *mut u8,n)};
        live.fill(0x31);
        let span=s(base,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.copy_from_slice(live);true}).unwrap();
        g.take(&proof).unwrap();
        let initial=g.journal_ticket(span).unwrap().capture();
        assert!(initial.full());
        assert!(g.publish_journal(initial,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        assert_eq!(g.take(&proof).unwrap().writes.iter().map(Capture::len).sum::<usize>(),n);
        // Same-value stores remain dirty and are safe conservative writes.
        unsafe{live.as_mut_ptr().add(17).write_volatile(0x31);}
        let cut=g.journal_ticket(span).unwrap().capture();
        assert_eq!(cut.runs.as_deref(),Some(&[(0,4096)][..]));
        // A later dirty clean-gap page must not be copied by this cut.
        live[2*4096+17]=0x92;
        assert!(g.publish_journal(cut,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        let first=g.take(&proof).unwrap();
        assert_eq!(first.writes.len(),1);
        assert_eq!(first.writes[0].offset,0);
        assert_eq!(first.writes[0].len(),4096);
        let next=g.journal_ticket(span).unwrap().capture();
        assert_eq!(next.runs.as_deref(),Some(&[(2*4096,3*4096)][..]));
        assert!(g.publish_journal(next,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        let second=g.take(&proof).unwrap();
        assert_eq!(second.writes[0].offset,2*4096);
        assert_eq!(second.writes[0].cpu_bytes().unwrap()[17],0x92);
        // Overlap invalidates the historical proof; stale tickets cannot
        // publish even if the kernel had returned a successful cut.
        let stale=g.journal_ticket(span).unwrap().capture();
        assert!(g.announced(s(base+64,1),|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}));
        assert!(g.publish_journal(stale,None,|_,_|panic!("stale read")).is_none());
        g.take(&proof).unwrap();
        live.fill(0x77);
        let cold=g.journal_ticket(span).unwrap().capture();
        assert!(cold.full());
        assert!(g.publish_journal(cold,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        g.take(&proof).unwrap();
        live.fill(0x66);
        let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed);
        let declines=crate::watch::SEMANTIC_EVENT_DENSE_DECLINES.load(std::sync::atomic::Ordering::Relaxed);
        let first_full=g.journal_ticket(span).unwrap().capture();
        assert!(first_full.full());assert_eq!(first_full.cooldown,8);assert_eq!(first_full.cut,0);
        assert_eq!(crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed),asks);
        assert_eq!(crate::watch::SEMANTIC_EVENT_DENSE_DECLINES.load(std::sync::atomic::Ordering::Relaxed),declines+1);
        // Full dirty bits must still exist after the non-reset preview.
        let mut pages=vec![0usize;n/4096];let mut count=pages.len();let mut granularity=0u32;
        assert_eq!(unsafe{windows_sys::Win32::System::Memory::GetWriteWatch(0,base as *const _,n,pages.as_mut_ptr().cast(),&mut count,&mut granularity)},0);
        assert_eq!(count,n/4096);
        assert!(g.publish_journal(first_full,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        assert_eq!(g.take(&proof).unwrap().writes.iter().map(Capture::len).sum::<usize>(),n);
        for i in 0..8{
            live[17]=i;
            let fallback=g.journal_ticket(span).unwrap().capture();
            assert!(fallback.full());assert_eq!(fallback.cooldown,7-i);
            assert!(g.publish_journal(fallback,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
            g.take(&proof).unwrap();
        }
        let rearm=g.journal_ticket(span).unwrap().capture();
        assert!(rearm.full());assert_eq!(rearm.cooldown,0);
        assert!(g.publish_journal(rearm,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        g.take(&proof).unwrap();
        live[4096+19]=0x91;
        let sparse=g.journal_ticket(span).unwrap().capture();
        assert_eq!(sparse.runs.as_deref(),Some(&[(4096,8192)][..]));
        assert!(g.publish_journal(sparse,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        g.take(&proof).unwrap();
        live[..n/2].fill(0x55);
        let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed);
        let half=g.journal_ticket(span).unwrap().capture();
        assert!(half.full());assert_eq!(half.cooldown,8);assert_eq!(half.cut,0);
        assert_eq!(crate::watch::SEMANTIC_EVENT_ASKS.load(std::sync::atomic::Ordering::Relaxed),asks);
        assert!(g.publish_journal(half,None,|at,b|{b.copy_from_slice(&live[at-base..at-base+b.len()]);true}).is_some());
        assert_eq!(g.take(&proof).unwrap().writes.iter().map(Capture::len).sum::<usize>(),n);
        drop(g);
        assert_ne!(unsafe{VirtualFree(base as *mut _,0,MEM_RELEASE)},0);
        let untracked=unsafe{VirtualAlloc(std::ptr::null(),n,MEM_RESERVE|MEM_COMMIT,PAGE_READWRITE)} as usize;
        assert_ne!(untracked,0);
        let plain=s(untracked,n);
        let mut fallback=Graphics::default();fallback.reserve(plain);fallback.cards_own(&[]);
        let proof=fallback.begin(plain,false,false,|_,b|{b.fill(0);true}).unwrap();
        fallback.take(&proof).unwrap();
        let unknown=fallback.journal_ticket(plain).unwrap().capture();
        assert!(unknown.unavailable && unknown.full());
        assert!(fallback.publish_journal(unknown,None,|_,b|{b.fill(0);true}).is_some());
        assert!(fallback.journal_ticket(plain).is_none());
        assert_eq!(fallback.take(&proof).unwrap().writes.iter().map(Capture::len).sum::<usize>(),n);
        drop(fallback);
        assert_ne!(unsafe{VirtualFree(untracked as *mut _,0,MEM_RELEASE)},0);
        println!("DR15_JOURNAL_HISTORY_EXACT same_value=1 late=1 stale=1 cooldown=8 rearmed=1 untracked=1 dense_no_reset=1 half_no_reset=1");
    }

    #[test]
    fn hierarchical_dedup_matches_reference_page_runs(){
        let old=vec![0x31u8;(1<<20)+37];
        for pattern in 0..64usize{
            let mut now=old.clone();
            for page in 0..now.len().div_ceil(4096){
                if pattern==63 || (pattern!=0 && (page*17+pattern*23)%67<pattern){
                    now[page*4096]=0x71;
                }
            }
            let mut expected:Vec<(usize,usize)>=Vec::new();
            for at in (0..now.len()).step_by(4096){
                let end=(at+4096).min(now.len());
                if old[at..end]!=now[at..end]{
                    if let Some(run)=expected.last_mut().filter(|run|at-run.1<=64<<10){
                        run.1=end;
                    }else{expected.push((at,end));}
                }
            }
            assert_eq!(dedup_changed_runs(&old,&now),expected,"pattern {pattern}");
            #[cfg(windows)]
            {
                let mut masks=vec![0u16;now.len().div_ceil(64<<10)];
                for page in 0..now.len().div_ceil(4096){
                    let at=page*4096;
                    let end=(at+4096).min(now.len());
                    if old[at..end]!=now[at..end]{masks[page/16]|=1u16<<(page%16);}
                }
                assert_eq!(dedup_mask_runs(&masks,now.len()),expected,"fused mask pattern {pattern}");
            }
        }
    }

    #[test]
    fn late_dedup_reader_defers_full_reconstruction(){
        let n=DEDUP_MIN;
        let span=s(100,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let mut live=vec![7u8;n];
        let first=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(g.publish_dedup(first));
        let old_cut=Boundary::at(g.revision());
        let mut ticket=g.dedup_ticket(span).unwrap();
        let mut bytes=std::mem::take(&mut ticket.scratch);
        bytes.resize(n,0xCC);
        live[4097]=9;
        bytes[4096..8192].copy_from_slice(&live[4096..8192]);
        let capture=DedupCapture{ticket,bytes,runs:vec![(4096,8192)],sparse:true,compact:false};
        assert!(!g.dedup_requires_full(&capture));
        // A ticket arrives after capture chose the sparse route.
        let observer=g.dedup_ticket(span).unwrap();
        assert!(g.dedup_requires_full(&capture));
        let capture=capture.into_full().unwrap();
        assert_eq!(capture.bytes.as_slice(),live.as_slice());
        assert!(!g.dedup_requires_full(&capture));
        assert!(g.publish_dedup(capture));
        assert_eq!(g.last_sent.front().unwrap().bytes.as_slice(),live);
        assert!(observer.last.as_ref().unwrap().iter().all(|&b|b==7));
        let old=g.take_at(&proof,Some(old_cut)).unwrap();
        assert!(old.writes[0].cpu_bytes().unwrap().iter().all(|&b|b==7));
        let delta=g.take(&proof).unwrap();
        assert_eq!(delta.writes.len(),1);
        assert_eq!(delta.writes[0].offset,4096);
        assert_eq!(delta.writes[0].cpu_bytes().unwrap(),&live[4096..8192]);
        // A capture from the older revision must still be rejected.
        let stale=observer.capture(|_,b|{b.fill(7);true}).unwrap();
        assert!(!g.publish_dedup(stale));
    }

    #[test]
    fn sparse_dedup_reuses_snapshot_and_preserves_concurrent_reader(){
        let n=DEDUP_MIN;
        let span=s(100,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let mut live=vec![7u8;n];
        let first=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(g.publish_dedup(first));
        let old_cut=Boundary::at(g.revision());
        let observer=g.dedup_ticket(span).unwrap();
        let mut ticket=g.dedup_ticket(span).unwrap();
        let mut bytes=std::mem::take(&mut ticket.scratch);
        bytes.resize(n,0xCC);
        // Two nearby changes coalesce; distant changes stay separate.
        for page in [1usize,4,30]{
            live[page*4096+17]=9;
            bytes[page*4096..(page+1)*4096].copy_from_slice(&live[page*4096..(page+1)*4096]);
        }
        let mut masks=vec![0u16;n.div_ceil(64<<10)];
        for page in [1usize,4,30]{masks[page/16]|=1u16<<(page%16);}
        let runs=dedup_mask_runs(&masks,n);
        assert_eq!(runs,[(4096,5*4096),(30*4096,31*4096)]);
        complete_sparse_runs(&mut bytes,ticket.last.as_ref().unwrap(),&masks,&runs);
        let mut full=bytes.clone();
        complete_sparse_snapshot(&mut full,ticket.last.as_ref().unwrap(),&runs);
        assert_eq!(full.as_slice(),live.as_slice());
        assert!(g.publish_dedup(DedupCapture{ticket,bytes,runs,sparse:true,compact:false}));
        assert_eq!(g.last_sent.front().unwrap().bytes.as_slice(),live);
        assert!(observer.last.as_ref().unwrap().iter().all(|&b|b==7));
        let first=g.take_at(&proof,Some(old_cut)).unwrap();
        assert!(first.writes[0].cpu_bytes().unwrap().iter().all(|&b|b==7));
        let delta=g.take(&proof).unwrap();
        assert_eq!(delta.writes.len(),2);
        for write in delta.writes{
            let payload=write.cpu_bytes().unwrap();
            assert_eq!(payload,&live[write.offset..write.offset+payload.len()]);
        }
        drop(observer);
        let cache=Arc::as_ptr(&g.last_sent.front().unwrap().bytes);
        let mut ticket=g.dedup_ticket(span).unwrap();
        let mut bytes=std::mem::take(&mut ticket.scratch);
        bytes.resize(n,0xCC);
        live[4097]=21;
        bytes[4096..8192].copy_from_slice(&live[4096..8192]);
        assert!(g.publish_dedup(DedupCapture{ticket,bytes,runs:vec![(4096,8192)],sparse:true,compact:false}));
        assert_eq!(Arc::as_ptr(&g.last_sent.front().unwrap().bytes),cache);
        assert_eq!(g.last_sent.front().unwrap().bytes.as_slice(),live);
        let next=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(next.runs.is_empty());
        assert!(g.publish_dedup(next));
    }

    #[cfg(windows)]
    #[test]
    fn native_compact_capture_matches_full_comparison(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        let n=DEDUP_MIN+4096;
        let old=vec![7u8;n];
        let mut live=old.clone();
        for page in [0usize,15,16,33,90,256]{
            live[page*4096+17]=page as u8;
        }
        let mut out=vec![0u8;n];
        let masks=crate::safecopy::compare_event_sparse(&mut out,live.as_ptr() as usize,&old).unwrap();
        let runs=dedup_mask_runs(&masks,n);
        let (compact,actual)=compact_native_delta(live.as_ptr() as usize,&old,SnapshotBytes::new()).unwrap();
        assert_eq!(actual,runs);
        assert_eq!(expand_compact_snapshot(&compact,&old,&actual).unwrap().as_slice(),live.as_slice());
        assert!(compact.capacity()<n);
        let (unchanged,empty)=compact_native_delta(old.as_ptr() as usize,&old,SnapshotBytes::new()).unwrap();
        assert!(unchanged.is_empty() && empty.is_empty());
    }

    #[test]
    fn compact_delta_preserves_cross_group_gaps_and_historical_versions(){
        let n=DEDUP_MIN;
        let span=s(100,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let old=vec![7u8;n];
        let first=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&old);true}).unwrap();
        assert!(g.publish_dedup(first));
        let old_cut=Boundary::at(g.revision());
        let mut live=old.clone();
        let mut bytes=SnapshotBytes::new();
        let mut runs=Vec::new();
        for page in [15usize,17,34,52,200]{
            let at=page*4096;
            live[at+17]=page as u8;
            append_compact_run(&mut bytes,&mut runs,&old,at,&live[at..at+4096]).unwrap();
        }
        assert_eq!(runs,[(15*4096,35*4096),(52*4096,53*4096),(200*4096,201*4096)]);
        assert_eq!(expand_compact_snapshot(&bytes,&old,&runs).unwrap().as_slice(),live.as_slice());
        let ticket=g.dedup_ticket(span).unwrap();
        assert!(g.publish_dedup(DedupCapture{ticket,bytes,runs,sparse:true,compact:true}));
        let earlier=g.take_at(&proof,Some(old_cut)).unwrap();
        assert_eq!(earlier.writes[0].cpu_bytes().unwrap(),old.as_slice());
        let delta=g.take(&proof).unwrap();
        for w in delta.writes{
            assert_eq!(w.cpu_bytes().unwrap(),&live[w.offset..w.offset+w.len()]);
        }
        assert_eq!(g.last_sent.front().unwrap().bytes.as_slice(),live.as_slice());
    }

    #[test]
    fn detached_dedup_marker_preserves_versions_and_rejects_overlap(){
        let n=DEDUP_MIN;
        let span=s(100,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let old=vec![7u8;n];
        let first=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&old);true}).unwrap();
        assert!(g.publish_dedup(first));
        g.take(&proof).unwrap();
        let ticket=g.dedup_ticket(span).unwrap();
        let mut ticket=g.detach_dedup_ticket(ticket);
        assert!(ticket.detached);
        assert!(g.dedup_ticket(span).is_none());
        let bytes=std::mem::take(&mut ticket.scratch);
        assert!(g.publish_dedup(DedupCapture{ticket,bytes,runs:Vec::new(),sparse:false,compact:false}));
        assert_eq!(g.last_sent.front().unwrap().bytes.as_slice(),old.as_slice());
        let ticket=g.dedup_ticket(span).unwrap();
        let mut ticket=g.detach_dedup_ticket(ticket);
        let mut bytes=std::mem::take(&mut ticket.scratch);
        bytes[..n/2].fill(9);
        assert!(g.publish_dedup(DedupCapture{ticket,bytes,runs:vec![(0,n/2)],sparse:false,compact:false}));
        let cut=Boundary::at(g.revision());
        // Shared historical payload forbids exclusive mutation.
        let ticket=g.dedup_ticket(span).unwrap();
        let ticket=g.detach_dedup_ticket(ticket);
        assert!(!ticket.detached);
        drop(ticket);
        let writes=g.take_at(&proof,Some(cut)).unwrap();
        assert_eq!(writes.writes[0].cpu_bytes().unwrap(),&vec![9;n/2]);
        drop(writes);
        let ticket=g.dedup_ticket(span).unwrap();
        let mut ticket=g.detach_dedup_ticket(ticket);
        assert!(ticket.detached);
        let bytes=std::mem::take(&mut ticket.scratch);
        assert!(g.announced(s(100,1),|_,b|{b.fill(3);true}));
        assert!(!g.publish_dedup(DedupCapture{ticket,bytes,runs:Vec::new(),sparse:false,compact:false}));
        assert!(g.last_sent.is_empty());
    }

    #[test]
    fn dense_shared_snapshot_charges_capacity_and_retains_historical_bytes(){
        let n=DEDUP_MIN;
        let span=s(100,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let warm=g.dedup_ticket(span).unwrap().capture(|_,b|{b.fill(3);true}).unwrap();
        assert!(g.publish_dedup(warm));
        g.take(&proof).unwrap();
        let mut live=vec![7u8;n];
        // An oversized recycled scratch buffer is charged in full.
        g.recycle_dedup_scratch(SnapshotBytes::filled(2*n,0));
        let first=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        let cap=first.bytes.capacity();
        assert_eq!(cap,2*n);
        assert!(g.publish_dedup(first));
        let first_cut=Boundary::at(g.revision());
        assert_eq!(g.pending_bytes,cap);
        let Payload::Shared{bytes,..}=&g.pending.front().unwrap().payload else{panic!("dense snapshot not shared")};
        assert!(Arc::ptr_eq(bytes,&g.last_sent.front().unwrap().bytes));
        live[..n/2].fill(9);
        let second=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        let second_cap=second.bytes.capacity();
        assert!(g.publish_dedup(second));
        assert_eq!(g.pending_bytes,cap+second_cap);
        let old=g.take_at(&proof,Some(first_cut)).unwrap();
        assert_eq!(g.pending_bytes,second_cap);
        assert!(old.writes[0].cpu_bytes().unwrap().iter().all(|&b|b==7));
        let delta=g.take(&proof).unwrap();
        assert_eq!(g.pending_bytes,0);
        assert_eq!(delta.writes[0].len(),n/2);
        assert_eq!(delta.writes[0].cpu_bytes().unwrap(),&live[..n/2]);
        assert_eq!(g.last_sent.front().unwrap().bytes.as_slice(),live.as_slice());
    }

    #[test]
    fn snapshot_full_overwrite_never_publishes_partial_bytes(){
        let mut bytes=SnapshotBytes::new();
        for n in [1usize,63,64,65,4095,4096,4097,65536,17,8193]{
            let expected:Vec<u8>=(0..n).map(|i|(i%251) as u8).collect();
            // SAFETY: the successful writer initializes every byte.
            assert!(unsafe{bytes.overwrite_exact(n,|dst,len|{
                std::ptr::copy_nonoverlapping(expected.as_ptr(),dst,len);
                true
            })});
            assert_eq!(bytes.as_slice(),expected.as_slice());
            assert_eq!(bytes.as_ptr() as usize%64,0);
            let cap=bytes.capacity();
            // A fault can leave any prefix changed, but never publish it.
            assert!(!unsafe{bytes.overwrite_exact(n,|dst,len|{
                dst.write_bytes(0xaa,len/2);
                false
            })});
            assert!(bytes.is_empty());
            assert_eq!(bytes.capacity(),cap);
            bytes.resize(n,0);
            assert!(bytes.iter().all(|&b|b==0));
        }
    }

    #[cfg(windows)]
    #[test]
    fn native_contended_dedup_full_overwrite_preserves_prior(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        assert!(crate::safecopy::on());
        let n=DEDUP_MIN+4096;
        let mut live=vec![7u8;n];
        let span=s(live.as_ptr() as usize,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let first=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(g.publish_dedup(first));
        let old_cut=Boundary::at(g.revision());
        let observer=g.dedup_ticket(span).unwrap();
        let mut ticket=g.dedup_ticket(span).unwrap();
        ticket.scratch=SnapshotBytes::new();
        assert!(Arc::strong_count(ticket.last.as_ref().unwrap())>2);
        live[4097]=21;
        live[n-1]=93;
        let captured=ticket.capture_native(|_,_|panic!("full native capture must not need fallback")).unwrap();
        assert!(!captured.sparse && !captured.compact);
        assert_eq!(captured.bytes.as_slice(),live.as_slice());
        assert_eq!(captured.runs,dedup_changed_runs(observer.last.as_ref().unwrap(),&live));
        assert!(g.publish_dedup(captured));
        assert!(observer.last.as_ref().unwrap().iter().all(|&b|b==7));
        let old=g.take_at(&proof,Some(old_cut)).unwrap();
        assert!(old.writes[0].cpu_bytes().unwrap().iter().all(|&b|b==7));
        let delta=g.take(&proof).unwrap();
        for write in delta.writes{
            let payload=write.cpu_bytes().unwrap();
            assert_eq!(payload,&live[write.offset..write.offset+payload.len()]);
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore="requires isolated Windows write-watch journal"]
    fn dr15_watched_dedup_exact(){
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,MEM_RESERVE,MEM_COMMIT,MEM_RELEASE,PAGE_READWRITE};
        use std::sync::atomic::Ordering;
        assert!(std::is_x86_feature_detected!("avx2") && crate::safecopy::on());
        const MEM_WRITE_WATCH:u32=0x20_0000;
        let n=DEDUP_MIN;
        let base=unsafe{VirtualAlloc(std::ptr::null(),n,MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH,PAGE_READWRITE)} as usize;
        assert_ne!(base,0);
        let live=unsafe{std::slice::from_raw_parts_mut(base as *mut u8,n)};
        live.fill(0x31);
        let span=s(base,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.copy_from_slice(live);true}).unwrap();
        g.take(&proof).unwrap();
        let first=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("native first capture")).unwrap();
        assert_eq!(first.bytes.as_slice(),live);
        assert!(g.publish_dedup(first));
        let cut=g.last_sent.back().unwrap().watch_cut.expect("actual write-watch activation");
        assert_ne!(cut,0);
        g.take(&proof).unwrap();
        let before=crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed);
        let clean=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("native watched capture")).unwrap();
        assert!(clean.runs.is_empty());
        assert_eq!(clean.bytes.as_slice(),live);
        assert!(g.publish_dedup(clean));
        assert_eq!(crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed)-before,0);
        g.take(&proof).unwrap();
        // Another consumer resets the kernel bits between announcements.
        // Its journal must preserve both actual changes and same-value stores.
        unsafe{
            live.as_mut_ptr().add(17).write_volatile(0x52);
            live.as_mut_ptr().add(4096+17).write_volatile(0x31);
        }
        let _=crate::watch::writes(base,base+n,false).expect("intervening ordinary refresh");
        unsafe{live.as_mut_ptr().add(64*4096+17).write_volatile(0x63);}
        let before=crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed);
        let changed=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("native watched compare")).unwrap();
        assert_eq!(changed.runs,[(0,4096),(64*4096,65*4096)]);
        assert_eq!(changed.bytes.as_slice(),live);
        assert_eq!(crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed)-before,3*4096);
        assert!(g.publish_dedup(changed));
        let delta=g.take(&proof).unwrap();
        assert_eq!(delta.writes.len(),2);
        for w in &delta.writes{assert_eq!(w.cpu_bytes().unwrap(),&live[w.offset..w.offset+w.len()]);}
        // The next clean announcement skips the actual comparison, not
        // merely its resulting upload, and keeps the new exact snapshot.
        let before=crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed);
        let again=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("native watched clean")).unwrap();
        assert!(again.runs.is_empty());
        assert_eq!(again.bytes.as_slice(),live);
        assert_eq!(crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed)-before,0);
        assert!(g.publish_dedup(again));
        println!("DR15_WATCHED_DEDUP_EXACT bytes={n} compared=12288 uploaded=8192 clean_compared=0 journal_reset=1");
        g.take(&proof).unwrap();
        // Sparse writes spread over the entire allocation produce a dense
        // coalesced upload, but must not disable actual write-watch capture.
        let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(Ordering::Relaxed);
        for value in [0x81u8,0x82]{
            let prior=live.to_vec();
            for at in (0..n).step_by(64<<10){live[at+17]=value;}
            let capture=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("spread capture")).unwrap();
            assert_eq!(capture.runs,dedup_changed_runs(&prior,live));
            assert!(capture.runs.iter().map(|&(a,b)|b-a).sum::<usize>()>=n/2);
            assert_eq!(capture.bytes.as_slice(),live);
            assert!(g.publish_dedup(capture));
            assert_eq!(g.last_sent.back().unwrap().watch_dense_streak,0);
            g.take(&proof).unwrap();
        }
        assert_eq!(crate::watch::SEMANTIC_EVENT_ASKS.load(Ordering::Relaxed)-asks,2);
        // A full update and then a half update must both use the journal.
        // This retains the exact half-scan saving before dense bypass.
        live.fill(0x91);
        let full=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("full capture")).unwrap();
        assert_eq!(full.runs,[(0,n)]);
        assert_eq!(full.bytes.as_slice(),live);
        assert!(g.publish_dedup(full));
        assert_eq!(g.last_sent.back().unwrap().watch_dense_streak,1);
        g.take(&proof).unwrap();
        let before=crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed);
        live[..n/2].fill(0x93);
        let half=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("half capture")).unwrap();
        assert_eq!(half.runs,[(0,n/2)]);
        assert_eq!(half.bytes.as_slice(),live);
        assert_eq!(crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed)-before,(n/2) as u64);
        assert!(g.publish_dedup(half));
        assert_eq!(g.last_sent.back().unwrap().watch_dense_streak,2);
        g.take(&proof).unwrap();
        let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(Ordering::Relaxed);
        live[17]=0x92;
        let sparse=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("sparse recovery")).unwrap();
        assert_eq!(sparse.runs,[(0,4096)]);
        assert_eq!(sparse.bytes.as_slice(),live);
        assert!(g.publish_dedup(sparse));
        assert_eq!(g.last_sent.back().unwrap().watch_dense_streak,0);
        g.take(&proof).unwrap();
        assert_eq!(crate::watch::SEMANTIC_EVENT_ASKS.load(Ordering::Relaxed),asks);
        let clean=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("rearmed capture")).unwrap();
        assert!(clean.runs.is_empty());
        assert_eq!(clean.bytes.as_slice(),live);
        assert!(g.publish_dedup(clean));
        assert_eq!(crate::watch::SEMANTIC_EVENT_ASKS.load(Ordering::Relaxed)-asks,1);
        println!("DR15_WATCH_DENSITY_EXACT spread=1 dense=1 rearmed=1");
        let cut=g.last_sent.back().unwrap().watch_cut.unwrap();
        {
            let _changing=crate::watch::title_memory_remapping();
            assert!(crate::watch::semantic_event_cut(base,base+n,cut).is_none());
        }
        {
            let _kernel=crate::watch::piece_readback_writing(base+4096,4096);
            assert!(crate::watch::semantic_event_cut(base,base+n,cut).is_none());
        }
        use windows_sys::Win32::System::Memory::{VirtualProtect,PAGE_READONLY,MEM_DECOMMIT};
        let mut old=0;
        assert_ne!(unsafe{VirtualProtect((base+4096) as *const _,4096,PAGE_READONLY,&mut old)},0);
        assert!(crate::watch::semantic_event_cut(base,base+n,cut).is_none());
        assert_ne!(unsafe{VirtualProtect((base+4096) as *const _,4096,PAGE_READWRITE,&mut old)},0);
        assert!(crate::watch::semantic_event_cut(base,base+n,cut).is_some());
        // A successful dirty-bit query is insufficient for a decommitted
        // page. Refuse the cut instead of treating its old bytes as clean.
        drop(g);
        assert_ne!(unsafe{VirtualFree((base+4096) as *mut _,4096,MEM_DECOMMIT)},0);
        assert!(crate::watch::semantic_event_cut(base,base+n,cut).is_none());
        assert_ne!(unsafe{VirtualFree(base as *mut _,0,MEM_RELEASE)},0);
        println!("DR15_WATCH_BACKING_EXACT remap=1 kernel=1 protected=1 decommitted=1");
    }

    #[cfg(windows)]
    #[test]
    #[ignore="requires isolated Windows write-watch journal; optimized build"]
    fn dr15_watched_dedup_timing(){
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,MEM_RESERVE,MEM_COMMIT,MEM_RELEASE,PAGE_READWRITE};
        use std::sync::atomic::Ordering;
        assert!(std::is_x86_feature_detected!("avx2") && crate::safecopy::on());
        const MEM_WRITE_WATCH:u32=0x20_0000;
        const N:usize=4<<20;
        const ORDER:[bool;8]=[false,true,true,false,true,false,false,true];
        let mut qualified=true;
        for scenario in ["clean","sparse","dense","mixed"]{
            let mut timings=[0u128;8];
            for (block,enabled) in ORDER.into_iter().enumerate(){
                let base=unsafe{VirtualAlloc(std::ptr::null(),N,MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH,PAGE_READWRITE)} as usize;
                assert_ne!(base,0);
                let live=unsafe{std::slice::from_raw_parts_mut(base as *mut u8,N)};
                live.fill(0x31);
                let mut prior=live.to_vec();
                let span=s(base,N);
                let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
                let proof=g.begin(span,false,false,|_,b|{b.copy_from_slice(live);true}).unwrap();
                g.take(&proof).unwrap();
                let first=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("native first capture")).unwrap();
                assert!(g.publish_dedup(first));
                assert!(g.last_sent.back().unwrap().watch_cut.is_some());
                if !enabled{g.last_sent.back_mut().unwrap().watch_cut=None;}
                g.take(&proof).unwrap();
                let before=crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed);
                let before_asks=crate::watch::SEMANTIC_EVENT_ASKS.load(Ordering::Relaxed);
                for frame in 0..24usize{
                    let value=(0x60+frame) as u8;
                    match scenario{
                        "clean"=>{},
                        "sparse"=>unsafe{
                            live.as_mut_ptr().add(frame*4096+17).write_volatile(value);
                            live.as_mut_ptr().add(128*4096+17).write_volatile(0x31);
                        },
                        "dense"=>live.fill(value),
                        "mixed"=>if frame%2==0{live[..N/2].fill(value);}
                            else{live[N/2+frame*4096+17]=value;},
                        _=>unreachable!(),
                    }
                    let started=std::time::Instant::now();
                    let captured=g.dedup_native_ticket(span,true).unwrap().capture_native(|_,_|panic!("native capture")).unwrap();
                    let elapsed=started.elapsed().as_nanos();
                    if frame>=8{timings[block]+=elapsed;}
                    assert_eq!(captured.runs,dedup_changed_runs(&prior,live));
                    assert_eq!(captured.bytes.as_slice(),&*live);
                    assert!(g.publish_dedup(captured));
                    g.take(&proof).unwrap();
                    prior.copy_from_slice(live);
                }
                let compared=crate::safecopy::INPLACE_EVENT_BYTES.load(Ordering::Relaxed)-before;
                let asks=crate::watch::SEMANTIC_EVENT_ASKS.load(Ordering::Relaxed)-before_asks;
                if !enabled{
                    assert_eq!(compared,(24*N) as u64);assert_eq!(asks,0);
                }else if scenario=="clean"{
                    assert_eq!(compared,0);assert_eq!(asks,24);
                }else if scenario=="sparse"{
                    assert!(compared<(24*N/16) as u64);assert_eq!(asks,24);
                }else if scenario=="dense"{
                    assert_eq!(compared,(24*N) as u64);
                    assert_eq!(asks,2,"only the first two warm full updates may query the kernel");
                }else{
                    assert_eq!(compared,(12*(N/2+4096)) as u64);
                    assert_eq!(asks,24,"partial alternating changes must retain exact dirty-page selection");
                }
                println!("DR15_WATCH_TIMING scenario={scenario} block={block} enabled={} frames=16 capture_ns={} compared={compared} asks={asks} exact=1",u8::from(enabled),timings[block]);
                drop(g);
                assert_ne!(unsafe{VirtualFree(base as *mut _,0,MEM_RELEASE)},0);
            }
            // Preserve the same direction rule as the existing replay gate.
            let (a,b)=(timings[0]+timings[3],timings[1]+timings[2]);
            let (c,d)=(timings[5]+timings[6],timings[4]+timings[7]);
            let pass=b<=a && d<=c && b+d<=a+c;
            qualified&=pass;
            println!("DR15_WATCH_TIMING_DECISION scenario={scenario} baseline_ns={} candidate_ns={} abba_pass={} baab_pass={} qualified={}",a+c,b+d,u8::from(b<=a),u8::from(d<=c),u8::from(pass));
        }
        assert!(qualified,"watched snapshot acceleration has a regression or inconclusive timing");
    }

    #[cfg(windows)]
    #[test]
    fn native_first_dedup_capture_overwrites_cold_snapshot(){
        if !crate::safecopy::on(){return;}
        let live:Vec<u8>=(0..DEDUP_MIN+65).map(|i|(i%251) as u8).collect();
        let span=s(live.as_ptr() as usize,live.len());
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.copy_from_slice(&live);true}).unwrap();
        g.take(&proof).unwrap();
        let captured=g.dedup_ticket(span).unwrap().capture_native(|_,_|panic!("exact direct capture must not need fallback")).unwrap();
        assert_eq!(captured.bytes.as_slice(),live.as_slice());
        assert_eq!(captured.runs,[(0,live.len())]);
        assert!(g.publish_dedup(captured));
        assert_eq!(g.last_sent.front().unwrap().bytes.as_slice(),live.as_slice());
    }

    #[test]
    fn snapshot_alignment_preserves_exact_logical_bytes(){
        assert_eq!(std::mem::size_of::<SnapshotLine>(),64);
        assert_eq!(std::mem::align_of::<SnapshotLine>(),64);
        let mut bytes=SnapshotBytes::new();
        let mut expected=Vec::new();
        for n in [0usize,1,63,64,65,127,128,129,4095,4096,4097,65536,17,0,8193]{
            bytes.try_reserve_exact(n.saturating_sub(bytes.len())).unwrap();
            bytes.resize(n,0x93);
            expected.resize(n,0x93);
            assert_eq!(bytes.as_slice(),expected.as_slice());
            assert_eq!(bytes.as_ptr() as usize%64,0);
            assert!(bytes.capacity()>=n && bytes.capacity()%64==0);
            let extra=[0x71;79];
            bytes.extend_from_slice(&extra);
            expected.extend_from_slice(&extra);
            if n>0{bytes[n-1]=0x27;expected[n-1]=0x27;}
            let mut clone=bytes.clone();
            assert_eq!(clone.as_slice(),expected.as_slice());
            assert_eq!(clone.as_ptr() as usize%64,0);
            clone[0]^=1;
            assert_eq!(bytes.as_slice(),expected.as_slice());
        }
        bytes.clear();
        assert!(bytes.is_empty());
        bytes.extend_from_slice(&[0x42;65]);
        assert_eq!(bytes.as_slice(),&[0x42;65]);
    }

    #[test]
    fn dedup_scratch_pool_is_bounded_and_reuses_disjoint_allocations(){
        let mut g=Graphics::default();
        let size=DEDUP_MAX/2;
        g.recycle_dedup_scratch(SnapshotBytes::filled(size,0));
        g.recycle_dedup_scratch(SnapshotBytes::filled(size,1));
        assert_eq!(g.dedup_scratch.iter().map(SnapshotBytes::capacity).sum::<usize>(),DEDUP_MAX);
        let a=g.take_dedup_scratch(size);
        let b=g.take_dedup_scratch(size);
        assert_eq!(a.capacity(),size);
        assert_eq!(b.capacity(),size);
        assert_ne!(a.as_ptr(),b.as_ptr());
        g.recycle_dedup_scratch(a);
        g.recycle_dedup_scratch(b);
        g.recycle_dedup_scratch(SnapshotBytes::filled(DEDUP_MAX,0));
        assert_eq!(g.dedup_scratch.iter().map(SnapshotBytes::capacity).sum::<usize>(),DEDUP_MAX);
        assert_eq!(g.take_dedup_scratch(DEDUP_MAX).capacity(),DEDUP_MAX);
    }

    #[test]
    fn disjoint_dedup_tickets_preserve_event_order_and_reject_overlap(){
        let n=DEDUP_MIN;
        let a=s(100,n);
        let b=s(100+n,n);
        let mut g=Graphics::default();g.reserve(s(100,2*n));g.cards_own(&[]);
        let proof=g.begin(s(100,2*n),false,false,|_,out|{out.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let mut left=vec![7u8;n];
        let mut right=vec![8u8;n];
        for (span,live) in [(a,&left),(b,&right)]{
            let capture=g.dedup_ticket(span).unwrap().capture(|_,out|{out.copy_from_slice(live);true}).unwrap();
            assert!(g.publish_dedup(capture));
        }
        g.take(&proof).unwrap();
        left[4097]=9;right[8193]=10;
        let first=g.dedup_ticket(a).unwrap().capture(|_,out|{out.copy_from_slice(&left);true}).unwrap();
        let second=g.dedup_ticket(b).unwrap().capture(|_,out|{out.copy_from_slice(&right);true}).unwrap();
        assert!(g.publish_dedup(first));
        let cut=Boundary::at(g.revision());
        assert!(g.publish_dedup(second));
        let x=g.take_at(&proof,Some(cut)).unwrap();
        assert_eq!(x.writes.len(),1);
        assert_eq!(x.writes[0].offset,4096);
        assert_eq!(x.writes[0].cpu_bytes().unwrap(),&left[4096..8192]);
        let x=g.take(&proof).unwrap();
        assert_eq!(x.writes.len(),1);
        assert_eq!(x.writes[0].offset,n+8192);
        assert_eq!(x.writes[0].cpu_bytes().unwrap(),&right[8192..12288]);
        let stale=g.dedup_ticket(a).unwrap().capture(|_,out|{out.copy_from_slice(&left);true}).unwrap();
        let same=g.dedup_ticket(a).unwrap().capture(|_,out|{out.copy_from_slice(&left);true}).unwrap();
        assert!(g.publish_dedup(same));
        assert!(!g.publish_dedup(stale));
        let stale=g.dedup_ticket(b).unwrap().capture(|_,out|{out.copy_from_slice(&right);true}).unwrap();
        assert!(g.announced(s(100+n,1),|_,out|{out.fill(11);true}));
        assert!(!g.publish_dedup(stale));
        let stale=g.dedup_ticket(a).unwrap().capture(|_,out|{out.copy_from_slice(&left);true}).unwrap();
        g.cards_own(&[(100,104)]);
        assert!(!g.publish_dedup(stale));
    }

    #[test]
    fn large_dedup_preserves_historical_cuts_and_invalidates_overlap() {
        let n=DEDUP_MIN;
        let span=s(100,n);
        let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
        let proof=g.begin(span,false,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&proof).unwrap();
        let mut live=vec![7u8;n];
        let first=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(g.publish_dedup(first));
        let old=Boundary::at(g.revision());
        let cached=Arc::as_ptr(&g.last_sent.front().unwrap().bytes);
        let repeated=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(g.publish_dedup(repeated));
        assert!(g.dedup_scratch.iter().any(|bytes|bytes.len()==n));
        assert_eq!(cached,Arc::as_ptr(&g.last_sent.front().unwrap().bytes));
        let unchanged=Boundary::at(g.revision());
        live[4097]=9;
        let next=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(g.publish_dedup(next));
        let first=g.take_at(&proof,Some(old)).unwrap();
        assert_eq!(first.writes.len(),1);
        assert!(first.writes[0].cpu_bytes().unwrap().iter().all(|&b|b==7));
        assert!(g.take_at(&proof,Some(unchanged)).unwrap().writes.is_empty());
        let delta=g.take(&proof).unwrap();
        assert_eq!(delta.writes.len(),1);
        assert_eq!(delta.writes[0].offset,4096);
        assert_eq!(delta.writes[0].cpu_bytes().unwrap(),&live[4096..8192]);
        let stale=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert!(g.announced(s(100,4),|_,b|{b.fill(12);true}));
        assert!(!g.publish_dedup(stale));
        let fallback=g.dedup_ticket(span).unwrap().capture(|_,b|{b.copy_from_slice(&live);true}).unwrap();
        assert_eq!(fallback.runs,[(0,n)]);
        assert!(g.publish_dedup(fallback));
        assert_eq!(g.take(&proof).unwrap().writes.len(),2);
        g.cards_own(&[(100,104)]);
        assert!(g.dedup_ticket(span).is_none());
    }

    #[test]
    fn inline_and_heap_captures_preserve_exact_versions_and_lengths() {
        let mut g=Graphics::default();
        g.reserve(s(100,256));g.cards_own(&[]);
        let p=g.begin(s(100,256),false,false,|_,b|{b.fill(0);true}).unwrap();
        let initial=g.take(&p).unwrap();
        assert!(matches!(&initial.writes[0].payload,Payload::Cpu(CaptureBytes::Heap(_))));
        for (i,n) in [1,63,64,65,129].into_iter().enumerate() {
            assert!(g.announced(s(100,n),|_,b| {
                assert_eq!(b.len(),n);
                b.fill(i as u8+1);true
            }));
        }
        assert_eq!(g.pending_bytes,322);
        let c=g.take(&p).unwrap();
        assert_eq!(g.pending_bytes,0);
        for (i,(w,n)) in c.writes.iter().zip([1,63,64,65,129]).enumerate() {
            assert_eq!(w.len(),n);
            assert!(w.cpu_bytes().unwrap().iter().all(|&b|b==i as u8+1));
            assert_eq!(matches!(&w.payload,Payload::Cpu(CaptureBytes::Inline{..})),n<=INLINE_CAPTURE);
            if i>0 {assert!(w.revision>c.writes[i-1].revision);}
        }
    }

    #[test]
    fn fence_retirement_rejects_unsignalled_incomplete_and_removed_device() {
        assert!(!fence_complete(0,0));
        assert!(!fence_complete(0,10));
        assert!(!fence_complete(4,3));
        assert!(!fence_complete(4,u64::MAX));
        assert!(fence_complete(4,4));
        assert!(fence_complete(4,5));
    }

    #[test]
    fn deferred_and_joined_boundaries_cannot_drain_later_announcements() {
        let mut g=fixture();g.enable_audit();
        let p=g.begin(s(100,100),true,false,|_,b|{b.fill(1);true}).unwrap();
        let old=Boundary::at(g.revision());
        assert!(g.announced(s(110,10),|_,b|{b.fill(2);true}));
        let new=Boundary::at(g.revision());
        assert_ne!(old,new);
        assert!(g.take_at(&p,Some(old.merge(new))).is_err());
        assert!(g.take_at(&p,Some(Boundary::default().merge(new))).is_err());
        assert!(g.take_at(&p,Some(Boundary::at(new.last+1))).is_err());
        let earlier=g.take_at(&p,Some(old)).unwrap();
        assert_eq!(earlier.writes.len(),2);
        assert!(earlier.writes.iter().all(|w|w.cpu_bytes().unwrap().iter().all(|&b|b==1)));
        assert!(g.take_at(&p,Some(old)).unwrap().writes.is_empty());
        assert_eq!(g.pending_bytes,10);
        let captured=g.take_at(&p,Some(new)).unwrap();
        assert_eq!(captured.writes.len(),1);
        assert_eq!(captured.writes[0].cpu_bytes().unwrap(),&[2;10]);
        assert_eq!(g.pending_bytes,0);
        assert!(g.take_at(&p,Some(old)).is_err());
        g.note_boundary(new);g.note_boundary(old);g.note_boundary(old.merge(new));
        assert_eq!(g.boundary_stats(),[3,2,1,2]);
    }

    #[test]
    fn clean_cut_requires_current_drained_revision_and_valid_ownership() {
        let mut g=fixture();
        let p=g.begin(s(100,100),true,false,|_,b|{b.fill(1);true}).unwrap();
        assert_eq!(g.clean_cut(),0);
        g.take(&p).unwrap();
        let first=g.revision();
        assert_eq!(g.clean_cut(),first);
        assert!(g.announced(s(110,10),|_,b|{b.fill(2);true}));
        assert_eq!(g.clean_cut(),0);
        assert!(g.take_at(&p,Some(Boundary::at(first))).unwrap().writes.is_empty());
        assert_eq!(g.clean_cut(),0);
        g.take(&p).unwrap();
        assert_eq!(g.clean_cut(),g.revision());
        g.cards_own(&[(130,145)]);
        assert_eq!(g.clean_cut(),0);
    }

    #[test]
    fn full_drain_transfers_contiguous_capture_allocation() {
        let mut g=fixture();
        let p=g.begin(s(100,100),true,false,|_,b|{b.fill(0);true}).unwrap();
        g.take(&p).unwrap();
        for i in 1..=16u8 {
            assert!(g.announced(s(100,16),|_,b|{b.fill(i);true}));
        }
        let (first,second)=g.pending.as_slices();
        assert_eq!(first.len(),16);
        assert!(second.is_empty());
        let capacity=g.pending.capacity();
        let allocation=first.as_ptr();
        let c=g.take(&p).unwrap();
        assert_eq!(c.writes.as_ptr(),allocation);
        assert_eq!(c.writes.capacity(),capacity);
        assert_eq!(g.pending_bytes,0);
        assert!(g.pending.is_empty());
        for (i,w) in c.writes.iter().enumerate(){
            assert_eq!(w.cpu_bytes().unwrap(),&[i as u8+1;16]);
        }
    }

    #[test]
    fn pending_drain_preserves_repeated_revisions_and_older_cuts() {
        let mut g=fixture();
        let p=g.begin(s(100,100),true,false,|_,b|{b.fill(0);true}).unwrap();
        assert_eq!(g.take(&p).unwrap().writes.len(),2);
        // Repeated partial drains and appends exercise deque wraparound;
        // every announcement crosses the excluded GPU-owned interval.
        for round in 0..16u8 {
            for i in 1..=4u8 {
                assert!(g.announced(s(120,30),|_,b|{b.fill(round*4+i);true}));
            }
            let cut=Boundary::at(g.revision()-2);
            let earlier=g.take_at(&p,Some(cut)).unwrap();
            assert_eq!(earlier.writes.len(),4);
            for (i,w) in earlier.writes.iter().enumerate(){
                assert_eq!((w.offset,w.len()),(if i%2==0{20}else{40},10));
                assert_eq!(w.cpu_bytes().unwrap(),&[round*4+1+(i/2) as u8;10]);
                assert_eq!(w.revision,cut.last-1+(i/2) as u64);
            }
            assert_eq!(g.pending_bytes,40);
            assert!(g.take_at(&p,Some(cut)).unwrap().writes.is_empty());
            let later=g.take(&p).unwrap();
            assert_eq!(later.writes.len(),4);
            for (i,w) in later.writes.iter().enumerate(){
                assert_eq!((w.offset,w.len()),(if i%2==0{20}else{40},10));
                assert_eq!(w.cpu_bytes().unwrap(),&[round*4+3+(i/2) as u8;10]);
                assert_eq!(w.revision,cut.last+1+(i/2) as u64);
            }
            assert_eq!(g.pending_bytes,0);
        }
    }

    #[test]
    fn directory_write_permission_requires_full_page_ownership() {
        let p=HeapProof{span:s(0x10000,0x40000),epoch:1,excluded:vec![(0x10000,0x20000),(0x28000,0x30000)]};
        assert_eq!(p.page_writable(s(0x10000,0x10000)),Some(false));
        assert_eq!(p.page_writable(s(0x20000,0x10000)),Some(true));
        assert_eq!(p.page_writable(s(0x30000,0x10000)),None);
        assert_eq!(p.page_writable(s(0x40000,0x10000)),Some(false));
        assert_eq!(p.page_writable(s(0x8000,0x10000)),None);
        assert_eq!(p.page_writable(s(0x48000,0x10000)),None);
    }

    #[test]
    fn legacy_audit_reports_unknown_missed_and_gpu_excluded_bytes() {
        let mut g=fixture();g.enable_audit();
        let mut title=[1u8;100];
        g.announced(s(120,40),|a,b|{b.copy_from_slice(&title[a-100..a-100+b.len()]);true});
        title[25]=2; // deliberately omitted write event
        g.audit_read(s(100,100),|a,b|{b.copy_from_slice(&title[a-100..a-100+b.len()]);true});
        let stats=g.audit_stats();
        assert_eq!(&stats[..5],&[90,30,1,0,60]);
        g.cards_own(&[(130,145)]);
        g.audit_read(s(100,100),|_,_|panic!("stale snapshot used"));
        let stats=g.audit_stats();
        assert_eq!(&stats[..5],&[175,30,1,0,145]);
        assert_eq!(stats[6],1);
    }

    #[test]
    fn flip_audit_excludes_transient_and_preserves_unrelated_snapshots() {
        let mut g=fixture();g.enable_audit();
        g.audit_regions(&[("heap",100,200),("duplicate",150,200)]);
        g.audit_transient(160,180);
        g.announced(s(100,100),|_,b|{b.fill(7);true});
        g.legacy_gpu_write(s(130,10)); // exact GPU-only range
        g.invalidate(s(110,5)); // CPU provenance unknown only here
        g.audit_flip(|a,b| {
            assert!(a+b.len()<=160 || a>=180);
            assert!(a+b.len()<=130 || a>=140);
            assert!(a+b.len()<=110 || a>=115);
            b.fill(7);true
        });
        assert_eq!(&g.flip_audit_stats()[..5],&[70,65,0,0,5]);
        assert_eq!(g.audit_stats(),[0;8]);
        g.audit_read(s(100,100),|_,b|{b.fill(7);true});
        assert_eq!(&g.audit_stats()[..5],&[90,85,0,0,5]);
    }

    #[test]
    fn exact_reservations_and_initial_gpu_proof_are_required() {
        let mut g=fixture();
        assert!(g.covered(s(100,100)));
        assert!(!g.covered(s(99,101)));
        assert!(g.begin(s(100,100),false,false,|_,_|true).is_none());
        let p=g.begin(s(100,100),true,false,|a,b| {
            assert!(a+b.len()<=130 || a>=140);
            b.fill(7);true
        }).unwrap();
        let c=g.take(&p).unwrap();
        assert_eq!(c.writes.iter().map(|w|(w.offset,w.len())).collect::<Vec<_>>(),[(0,30),(40,60)]);
        assert!(g.take(&p).unwrap().writes.is_empty());
    }

    #[test]
    fn captures_are_immutable_and_last_writer_matches_independent_model() {
        let mut g=fixture();let mut title=[1u8;100];
        let p=g.begin(s(100,100),true,true,|a,b|{b.copy_from_slice(&title[a-100..a-100+b.len()]);true}).unwrap();
        let init=g.take(&p).unwrap();
        title[20..60].fill(2);
        assert!(g.announced(s(120,40),|a,b|{b.copy_from_slice(&title[a-100..a-100+b.len()]);true}));
        title[45..65].fill(3);
        assert!(g.announced(s(145,20),|a,b|{b.copy_from_slice(&title[a-100..a-100+b.len()]);true}));
        assert!(g.check(s(100,100),|a,b|{b.copy_from_slice(&title[a-100..a-100+b.len()]);true}));
        let update=g.take(&p).unwrap();
        let mut actual=[99u8;100];
        for w in init.writes.into_iter().chain(update.writes) {
            actual[w.offset..w.offset+w.len()].copy_from_slice(w.cpu_bytes().unwrap());
        }
        title[30..40].fill(99);
        assert_eq!(actual,title);
        title[0]=4; // missed/late event detected independently
        assert!(!g.check(s(100,1),|a,b|{b.copy_from_slice(&title[a-100..a-100+b.len()]);true}));
        assert!(g.take(&p).is_err());
    }

    #[test]
    fn ownership_change_and_remap_never_fall_back_to_stale_replica() {
        let mut g=fixture();
        let p=g.begin(s(100,100),true,false,|_,_|true).unwrap();
        g.cards_own(&[(130,145)]);
        assert!(!g.current(&p));
        assert!(g.take(&p).is_err());
        assert!(g.begin(s(100,100),true,false,|_,_|true).is_none());
        let mut g=fixture();
        let p=g.begin(s(100,100),true,false,|_,_|true).unwrap();
        g.forget(s(155,1));
        assert!(!g.covered(s(100,100)));
        assert!(!g.current(&p));
    }

    #[test]
    fn failure_after_admission_is_sticky_but_initial_failure_never_admits() {
        let mut g=fixture();
        assert!(g.begin(s(100,100),true,false,|_,_|false).is_none());
        let p=g.begin(s(100,100),true,false,|_,_|true).unwrap();
        assert!(!g.announced(s(110,10),|_,_|false));
        assert!(g.take(&p).is_err());
        assert!(!g.announced(s(110,10),|_,_|true));
    }
}

#[cfg(test)]
#[test]
fn initial_full_seed_is_exact_and_legacy_exposure_refuses_admission(){
    let span=Span::new(0x10000,0x20000).unwrap();
    let mut g=Graphics::default();g.reserve(span);
    assert!(!g.initial_candidate(span));
    g.cards_own(&[(0x20000,0x30000)]);
    assert!(g.initial_candidate(span));
    let proof=g.begin_impl(span,false,false,true,|_,b|{b.fill(0x51);true}).unwrap();
    assert!(g.announced(Span::new(0x18000,0x10000).unwrap(),|_,b|{b.fill(0x77);true}));
    let captured=g.take(&proof).unwrap();
    assert_eq!(captured.writes.len(),2);
    assert!(captured.writes[0].initial_full);assert_eq!(captured.writes[0].len(),0x20000);
    assert!(!captured.writes[1].initial_full);assert_eq!(captured.writes[1].len(),0x8000);
    assert!(!g.note_legacy(span));
    let mut g=Graphics::default();g.reserve(span);g.cards_own(&[]);
    assert!(g.note_legacy(Span::new(0x20000,16).unwrap()));
    assert!(!g.initial_candidate(span));
}
