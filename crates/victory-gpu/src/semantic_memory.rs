// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Larp finals and Mandy #150; sparse coverage follows Mandy Held
// and BTD f77f25f/0ed0160. Unlike the reference, one registry owns every class.
//! DR XV semantic allocation lifetimes and replica generation proofs.
//!
//! This is the common registry for lifecycle hooks and the future HeapFeed.
//! It does not authorize production scan bypass until engine event coverage,
//! submission ordering, and GPU/CPU visibility transitions are connected.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    start: usize,
    end: usize,
}

impl Span {
    pub fn new(start: usize, len: usize) -> Option<Self> {
        let end = start.checked_add(len)?;
        (start != 0 && start < end).then_some(Self { start, end })
    }

    pub(crate) fn start(self) -> usize { self.start }
    pub(crate) fn end(self) -> usize { self.end }
    pub(crate) fn len(self) -> usize { self.end-self.start }

    pub(crate) fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    pub(crate) fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

/// Project a physical intersection back to a view's title addresses.
/// Overflow or malformed spans are refused, never rounded into a proof.
pub(crate) fn physical_overlap(view:Span,offset:u64,other_offset:u64,other_len:usize)->Option<Span> {
    let end=offset.checked_add(view.len() as u64)?;
    let other_end=other_offset.checked_add(other_len as u64)?;
    let from=offset.max(other_offset);
    let to=end.min(other_end);
    if from>=to {return None;}
    Span::new(view.start().checked_add(usize::try_from(from-offset).ok()?)?,usize::try_from(to-from).ok()?)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ownership {
    Legacy,
    CpuMutable,
    Immutable,
    GpuMutable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Version {
    pub object: usize,
    pub span: Span,
    pub lifetime: u64,
    pub generation: u64,
    pub owner: Ownership,
}

#[derive(Clone, Copy, Debug)]
struct Allocation {
    version: Version,
    // Eligibility is lost permanently for this lifetime on ambiguous events.
    eligible: bool,
    open_writes: usize,
    owners:usize,
    #[cfg(windows)]
    storage_write:bool,
}

#[derive(Clone,Copy,Debug)]
struct ObjectRef{
    key:(usize,u64),
    span:Span,
    // CPU locks can name an offset within the same retained allocation.
    lock_span:Span,
    dynamic_lock:bool,
}

#[derive(Clone, Copy, Debug)]
struct WriteWindow {
    object: usize,
    lifetime: u64,
    generation: u64,
    span: Option<Span>,
    prior_owner:Ownership,
    mode:u8,
    prepared:bool,
}

#[derive(Default)]
pub struct Registry {
    // All overlapping live objects remain represented. This is the only
    // ownership state; by_object is an index, not a second registry.
    allocations: BTreeMap<(usize, u64), Allocation>,
    by_object: BTreeMap<usize, ObjectRef>,
    locks: BTreeMap<usize, WriteWindow>,
    lock_tracking_lost:bool,
    max_len: usize,
    next_generation: u64,
    // Reservation provenance, not another ownership authority.
    reservations: BTreeMap<usize, Span>,
    pub(crate) graphics: crate::semantic_heap::Graphics,
    #[cfg(windows)]
    pieces:Option<crate::semantic_pieces::native::NativeBook>,
}

impl Registry {
    fn next(&mut self) -> u64 {
        // Never allow an old proof to become valid through wraparound.
        self.next_generation = self.next_generation.checked_add(1)
            .expect("semantic memory generation exhausted");
        self.next_generation
    }

    fn key(&self, object: usize) -> Option<(usize, u64)> {
        self.by_object.get(&object).map(|r|r.key)
    }

    pub(crate) fn object_span(&self,object:usize)->Option<Span>{
        Some(self.by_object.get(&object)?.span)
    }

    pub(crate) fn object_lock_span(&self,object:usize)->Option<Span>{
        Some(self.by_object.get(&object)?.lock_span)
    }

    pub(crate) fn object_dynamic_lock(&self,object:usize)->bool{
        self.by_object.get(&object).is_some_and(|o|o.dynamic_lock)
    }

    fn accepts_object_lock(&self,object:usize,span:Span,mode:u8)->bool{
        let Some(o)=self.by_object.get(&object)else{return false;};
        if !o.lock_span.contains(span){return false;}
        if o.dynamic_lock{return span.len()==o.span.len();}
        !matches!(mode,4|5) || o.lock_span==span
    }

    pub fn version(&self, object: usize) -> Option<Version> {
        self.allocations.get(&self.key(object)?).map(|a| a.version)
    }

    // Adapt Mandy's ordered overlap search. Overlapping aliases are kept,
    // so the maximum live allocation length bounds the backward search.
    // This runs on lifecycle events, never as a refresh-discovery pass.
    fn overlapping_keys(&self,span:Span)->impl Iterator<Item=(usize,u64)>+'_{
        let low=span.start.saturating_sub(self.max_len);
        self.allocations.range((low,0)..(span.end,0))
            .filter(move |(_,a)|a.version.span.overlaps(span))
            .map(|(&key,_)|key)
    }

    // Only mutation paths need to detach the keys from the registry.
    fn overlapping(&self,span:Span)->Vec<(usize,u64)>{
        self.overlapping_keys(span).collect()
    }

    fn make_legacy(&mut self, key: (usize, u64)) {
        #[cfg(windows)]
        if let Some(book)=self.pieces.as_mut(){book.revoke_lifetime(key.1);}
        let generation = self.next();
        if let Some(a) = self.allocations.get_mut(&key) {
            a.eligible = false;
            a.version.owner = Ownership::Legacy;
            a.version.generation = generation;
        }
    }

    pub fn invalidate_object(&mut self, object: usize) {
        if let Some(key) = self.key(object) { self.make_legacy(key); }
    }

    pub fn invalidate_all(&mut self) {
        self.graphics.invalidate_all();
        self.reservations.clear();
        let keys: Vec<_> = self.allocations.keys().copied().collect();
        for key in keys { self.make_legacy(key); }
    }

    /// Only the exact write-combined reservation identified by Larp/Mandy
    /// #150 is admitted initially. Other memory stays unclassified.
    pub fn reserve(&mut self, span: Span, kind: u32, flags: u64, protect: u32) {
        // Graphics parts can be adjacent or overlapping successful commits
        // inside a larger reservation; preserve the exact union.
        if flags == 0x27 { self.graphics.reserve(span); }
        else { self.graphics.forget(span); }
        self.invalidate_allocations(span);
        self.reservations.retain(|_, reservation| !reservation.overlaps(span));
        if (kind, flags, protect) == (0x2000_3000, 0x283, 0x2404) {
            self.reservations.insert(span.start, span);
        }
    }

    pub fn in_write_combined(&self, span: Span) -> bool {
        self.reservations.range(..=span.start).next_back()
            .is_some_and(|(_, reservation)| reservation.contains(span))
    }

    pub fn forget_reservations(&mut self, span: Span) {
        self.graphics.forget(span);
        self.invalidate_allocations(span);
        self.reservations.retain(|_, reservation| !reservation.overlaps(span));
    }

    /// A size-zero release means the complete underlying allocation. If
    /// its extent is not known, discard all classification conservatively.
    pub fn free_memory(&mut self, at: usize, len: usize) {
        if let Some(span) = Span::new(at, len) {
            self.forget_reservations(span);
        } else if len == 0 {
            if let Some(span) = self.reservations.get(&at).copied() {
                self.forget_reservations(span);
            } else {
                self.invalidate_all();
                self.reservations.clear();
            }
        } else {
            self.invalidate_all();
            self.reservations.clear();
        }
    }

    /// The caller must establish the reservation, allocation and CPU-write
    /// contract before setting eligible. Unknown/borrowed/GPU-write classes
    /// stay Legacy. An alias permanently invalidates both current lifetimes.
    pub(crate) fn can_admit_streamed(&self,object:usize,span:Span)->bool{
        let own=self.key(object);
        object!=0 && !self.lock_tracking_lost && self.overlapping_keys(span).all(|key|Some(key)==own)
            && !self.locks.values().any(|w|w.object==object || w.span.is_some_and(|s|s.overlaps(span)))
    }

    pub fn allocate(
        &mut self, object: usize, span: Span, eligible: bool, initialized: bool,
    ) -> Option<Version> {
        if object == 0 { return None; }
        self.release(object);
        let overlap = self.overlapping(span);
        let outstanding=self.locks.values().any(|w|w.object==object || w.span.is_some_and(|s|s.overlaps(span)));
        let eligible = eligible && overlap.is_empty() && !outstanding && !self.lock_tracking_lost;
        for key in overlap { self.make_legacy(key); }
        let lifetime = self.next();
        let owner = if !eligible { Ownership::Legacy }
            else if initialized { Ownership::Immutable }
            else { Ownership::CpuMutable };
        let version = Version { object, span, lifetime, generation: lifetime, owner };
        self.max_len = self.max_len.max(span.end - span.start);
        let key=(span.start,lifetime);
        self.allocations.insert(key, Allocation {
            version, eligible, open_writes: 0, owners:1,
            #[cfg(windows)]
            storage_write:false,
        });
        self.by_object.insert(object,ObjectRef{key,span,lock_span:span,dynamic_lock:false});
        Some(version)
    }

    /// Invalidate before the engine or layer is allowed to write through
    /// an unknown route, or before releasing/reusing underlying memory.
    pub fn invalidate(&mut self, span: Span) {
        self.graphics.invalidate(span);
        self.invalidate_allocations(span);
    }

    pub(crate) fn legacy_gpu_write(&mut self,span:Span) {
        self.graphics.legacy_gpu_write(span);
        self.invalidate_allocations(span);
    }

    fn invalidate_allocations(&mut self, span: Span) {
        for key in self.overlapping(span) { self.make_legacy(key); }
    }

    /// One proved native alias shares the original allocation lifetime.
    /// Ordinary overlapping CPU objects still go through allocate(), which
    /// invalidates both groups. An alias is never a second generation.
    #[cfg(any(windows,test))]
    pub(crate) fn attach_alias_owner(&mut self,object:usize,version:Version,span:Span)->bool{
        self.attach_alias_owner_with_lock(object,version,span,span)
    }

    #[cfg(any(windows,test))]
    fn attach_alias_owner_with_lock(&mut self,object:usize,version:Version,span:Span,lock_span:Span)->bool{
        self.attach_alias_owner_with_range(object,version,span,lock_span,false)
    }

    #[cfg(any(windows,test))]
    fn attach_alias_owner_with_range(&mut self,object:usize,version:Version,span:Span,lock_span:Span,dynamic_lock:bool)->bool{
        if object==0 || self.lock_tracking_lost || self.by_object.contains_key(&object) ||
            !self.current(version) || !version.span.contains(span) || !version.span.contains(lock_span) ||
            (if dynamic_lock{lock_span.start()!=span.start() || lock_span.len()<span.len()}else{span.len()!=lock_span.len()}) ||
            !matches!(version.owner,Ownership::Immutable|Ownership::GpuMutable) ||
            self.locks.values().any(|w|w.object==object || w.span.is_some_and(|s|s.overlaps(span) || s.overlaps(lock_span))){return false;}
        let key=(version.span.start,version.lifetime);
        let a=self.allocations.get_mut(&key).expect("current lifetime");
        if !a.eligible || a.open_writes!=0{return false;}
        #[cfg(windows)]
        if a.storage_write{return false;}
        let Some(owners)=a.owners.checked_add(1)else{return false;};
        a.owners=owners;
        self.by_object.insert(object,ObjectRef{key,span,lock_span,dynamic_lock});
        true
    }

    pub fn release(&mut self, object: usize) {
        let Some(owner)=self.by_object.remove(&object)else{return;};
        let key=owner.key;
        let a=self.allocations.get_mut(&key).expect("indexed allocation");
        assert!(a.owners>0);
        a.owners-=1;
        if a.owners!=0{
            // A released alias cannot complete an outstanding write.
            if self.locks.values().any(|w|w.object==object){self.make_legacy(key);}
            return;
        }
        #[cfg(windows)]
        if let Some(book)=self.pieces.as_mut(){book.revoke_lifetime(key.1);}
        let a=self.allocations.remove(&key).expect("last owner");
        // Buffer object lifetime is not the lifetime of the fed graphics
        // reservation. Real remap/free events revoke the persistent replica.
        if !self.graphics.covered(a.version.span){self.graphics.invalidate(a.version.span);}
        // Keep unresolved lock records until their actual close.
    }

    /// A reused live lock record cannot identify which close belongs to
    /// which lifetime. Disable immutable classification for the process;
    /// retain legacy behavior rather than guessing or recycling a token.
    fn lose_lock_tracking(&mut self) {
        if self.lock_tracking_lost {return;}
        self.lock_tracking_lost=true;
        self.locks.clear();
        let keys:Vec<_>=self.allocations.keys().copied().collect();
        for key in keys {self.make_legacy(key);}
    }

    /// The parts record has no length. Revoke complete known allocations
    /// containing that address, including shifted aliases of their extents.
    /// If there is no matching object, revoke the containing WC reservation's
    /// classifications, not merely one byte of unknown provenance.
    pub(crate) fn release_parts(&mut self,at:usize) {
        let Some(point)=Span::new(at,1) else {return;};
        let keys=self.overlapping(point);
        let mut spans:Vec<_>=keys.iter().map(|k|self.allocations[k].version.span).collect();
        if spans.is_empty() {
            if let Some((_,s))=self.reservations.range(..=at).next_back()
                && s.contains(point) {spans.push(*s);}
        }
        if spans.is_empty(){spans.push(point);}
        for span in spans {self.invalidate(span);}
    }

    /// Track every successful lock, including unqualified modes and ranges.
    /// Only a complete exclusive write can certify a generation.
    pub fn lock_open(&mut self, lock:usize,object:usize,span:Span,mode:u8) {
        self.lock_open_fields(lock,object,Some(span),mode);
    }

    pub(crate) fn lock_open_fields(&mut self,lock:usize,object:usize,span:Option<Span>,mode:u8) {
        if lock==0 || self.lock_tracking_lost || self.locks.contains_key(&lock) || self.locks.len()>=65_536 {
            self.lose_lock_tracking();
            if let Some(span)=span {self.invalidate(span);}
            self.invalidate_object(object);
            return;
        }
        // Generation zero is an observed but unqualified open. A later
        // close cannot silently turn it into a valid write window.
        self.locks.insert(lock,WriteWindow{object,lifetime:0,generation:0,span,prior_owner:Ownership::Legacy,mode,prepared:false});
        let Some(span)=span else {self.invalidate_object(object);return;};
        let Some(key)=self.key(object) else {self.invalidate(span);return;};
        let a=self.allocations[&key];
        #[cfg(windows)]
        let preserve=self.pieces.as_ref().is_some_and(|book|book.existing_default(a.version).is_some());
        #[cfg(not(windows))]
        let preserve=false;
        let exact=if preserve{self.accepts_object_lock(object,span,mode)}else{a.version.span==span};
        if !a.eligible || !(mode==2 || (preserve && matches!(mode,3..=5))) || !exact
            || a.open_writes!=0 || !self.overlapping_keys(span).eq(std::iter::once(key)) {
            self.invalidate(span);
            self.make_legacy(key);
            return;
        }
        #[cfg(windows)]
        if !preserve && let Some(book)=self.pieces.as_mut(){book.revoke_lifetime(a.version.lifetime);}
        // A known DEFAULT placement stays reserved, but its old version
        // cannot be looked up while the title's CPU write is open.
        let prior_owner=a.version.owner;
        let generation=self.next();
        let a=self.allocations.get_mut(&key).expect("live allocation");
        a.version.generation=generation;
        a.version.owner=Ownership::CpuMutable;
        a.open_writes=1;
        self.locks.insert(lock,WriteWindow{object,lifetime:a.version.lifetime,generation,span:Some(span),prior_owner,mode,prepared:false});
    }

    pub fn lock_close(&mut self,lock:usize,object:usize,span:Span) {
        self.lock_close_fields(lock,object,Some(span),2);
    }

    pub(crate) fn lock_close_fields(&mut self,lock:usize,object:usize,span:Option<Span>,mode:u8) {
        let Some(window)=self.locks.remove(&lock) else {
            if let Some(span)=span {self.invalidate(span);}
            self.invalidate_object(object);
            return;
        };
        if window.object!=object || window.span!=span {
            // A mismatched close may not retire the actual outstanding open.
            self.lose_lock_tracking();
        }
        let key=self.key(window.object);
        let valid=key.is_some_and(|key| {
            let a=self.allocations[&key];
            mode==window.mode && matches!(mode,1..=5) && window.generation!=0 && window.object==object
                && window.span==span && a.version.lifetime==window.lifetime
                && a.version.generation==window.generation && a.eligible && a.open_writes==1
        });
        if !valid {
            if let Some(s)=window.span {self.invalidate(s);}
            if let Some(s)=span {self.invalidate(s);}
            self.invalidate_object(window.object);
            self.invalidate_object(object);
            return;
        }
        if mode==1{
            self.allocations.get_mut(&key.expect("validated read lock")).unwrap().open_writes=0;
            return;
        }
        let generation=self.next();
        let a=self.allocations.get_mut(&key.expect("validated lock identity")).expect("live allocation");
        a.open_writes=0;
        a.version.owner=if window.prior_owner==Ownership::GpuMutable{Ownership::GpuMutable}else{Ownership::Immutable};
        a.version.generation=generation;
    }

    // Modes are pinned in the reference wcheap::Lock ABI: 1 read,
    // 2 write, 3 read-write, 4 discard, 5 no-overwrite. The last two
    // use exact full-object extent; no-overwrite keeps prior bytes.
    #[cfg(windows)]
    pub(crate) fn can_begin_native_lock(&self,lock:usize,object:usize,span:Span,mode:u8,version:Version)->bool{
        if lock==0 || !matches!(mode,1..=5) || self.lock_tracking_lost ||
            self.locks.contains_key(&lock) || self.locks.len()>=65_536 ||
            !self.piece_readback_allowed(version) || self.version(object)!=Some(version) ||
            !self.accepts_object_lock(object,span,mode){return false;}
        let Some(key)=self.key(object)else{return false;};
        self.overlapping_keys(span).eq(std::iter::once(key)) &&
            self.pieces.as_ref().is_some_and(|b|b.existing_default(version).is_some())
    }

    #[cfg(windows)]
    pub(crate) fn begin_native_lock(&mut self,lock:usize,object:usize,span:Span,mode:u8,version:Version)->bool{
        if !self.can_begin_native_lock(lock,object,span,mode,version){return false;}
        let key=self.key(object).expect("preflighted lock object");
        if mode==1{
            self.allocations.get_mut(&key).unwrap().open_writes=1;
            self.locks.insert(lock,WriteWindow{object,lifetime:version.lifetime,generation:version.generation,
                span:Some(span),prior_owner:version.owner,mode,prepared:true});
        }else{
            self.lock_open_fields(lock,object,Some(span),mode);
            let Some(w)=self.locks.get_mut(&lock)else{return false;};
            if w.generation==0{return false;}
            w.prepared=true;
        }
        true
    }

    #[cfg(windows)]
    pub(crate) fn confirm_native_lock(&mut self,lock:usize,object:usize,span:Option<Span>,mode:u8)->bool{
        let Some(w)=self.locks.get_mut(&lock)else{return false;};
        if !w.prepared{return false;}
        assert!(w.object==object && w.span==span && w.mode==mode,"native lock ABI changed after preparation");
        w.prepared=false;
        true
    }

    #[cfg(windows)]
    pub(crate) fn piece_unlock_plan(&self,lock:usize,object:usize,span:Option<Span>,mode:u8)->Option<(Version,Span,bool)>{
        let span=span?;
        let w=self.locks.get(&lock)?;
        let a=self.allocations.get(&self.key(object)?)?;
        if !matches!(mode,2..=5) || w.mode!=mode || w.object!=object || w.span!=Some(span) || w.generation==0
            || w.lifetime!=a.version.lifetime || w.generation!=a.version.generation
            || a.open_writes!=1 || !a.eligible || !a.version.span.contains(span)
            || a.version.owner!=Ownership::CpuMutable{return None;}
        let book=self.pieces.as_ref()?;
        let old=book.prior_default(a.version)?;
        Some((old,span,book.needs_staging(span.len())))
    }

    /// Some(false) asks the caller to reserve an arena outside the lock.
    /// None is an invalidated or failed announced write, never success.
    #[cfg(windows)]
    pub(crate) fn close_piece_lock(&mut self,lock:usize,old:Version,span:Span,
        arena:Option<crate::host::send::EventStaging>)->Option<bool>{
        let w=self.locks.get(&lock)?;
        let (object,mode)=(w.object,w.mode);
        let (current,range,needs)=self.piece_unlock_plan(lock,object,Some(span),mode)?;
        if current!=old || range!=span{return None;}
        if needs && arena.is_none(){return Some(false);}
        self.lock_close_fields(lock,object,Some(span),mode);
        let next=self.version(object)?;
        if next.owner!=old.owner || next.lifetime!=old.lifetime{return None;}
        if !self.pieces.as_mut()?.queue_fill(old,next,span,arena){return None;}
        Some(true)
    }

    #[cfg(windows)]
    pub(crate) fn open_pieces(&mut self,base:u64,slots:u32)->bool {
        if self.pieces.is_some(){return false;}
        self.pieces=crate::semantic_pieces::native::NativeBook::new(base,slots);
        self.pieces.is_some()
    }

    #[cfg(windows)]
    pub(crate) fn holds_piece(&self,address:u64,len:usize)->bool {
        self.pieces.as_ref().is_some_and(|book|book.holds(address,len))
    }

    #[cfg(windows)]
    pub(crate) fn piece_overlaps(&self,address:u64,len:usize)->bool {
        self.pieces.as_ref().is_some_and(|book|book.overlaps(address,len))
    }

    #[cfg(windows)]
    pub(crate) fn piece_view(&self,address:u64,len:usize)->Option<crate::semantic_pieces::native::View> {
        self.pieces.as_ref()?.view(self,address,len)
    }

    // Resolve a system-address value operation only when one published
    // DEFAULT placement owns the complete interval. No ambiguous aliases,
    // straddling values or revoked generations may use the legacy path.
    #[cfg(windows)]
    pub(crate) fn native_value_address(&self,span:Span)->Result<Option<(u64,u64)>,()>{
        let Some(book)=self.pieces.as_ref()else{return Ok(None);};
        let mut found=None;
        for key in self.overlapping_keys(span){
            let v=self.allocations[&key].version;
            if !book.has_published_lifetime(v.lifetime){continue;}
            if found.is_some() || !v.span.contains(span) || !book.exact_cpu_fill_lifetime(v){
                return Err(());
            }
            let base=book.existing_default(v).ok_or(())?;
            let address=base.checked_add((span.start()-v.span.start()) as u64).ok_or(())?;
            let view=self.piece_view(address,span.len()).ok_or(())?;
            if view.system!=span.start() || view.version!=v{return Err(());}
            found=Some((address,v.lifetime));
        }
        Ok(found)
    }

    #[cfg(windows)]
    pub(crate) fn piece_directory_revision(&self)->u64{self.pieces.as_ref().map_or(0,|b|b.directory_revision())}

    #[cfg(windows)]
    pub(crate) fn piece_directory(&mut self,reader:bool,known:u64)->Option<(Option<std::sync::Arc<crate::semantic_pieces::DirectoryReader>>,u64,Option<Vec<crate::semantic_pieces::native::DirectorySlot>>)> {
        let book=self.pieces.as_mut()?;
        let lease=reader.then(||book.directory_reader());
        let revision=book.directory_revision();
        let slots=(known!=revision).then(||book.directory_slots());
        Some((lease,revision,slots))
    }

    #[cfg(windows)]
    pub(crate) fn piece_tail(&self,address:u64)->Option<crate::semantic_pieces::native::View>{
        self.pieces.as_ref()?.tail(self,address)
    }

    #[cfg(windows)]
    pub(crate) fn piece_alias_source(&self,object:usize,len:usize)->Option<u64>{
        let v=self.version(object)?;
        let own=self.object_span(object)?;
        let span=Span::new(own.start,len)?;
        if !own.contains(span){return None;}
        let address=self.pieces.as_ref()?.existing_default(v)?;
        address.checked_add((span.start-v.span.start) as u64)
    }

    #[cfg(windows)]
    pub(crate) fn attach_piece_alias(&mut self,object:usize,address:u64,len:usize)->Option<(Version,Span)>{
        self.attach_piece_alias_offset(object,address,len,0)
    }

    #[cfg(windows)]
    pub(crate) fn attach_piece_alias_offset(&mut self,object:usize,address:u64,len:usize,offset:usize)->Option<(Version,Span)>{
        let book=self.pieces.as_ref()?;
        // Both the GPU resource view and the offset CPU lock must fit
        // inside the same existing placement. No expansion of ownership.
        let version=book.writer_version(self,address,len.checked_add(offset)?)?;
        let view=book.view(self,address,len)?;
        let span=Span::new(view.system,len)?;
        let lock_span=Span::new(view.system.checked_add(offset)?,len)?;
        self.attach_alias_owner_with_lock(object,version,span,lock_span).then_some((version,span))
    }

    // Reference format-44 uses a byte offset from the lock record,
    // not the static header offset. Bound every future lock to the
    // tail of the same original native allocation.
    #[cfg(windows)]
    pub(crate) fn attach_piece_alias_dynamic(&mut self,object:usize,address:u64,len:usize)->Option<(Version,Span)>{
        let book=self.pieces.as_ref()?;
        let version=book.writer_version(self,address,len)?;
        let view=book.view(self,address,len)?;
        let span=Span::new(view.system,len)?;
        let allowed=Span::new(view.system,version.span.end().checked_sub(view.system)?)?;
        self.attach_alias_owner_with_range(object,version,span,allowed,true).then_some((version,span))
    }

    #[cfg(windows)]
    pub(crate) fn declare_piece_writer(&mut self,address:u64,len:usize)->Option<crate::semantic_pieces::native::View>{
        let old=self.pieces.as_ref()?.writer_version(self,address,len)?;
        let key=(old.span.start,old.lifetime);
        if self.allocations[&key].open_writes!=0 || self.allocations[&key].storage_write{return None;}
        if old.owner==Ownership::GpuMutable{return self.piece_view(address,len);}
        let next=Version{owner:Ownership::GpuMutable,generation:self.next(),..old};
        if !self.pieces.as_mut()?.declare_writer(old,next){return None;}
        self.allocations.get_mut(&key)?.version=next;
        self.piece_view(address,len)
    }

    #[cfg(windows)]
    pub(crate) fn declare_piece_directory_writer(&mut self,address:u64,len:usize)->Option<crate::semantic_pieces::native::View>{
        // The native directory claim is only for the already validated
        // exact tail of this current GPU producer.
        if self.piece_tail(address)?.len!=len{return None;}
        let view=self.declare_piece_writer(address,len)?;
        self.pieces.as_mut()?.mark_directory_writer(address,len)?;
        Some(view)
    }

    #[cfg(windows)]
    pub(crate) fn piece_upload_needs_staging(&self,version:Version)->Option<bool>{
        if !self.current(version) || version.owner!=Ownership::Immutable{return None;}
        let book=self.pieces.as_ref()?;
        Some(book.existing_default(version).is_none() && book.needs_staging(version.span.len().checked_next_multiple_of(256)?))
    }

    #[cfg(windows)]
    pub(crate) fn queue_piece_upload(&mut self,host:&crate::host::Host,version:Version,arena:Option<crate::host::send::EventStaging>)->Option<u64>{
        let mut book=self.pieces.take()?;
        let result=book.queue_piece(host,self,version,arena);
        self.pieces=Some(book);
        result
    }

    #[cfg(windows)]
    pub(crate) fn storage_overlaps_piece(&self,span:Span)->bool{
        self.has_published_piece_overlap(span)
    }

    #[cfg(windows)]
    pub(crate) fn begin_piece_storage(&mut self,span:Span)->Option<Vec<(Version,Span)>>{
        let targets=self.native_cpu_copy_targets(span)?;
        let keys=self.overlapping(span);
        self.graphics.invalidate(span);
        for key in keys{
            if targets.iter().any(|(v,_)|key==(v.span.start(),v.lifetime)){
                self.allocations.get_mut(&key).unwrap().storage_write=true;
            }else{
                self.make_legacy(key);
            }
        }
        Some(targets)
    }

    #[cfg(windows)]
    pub(crate) fn storage_version(&self,old:Version)->Result<Option<Version>,()>{
        let Some(a)=self.allocations.get(&(old.span.start(),old.lifetime))else{return Ok(None);};
        if !a.storage_write || !a.eligible || a.open_writes!=0 ||
            !self.pieces.as_ref().is_some_and(|book|book.exact_cpu_fill_lifetime(a.version)){
            return Err(());
        }
        Ok(Some(a.version))
    }

    #[cfg(windows)]
    pub(crate) fn storage_fill_targets(&self,targets:&[(Version,Span)])->Option<Vec<(Version,Span)>>{
        let mut live=Vec::new();
        for &(old,span) in targets{
            if let Some(current)=self.storage_version(old).ok()?{
                if !current.span.contains(span){return None;}
                live.push((current,span));
            }
        }
        Some(live)
    }

    #[cfg(windows)]
    pub(crate) fn queue_piece_storage_batch(&mut self,targets:&[(Version,Span)],live:&[(Version,Span)],
        arena:crate::host::send::EventStaging)->bool{
        if self.storage_fill_targets(targets).as_deref()!=Some(live){return false;}
        if live.is_empty(){return true;}
        self.capture_piece_fill_batch(live,arena)
    }

    #[cfg(windows)]
    pub(crate) fn end_piece_storage(&mut self,old:Version,ok:bool){
        let key=(old.span.start(),old.lifetime);
        if let Some(a)=self.allocations.get_mut(&key){
            a.storage_write=false;
            if !ok{self.make_legacy(key);}
        }
    }

    #[cfg(windows)]
    pub(crate) fn piece_readback_allowed(&self,v:Version)->bool{
        self.allocations.get(&(v.span.start(),v.lifetime)).is_some_and(|a|
            a.version==v && a.eligible && a.open_writes==0 && !a.storage_write)
    }

    #[cfg(windows)]
    pub(crate) fn piece_cpu_readable(&self,v:Version)->bool{
        self.allocations.get(&(v.span.start(),v.lifetime))
            .is_some_and(|a|a.version.owner==Ownership::Immutable && !a.storage_write && a.open_writes==0)
    }

    #[cfg(windows)]
    pub(crate) fn has_published_piece_overlap(&self,span:Span)->bool{
        let Some(book)=self.pieces.as_ref()else{return false;};
        self.overlapping_keys(span).any(|key|
            book.has_published_lifetime(self.allocations[&key].version.lifetime))
    }

    // Raw GPU readback landing may overlap an existing native Piece's
    // system backing. Exact default placement only; an open lock, storage
    // producer, or mapped GPU_UPLOAD alias must not be silently revoked.
    #[cfg(windows)]
    pub(crate) fn native_cpu_copy_targets(&self,span:Span)->Option<Vec<(Version,Span)>>{
        let mut targets=Vec::new();
        let Some(book)=self.pieces.as_ref()else{return Some(targets);};
        for key in self.overlapping_keys(span){
            let a=self.allocations[&key];
            let v=a.version;
            if !book.has_published_lifetime(v.lifetime){continue;}
            if !a.eligible || a.open_writes!=0 || a.storage_write ||
                !matches!(v.owner,Ownership::Immutable|Ownership::GpuMutable) ||
                !book.exact_cpu_fill_lifetime(v){return None;}
            let from=span.start().max(v.span.start());
            let to=span.end().min(v.span.end());
            targets.push((v,Span::new(from,to-from)?));
        }
        Some(targets)
    }

    // Called with the destination mapping and recording-time ticket held.
    // Pre-captured GPU bytes, the CPU write, and new Piece generations are
    // one registry transaction: no new producer can see an intermediate view.
    #[cfg(windows)]
    pub(crate) fn land_native_cpu_copy(&mut self,span:Span,
        fills:Vec<(Version,Span,crate::host::send::StagedCapture)>,
        write:impl FnOnce()->bool)->bool{
        let Some(current)=self.native_cpu_copy_targets(span)else{return false;};
        if current.len()!=fills.len() || !current.iter().zip(&fills).all(|(&(v,r),(old,range,source))|
            v==*old && r==*range && source.len()==r.len()){return false;}
        if !fills.is_empty(){
            let Some(bytes)=fills.iter().try_fold(0usize,|sum,(_,range,_)|sum.checked_add(range.len()))else{return false;};
            if !self.pieces.as_mut().is_some_and(|book|book.reserve_fill_batch(bytes,fills.len())){
                return false;
            }
        }
        // Invalidate ordinary overlaps; the exact published Piece lifetimes
        // below retain their address and are advanced only after the write.
        self.graphics.invalidate(span);
        for key in self.overlapping(span){
            if !current.iter().any(|(v,_)|key==(v.span.start(),v.lifetime)){
                self.make_legacy(key);
            }
        }
        if !write(){self.invalidate(span);return false;}
        for (old,range,source) in fills{
            let next=Version{generation:self.next(),..old};
            assert!(self.pieces.as_mut().expect("preflighted book")
                .queue_fill_captured(old,next,range,source),"preflighted native copy publication");
            self.allocations.get_mut(&(old.span.start(),old.lifetime)).expect("live native copy target").version=next;
        }
        true
    }

    #[cfg(windows)]
    pub(crate) fn mapped_piece_views(&self,wanted:Option<&std::collections::BTreeSet<usize>>)
        ->Vec<crate::semantic_pieces::native::View>{
        self.pieces.as_ref().map_or_else(Vec::new,|book|book.mapped_views(self,wanted))
    }

    // All captures were obtained from stable CPU mappings before the GPU
    // consumer. Validate every target and reserve capacity before publishing
    // any generation; overlapping Map aliases retain the same placement.
    #[cfg(windows)]
    pub(crate) fn queue_persistent_map_writes(&mut self,
        writes:Vec<(crate::semantic_pieces::native::View,u64,Span,Vec<u8>,crate::host::send::StagedCapture)>)->bool{
        for (view,stamp,span,bytes,source) in &writes{
            let exact=self.pieces.as_ref().and_then(|book|book.existing_default(view.version))
                .and_then(|address|self.piece_view(address,view.len))
                .is_some_and(|current|current.same_view(view) && current.version==view.version);
            if !exact || !self.current(view.version) || !view.binding.mapped_stamp_current(*stamp) ||
                self.native_cpu_copy_targets(*span).as_deref()!=Some(&[(view.version,*span)][..]) ||
                bytes.len()!=span.len() || source.len()!=span.len(){return false;}
        }
        let Some(bytes)=writes.iter().try_fold(0usize,|sum,(_,_,span,_,_)|sum.checked_add(span.len()))else{return false;};
        if !self.pieces.as_mut().is_some_and(|book|book.reserve_fill_batch(bytes,writes.len())){return false;}
        for (view,_,span,bytes,source) in writes{
            let key=(view.version.span.start(),view.version.lifetime);
            let old=self.allocations[&key].version;
            let next=Version{generation:self.next(),..old};
            assert!(self.pieces.as_mut().expect("preflighted map writes")
                .queue_fill_captured(old,next,span,source),"preflighted persistent Map publication");
            self.allocations.get_mut(&key).expect("live map write").version=next;
            view.binding.mapped_published(span,&bytes);
        }
        true
    }

    // Capture every intersection of a multi-Piece title fill before
    // publishing any generation. The caller holds stable_mapping and
    // the registry lock; an unreadable later span cannot partially commit.
    #[cfg(windows)]
    pub(crate) fn queue_piece_fill_batch(&mut self,span:Span,targets:&[(Version,Span)],
        arena:crate::host::send::EventStaging)->bool{
        if targets.len()<2 || self.native_cpu_copy_targets(span).as_deref()!=Some(targets){return false;}
        self.capture_piece_fill_batch(targets,arena)
    }

    #[cfg(windows)]
    fn capture_piece_fill_batch(&mut self,targets:&[(Version,Span)],
        mut arena:crate::host::send::EventStaging)->bool{
        let Some(bytes)=targets.iter().try_fold(0usize,|sum,(_,range)|sum.checked_add(range.len()))else{return false;};
        let Some(book)=self.pieces.as_mut()else{return false;};
        if !book.reserve_fill_batch(bytes,targets.len()){return false;}
        let mut captured=Vec::new();
        if captured.try_reserve_exact(targets.len()).is_err(){return false;}
        for &(old,range) in targets{
            let Some(source)=arena.capture(range.start(),range.len()).ok().flatten()else{return false;};
            captured.push((old,range,source));
        }
        // Every target and capacity was preflighted in the same lock.
        for (old,range,source) in captured{
            let next=Version{generation:self.next(),..old};
            assert!(self.pieces.as_mut().expect("preflighted book")
                .queue_fill_captured(old,next,range,source),"preflighted title fill batch");
            self.allocations.get_mut(&(old.span.start(),old.lifetime)).expect("live fill target").version=next;
        }
        true
    }

    #[cfg(windows)]
    pub(crate) fn piece_fill_needs_staging(&self,old:Version,span:Span)->Option<bool>{
        if !self.current(old) || !old.span.contains(span){return None;}
        let book=self.pieces.as_ref()?;book.existing_default(old)?;
        Some(book.needs_staging(span.len()))
    }

    #[cfg(windows)]
    pub(crate) fn queue_piece_fill(&mut self,announced:Span,old:Version,span:Span,arena:Option<crate::host::send::EventStaging>)->bool{
        if self.native_cpu_copy_targets(announced).as_deref()!=Some(&[(old,span)][..]){return false;}
        self.queue_piece_fill_inner(old,span,arena)
    }

    #[cfg(windows)]
    pub(crate) fn queue_piece_storage_fill(&mut self,old:Version,span:Span,arena:Option<crate::host::send::EventStaging>)->bool{
        let Ok(Some(current))=self.storage_version(old)else{return false;};
        self.queue_piece_fill_inner(current,span,arena)
    }

    #[cfg(windows)]
    fn queue_piece_fill_inner(&mut self,old:Version,span:Span,arena:Option<crate::host::send::EventStaging>)->bool{
        let key=(old.span.start,old.lifetime);
        if self.allocations[&key].open_writes!=0{return false;}
        let next=Version{generation:self.next(),..old};
        let Some(book)=self.pieces.as_mut()else{return false;};
        if !book.queue_fill(old,next,span,arena){return false;}
        self.allocations.get_mut(&key).expect("live piece generation").version=next;
        true
    }

    #[cfg(windows)]
    pub(crate) fn take_piece_uploads(&mut self)->Vec<crate::semantic_pieces::native::PieceUpload>{
        self.pieces.as_mut().map_or_else(Vec::new,|book|book.take_uploads())
    }

    #[cfg(windows)]
    pub(crate) unsafe fn make_mapped_piece(&mut self,host:&crate::host::Host,object:usize)->Option<u64> {
        let version=self.version(object)?;
        // the single registry lock protects the proof and publication;
        // only callers with full title event coverage may request a piece.
        let mut book=self.pieces.take()?;
        let result=unsafe{book.make_mapped(host,self,version)}.map(|p|p.address);
        self.pieces=Some(book);
        result
    }

    #[cfg(windows)]
    pub(crate) fn maintain_pieces(&mut self,host:&crate::host::Host) {
        if let Some(book)=self.pieces.as_mut(){book.maintain(host);}
    }

    /// Validate exact identity, ownership and current generation. A snapshot
    /// is not permission to skip synchronization without submission ordering.
    pub fn current(&self, version: Version) -> bool {
        self.allocations.get(&(version.span.start,version.lifetime)).is_some_and(|a|a.version==version)
    }
}

#[cfg(test)]
mod concurrent_ownership_tests {
    use super::*;
    use std::sync::{Mutex,Barrier};

    #[test]
    fn concurrent_locks_on_same_resource_cannot_recertify_old_generation(){
        let span=Span::new(0x10000,4096).unwrap();
        let mut r=Registry::default();
        let old=r.allocate(1,span,true,true).unwrap();
        let r=Mutex::new(r);
        let gate=Barrier::new(2);
        std::thread::scope(|scope|{
            for lock in [1,2]{
                let r=&r;let gate=&gate;
                scope.spawn(move||{
                    r.lock().unwrap().lock_open(lock,1,span,2);
                    gate.wait();
                    assert!(!r.lock().unwrap().current(old));
                    r.lock().unwrap().lock_close(lock,1,span);
                });
            }
        });
        assert_eq!(r.lock().unwrap().version(1).unwrap().owner,Ownership::Legacy);
    }

    #[test]
    fn remap_between_same_resource_open_and_close_never_publishes_stale_bytes(){
        let span=Span::new(0x10000,4096).unwrap();
        let mut r=Registry::default();
        let old=r.allocate(1,span,true,true).unwrap();
        let r=Mutex::new(r);let gate=Barrier::new(2);
        std::thread::scope(|scope|{
            let r=&r;let gate=&gate;
            scope.spawn(move||{
                r.lock().unwrap().lock_open(1,1,span,2);
                gate.wait();gate.wait();
                r.lock().unwrap().lock_close(1,1,span);
            });
            gate.wait();
            {let mut r=r.lock().unwrap();r.forget_reservations(span);assert!(!r.current(old));}
            gate.wait();
        });
        assert_eq!(r.lock().unwrap().version(1).unwrap().owner,Ownership::Legacy);
    }
}

/// Per-replica copied intervals, not a source of ownership. Adapted from
/// Mandy Held/missing and BTD's adjacent sparse epoch coverage. Commit a
/// range only after the backend has successfully established its contents.
#[derive(Default)]
pub struct ReplicaCoverage {
    version: Option<Version>,
    parts: Vec<Span>,
}

impl ReplicaCoverage {
    pub fn reset(&mut self, version: Version) {
        if self.version != Some(version) {
            self.version = Some(version);
            self.parts.clear();
        }
    }

    pub fn mark(&mut self, registry: &Registry, version: Version, span: Span) -> bool {
        if self.version != Some(version) || version.owner != Ownership::Immutable
            || !registry.current(version) || !version.span.contains(span) {
            return false;
        }
        self.parts.push(span);
        self.parts.sort_unstable_by_key(|s| s.start);
        let mut joined: Vec<Span> = Vec::with_capacity(self.parts.len());
        for part in self.parts.drain(..) {
            match joined.last_mut() {
                Some(last) if part.start <= last.end => last.end = last.end.max(part.end),
                _ => joined.push(part),
            }
        }
        self.parts = joined;
        true
    }

    pub fn covers(&self, registry: &Registry, version: Version, span: Span) -> bool {
        self.version == Some(version) && version.owner == Ownership::Immutable
            && registry.current(version) && version.span.contains(span)
            && self.parts.iter().any(|p| p.contains(span))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(start: usize, len: usize) -> Span { Span::new(start, len).unwrap() }

    #[test]
    fn exact_generation_and_sparse_coverage() {
        let mut r = Registry::default();
        let mut c = ReplicaCoverage::default();
        let old = r.allocate(1, s(100, 100), true, true).unwrap();
        c.reset(old);
        assert!(c.mark(&r, old, s(100, 20)));
        assert!(c.mark(&r, old, s(140, 60)));
        assert!(!c.covers(&r, old, s(100, 100)));
        assert!(c.mark(&r, old, s(120, 20)));
        assert!(c.covers(&r, old, s(100, 100)));
        r.lock_open(5, 1, s(100, 100), 2);
        assert_eq!(r.version(1).unwrap().owner, Ownership::CpuMutable);
        assert!(!c.covers(&r, old, s(100, 100)));
        r.lock_close(5, 1, s(100, 100));
        let next = r.version(1).unwrap();
        assert_eq!(next.owner, Ownership::Immutable);
        assert_eq!(next.lifetime, old.lifetime);
        assert_ne!(next.generation, old.generation);
        c.reset(next);
        assert!(!c.mark(&r, old, s(100, 100)));
        assert!(!c.covers(&r, next, s(100, 100)));
    }

    #[test]
    fn alias_and_release_never_resurrect_stale_proofs() {
        let mut r = Registry::default();
        let mut c = ReplicaCoverage::default();
        let old = r.allocate(1, s(100, 100), true, true).unwrap();
        c.reset(old);
        assert!(c.mark(&r, old, old.span));
        let alias = r.allocate(2, s(110, 10), false, false).unwrap();
        assert_eq!(alias.owner, Ownership::Legacy);
        assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
        assert!(!c.covers(&r, old, old.span));
        r.release(1);
        let third = r.allocate(3, s(100, 100), true, true).unwrap();
        assert_eq!(third.owner, Ownership::Legacy);
        r.release(2);
        r.release(3);
        let new = r.allocate(1, old.span, true, true).unwrap();
        assert_ne!(new.lifetime, old.lifetime);
        assert!(!c.covers(&r, old, old.span));
    }

    #[test]
    fn partial_read_failed_and_overlapping_locks_are_not_final() {
        for (span, mode) in [(s(100, 10), 2), (s(100, 100), 1), (s(100, 100), 3)] {
            let mut r = Registry::default();
            r.allocate(1, s(100, 100), true, true);
            r.lock_open(5, 1, span, mode);
            r.lock_close(5, 1, span);
            assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
        }
        let mut r = Registry::default();
        r.allocate(1, s(100, 100), true, true);
        r.lock_close(5, 1, s(100, 100));
        assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
        r.allocate(1, s(100, 100), true, true);
        r.lock_open(5, 1, s(100, 100), 2);
        r.lock_open(6, 1, s(100, 100), 2);
        r.lock_close(5, 1, s(100, 100));
        r.lock_close(6, 1, s(100, 100));
        assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
    }

    #[test]
    fn invalidation_rejects_late_uploads_and_old_locks() {
        let mut r = Registry::default();
        let mut c = ReplicaCoverage::default();
        let first = r.allocate(1, s(100, 100), true, true).unwrap();
        c.reset(first);
        r.invalidate(s(199, 2));
        assert!(!c.mark(&r, first, first.span));
        r.allocate(1, first.span, true, true);
        r.lock_open(5, 1, first.span, 2);
        let fresh = r.allocate(1, first.span, true, true).unwrap();
        r.lock_close(5, 1, first.span);
        assert!(!r.current(fresh));
        assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
    }

    #[test]
    fn unresolved_lock_pointer_reuse_never_certifies_new_lifetime() {
        let mut r=Registry::default();
        r.allocate(1,s(100,100),true,true);
        r.lock_open(5,1,s(100,100),2);
        r.release(1);
        r.allocate(1,s(100,100),true,true);
        r.lock_open(5,1,s(100,100),2);
        r.lock_close(5,1,s(100,100));
        assert_eq!(r.version(1).unwrap().owner,Ownership::Legacy);
        r.allocate(2,s(300,100),true,true);
        r.lock_open(0,2,s(900,10),2);
        assert_eq!(r.version(2).unwrap().owner,Ownership::Legacy);
    }

    #[test]
    fn ambiguous_and_unqualified_locks_never_certify_reused_objects() {
        let mut r=Registry::default();
        r.allocate(1,s(100,100),true,true);
        r.lock_open(5,1,s(100,100),1);
        r.release(1);
        assert_eq!(r.allocate(2,s(120,50),true,true).unwrap().owner,Ownership::Legacy);
        r.lock_open(5,2,s(120,50),2);
        r.release(2);
        let next=r.allocate(3,s(300,100),true,true).unwrap();
        assert_eq!(next.owner,Ownership::Legacy);
        r.lock_open(5,3,next.span,2);
        r.lock_close(5,3,next.span);
        assert_eq!(r.version(3).unwrap().owner,Ownership::Legacy);
    }

    #[test]
    fn ordinary_nonwrite_close_retires_its_unqualified_token() {
        let mut r=Registry::default();
        r.allocate(1,s(100,100),true,true);
        r.lock_open(5,1,s(100,100),1);
        r.lock_close_fields(5,1,Some(s(100,100)),1);
        r.release(1);
        let next=r.allocate(2,s(100,100),true,true).unwrap();
        assert_eq!(next.owner,Ownership::Immutable);
        r.lock_open(5,2,next.span,2);
        r.lock_close(5,2,next.span);
        assert_eq!(r.version(2).unwrap().owner,Ownership::Immutable);
    }

    #[test]
    fn unknown_parts_release_and_global_invalidation_revoke_reservation_proof() {
        let mut r=Registry::default();
        r.reserve(s(100,1000),0x2000_3000,0x283,0x2404);
        let v=r.allocate(1,s(200,20),true,true).unwrap();
        r.release_parts(150);
        assert!(!r.current(v));
        r.invalidate_all();
        assert!(!r.in_write_combined(v.span));
    }

    #[test]
    fn unknown_unlock_with_wrong_span_invalidates_named_object() {
        let mut r = Registry::default();
        let old = r.allocate(1, s(100, 100), true, true).unwrap();
        r.lock_close(77, 1, s(900, 10));
        assert!(!r.current(old));
        assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
    }

    #[test]
    fn reservation_release_and_reuse_invalidates_provenance() {
        let mut r = Registry::default();
        r.reserve(s(100, 1000), 0x2000_3000, 0x283, 0x2404);
        assert!(r.in_write_combined(s(200, 30)));
        assert!(!r.in_write_combined(s(1090, 30)));
        let old = r.allocate(1, s(200, 30), true, true).unwrap();
        r.free_memory(100, 0);
        assert!(!r.in_write_combined(old.span));
        assert!(!r.current(old));
        r.reserve(s(100, 1000), 0x2000_3000, 0x283, 0x2404);
        let fresh = r.allocate(1, old.span, true, true).unwrap();
        assert_ne!(fresh.lifetime, old.lifetime);
        r.free_memory(5000, 0);
        assert!(!r.current(fresh));
        assert!(!r.in_write_combined(fresh.span));
    }

    #[test]
    fn physical_alias_projection_is_exact_and_handles_shifted_views() {
        let v=s(0x10000,0x30000);
        assert_eq!(physical_overlap(v,0x20000,0x30000,0x10000),Some(s(0x20000,0x10000)));
        assert_eq!(physical_overlap(v,0x20000,0x10000,0x20000),Some(s(0x10000,0x10000)));
        assert_eq!(physical_overlap(v,0x20000,0x50000,0x10000),None);
        assert_eq!(physical_overlap(v,u64::MAX-5,0,10),None);
        assert_eq!(physical_overlap(v,0,u64::MAX-5,10),None);
    }

    #[test]
    fn invalid_spans_never_become_proofs() {
        assert!(Span::new(0, 1).is_none());
        assert!(Span::new(1, 0).is_none());
        assert!(Span::new(usize::MAX, 1).is_none());
        let mut r = Registry::default();
        assert!(r.allocate(0, s(100, 10), true, true).is_none());
        let v = r.allocate(1, s(100, 10), true, true).unwrap();
        let mut c = ReplicaCoverage::default();
        c.reset(v);
        assert!(!c.mark(&r, v, s(99, 2)));
        assert!(!c.mark(&r, v, s(109, 2)));
    }
}

#[cfg(test)]
#[test]
fn graphics_heap_survives_object_release_but_not_reservation_release(){
    let mut registry=Registry::default();
    let heap=Span::new(0x10000,0x20000).unwrap();
    let span=Span::new(0x18000,4096).unwrap();
    registry.reserve(heap,0,0x27,0);
    registry.graphics.cards_own(&[]);
    let proof=registry.graphics.begin(heap,false,false,|_,b|{b.fill(0);true}).unwrap();
    let old=registry.allocate(1,span,true,true).unwrap();
    registry.release(1);
    assert!(!registry.current(old));
    assert!(registry.graphics.current(&proof));
    let new=registry.allocate(1,span,true,true).unwrap();
    assert_ne!(old.lifetime,new.lifetime);
    assert!(registry.graphics.announced(span,|_,b|{b.fill(7);true}));
    assert!(registry.graphics.current(&proof));
    registry.free_memory(heap.start(),heap.len());
    assert!(!registry.graphics.current(&proof));
    assert!(!registry.current(new));
}

#[cfg(test)]
mod explicit_alias_tests{
    use super::*;
    #[test]
    fn exact_alias_survives_original_release_and_pointer_reuse(){
        let mut r=Registry::default();
        let whole=Span::new(0x10000,4096).unwrap();
        let sub=Span::new(0x10100,512).unwrap();
        let old=r.allocate(1,whole,true,true).unwrap();
        assert!(r.attach_alias_owner(2,old,sub));
        assert_eq!(r.object_span(2),Some(sub));
        assert!(!r.attach_alias_owner(3,old,Span::new(0x10fff,2).unwrap()));
        r.release(1);
        assert!(r.current(old));
        assert_eq!(r.version(2),Some(old));
        let fresh=r.allocate(1,Span::new(0x20000,4096).unwrap(),true,true).unwrap();
        assert!(r.current(old)&&r.current(fresh));
        r.release(2);
        assert!(!r.current(old)&&r.current(fresh));
    }
    #[test]
    fn static_offset_alias_has_distinct_bounded_lock_span(){
        let mut r=Registry::default();
        let whole=Span::new(0x10000,4096).unwrap();
        let old=r.allocate(1,whole,true,true).unwrap();
        let logical=Span::new(0x10100,256).unwrap();
        let lock=Span::new(0x10300,256).unwrap();
        assert!(r.attach_alias_owner_with_lock(2,old,logical,lock));
        assert_eq!(r.object_span(2),Some(logical));
        assert_eq!(r.object_lock_span(2),Some(lock));
        assert!(!r.attach_alias_owner_with_lock(3,old,logical,Span::new(0x10f80,256).unwrap()));
        assert!(!r.attach_alias_owner_with_lock(4,old,logical,Span::new(0x10300,128).unwrap()));
        r.release(1);
        assert!(r.current(old));
        assert_eq!(r.object_lock_span(2),Some(lock));
        r.release(2);
        assert!(!r.current(old));
    }
    #[test]
    fn dynamic_offset_alias_checks_each_lock_against_parent(){
        let mut r=Registry::default();
        let whole=Span::new(0x10000,4096).unwrap();
        let old=r.allocate(1,whole,true,true).unwrap();
        let logical=Span::new(0x10100,256).unwrap();
        let tail=Span::new(0x10100,3840).unwrap();
        assert!(r.attach_alias_owner_with_range(2,old,logical,tail,true));
        assert!(r.object_dynamic_lock(2));
        for mode in 1..=5{
            assert!(r.accepts_object_lock(2,Span::new(0x10f00,256).unwrap(),mode));
            assert!(!r.accepts_object_lock(2,Span::new(0x10f01,256).unwrap(),mode));
            assert!(!r.accepts_object_lock(2,Span::new(0x100ff,256).unwrap(),mode));
            assert!(!r.accepts_object_lock(2,Span::new(0x10100,128).unwrap(),mode));
        }
    }

    #[test]
    fn unknown_overlap_revokes_the_whole_alias_group(){
        let mut r=Registry::default();
        let whole=Span::new(0x10000,4096).unwrap();
        let old=r.allocate(1,whole,true,true).unwrap();
        assert!(r.attach_alias_owner(2,old,Span::new(0x10100,256).unwrap()));
        let other=r.allocate(3,Span::new(0x10400,256).unwrap(),true,true).unwrap();
        assert_eq!(other.owner,Ownership::Legacy);
        assert_eq!(r.version(1).unwrap().owner,Ownership::Legacy);
        assert_eq!(r.version(2),r.version(1));
        assert!(!r.current(old));
        r.release(1);r.release(2);
        assert!(r.version(3).is_some());
    }
}
