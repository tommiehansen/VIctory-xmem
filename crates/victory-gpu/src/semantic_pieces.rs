// SPDX-License-Identifier: GPL-3.0-or-later
//! Streamed GPU pieces allocation core. First-fit units and address layout
//! from Mandy #152 (2daa3ef8, main 0ae1217e), adapted from iceboerg00/larp-amd.
//! Registry remains the ownership authority. This book indexes native
//! placements only; no system-address or object ownership map is added.
//! The native backend must establish exact initial content and hold the
//! lease through recording, queued execution and the consumer fence.
//! Title admission and native buffer creation are not wired yet.

use crate::semantic_memory::{Ownership,Registry,Version};
use std::collections::BTreeMap;
use std::sync::{Arc,atomic::{AtomicU64,Ordering}};

pub(crate) const LARGE:u64=256<<20;
const TAIL:u64=1<<20;
const UNIT:u64=256;
const PAD:u64=256;
const UNITS:u32=((LARGE-TAIL)/UNIT) as u32;

fn units_for(used:usize)->Option<u32> {
    let n=PAD.checked_add(u64::try_from(used.max(1)).ok()?)?.div_ceil(UNIT);
    (n<=u64::from(UNITS)).then_some(n as u32)
}

/// `n` units from the first free run that has them.
fn take_units(free: &mut BTreeMap<u32, u32>, n: u32) -> Option<u32> {
    let (&first, &len) = free.iter().find(|&(_, &len)| len >= n)?;
    free.remove(&first);
    if len > n {
        free.insert(first + n, len - n);
    }
    Some(first)
}

/// Units `[first, first + n)` free again, joined with their neighbours.
fn give(free: &mut BTreeMap<u32, u32>, mut first: u32, mut n: u32) {
    if let Some((&a, &len)) = free.range(..first).next_back()
        && a + len == first
    {
        free.remove(&a);
        first = a;
        n += len;
    }
    if let Some(&len) = free.get(&(first + n)) {
        free.remove(&(first + n));
        n += len;
    }
    free.insert(first, n);
}



pub(crate) struct Piece {
    pub(crate) version:Version,
    pub(crate) address:u64,
    slot:u32,
    first:u32,
    units:u32,
    last_fence:AtomicU64,
}

impl Piece {
    /// Caller records the actual consumer fence before dropping its list
    /// reference. A not-yet-submitted list retains its Arc until execution.
    pub(crate) fn submitted(&self,required:u64)->bool {
        if required==0 || required==u64::MAX {return false;}
        self.last_fence.fetch_max(required,Ordering::AcqRel);
        true
    }

    pub(crate) fn offset(&self,address:u64,len:usize)->Option<u64> {
        let n=u64::try_from(len).ok()?;
        let relative=address.checked_sub(self.address)?;
        if n==0 || relative.checked_add(n)?>self.version.span.len() as u64 {return None;}
        Some(u64::from(self.first)*UNIT+PAD+relative)
    }
}

/// Native placement allocation, independent of title object discovery.
/// Only the shared Registry can validate a current immutable generation.
struct Placement {
    piece:Arc<Piece>,
    published:bool,
}

pub(crate) struct Book {
    base:u64,
    slots:u32,
    free:BTreeMap<u32,BTreeMap<u32,u32>>,
    live:BTreeMap<u64,Placement>,
    resting:Vec<Arc<Piece>>,
}

impl Book {
    pub(crate) fn new(base:u64,slots:u32)->Option<Self> {
        let end=base.checked_add(u64::from(slots).checked_mul(LARGE)?)?;
        if base==0 || !base.is_multiple_of(LARGE) || slots==0 || end>1u64<<40 {return None;}
        Some(Self{base,slots,free:BTreeMap::new(),live:BTreeMap::new(),resting:Vec::new()})
    }

    pub(crate) fn next_slot(&self)->Option<u32> {
        (0..self.slots).find(|s|!self.free.contains_key(s))
    }

    /// The caller has already made this native buffer and proved its
    /// address slot. Never reset an existing buffer's free space.
    pub(crate) fn add_buffer(&mut self,slot:u32)->bool {
        if slot>=self.slots || self.free.contains_key(&slot) {return false;}
        self.free.insert(slot,BTreeMap::from([(0,UNITS)]));
        true
    }

    /// The caller reserves one piece for a current generation and
    /// publishes it only after the backend has established exact bytes.
    pub(crate) fn reserve(&mut self,registry:&Registry,version:Version)->Option<Arc<Piece>> {
        if version.owner!=Ownership::Immutable || !registry.current(version) {return None;}
        let units=units_for(version.span.len())?;
        let (slot,first)=self.free.iter_mut().find_map(|(&slot,free)|Some((slot,take_units(free,units)?)))?;
        let address=self.base+u64::from(slot)*LARGE+u64::from(first)*UNIT+PAD;
        let piece=Arc::new(Piece{version,address,slot,first,units,last_fence:AtomicU64::new(0)});
        // Track the exact reservation before publication so a foreign,
        // retired or already released lease can never alter this book.
        let prior=self.live.insert(address,Placement{piece:piece.clone(),published:false});
        assert!(prior.is_none(),"piece allocator reused live units");
        Some(piece)
    }

    pub(crate) fn publish(&mut self,registry:&Registry,piece:&Arc<Piece>)->bool {
        if !registry.current(piece.version) || piece.version.owner!=Ownership::Immutable {return false;}
        let Some(entry)=self.live.get_mut(&piece.address) else{return false;};
        if entry.published || !Arc::ptr_eq(&entry.piece,piece) {return false;}
        entry.published=true;
        true
    }

    pub(crate) fn lookup(&self,registry:&Registry,address:u64,len:usize)->Option<Arc<Piece>> {
        let (_,entry)=self.live.range(..=address).next_back()?;
        if !entry.published || !registry.current(entry.piece.version) {return None;}
        entry.piece.offset(address,len)?;
        Some(entry.piece.clone())
    }

    /// Remove the address from lookup immediately. An older queued list
    /// still owns its immutable placement. Abandoned unpublished
    /// reservations use the same retirement path.
    pub(crate) fn release(&mut self,piece:Arc<Piece>)->bool {
        let Some(entry)=self.live.get(&piece.address) else{return false;};
        if !Arc::ptr_eq(&entry.piece,&piece) {return false;}
        self.live.remove(&piece.address);
        self.resting.push(piece);
        true
    }

    pub(crate) fn settle(&mut self,completed:u64)->usize {
        if completed==u64::MAX {return 0;}
        let before=self.resting.len();
        self.resting.retain_mut(|p| {
            // Establish exclusive Arc ownership, including against a
            // concurrent deferred-list reference, before reading its fence.
            let Some(piece)=Arc::get_mut(p) else{return true;};
            if piece.last_fence.load(Ordering::Acquire)>completed {return true;}
            give(self.free.get_mut(&piece.slot).expect("live native slot"),piece.first,piece.units);
            false
        });
        before-self.resting.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::semantic_memory::Span;
    const BASE:u64=1<<36;

    fn version(r:&mut Registry,object:usize,at:usize,len:usize)->Version {
        r.allocate(object,Span::new(at,len).unwrap(),true,true).unwrap()
    }

    #[test]
    fn reference_first_fit_and_join() {
        let mut free=BTreeMap::from([(0,100)]);
        assert_eq!(take_units(&mut free,10),Some(0));
        assert_eq!(take_units(&mut free,20),Some(10));
        assert_eq!(take_units(&mut free,71),None);
        give(&mut free,0,10);
        assert_eq!(take_units(&mut free,5),Some(0));
        give(&mut free,0,5);
        give(&mut free,10,20);
        assert_eq!(free,BTreeMap::from([(0,100)]));
        assert_eq!(units_for(256),Some(2));
        assert_eq!(units_for(257),Some(3));
        assert_eq!(units_for(usize::MAX),None);
    }

    #[test]
    fn no_reuse_under_deferred_recording_or_unfinished_fence() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,(UNITS as usize)*UNIT as usize-PAD as usize);
        let mut b=Book::new(BASE,1).unwrap();
        assert_eq!(b.next_slot(),Some(0));
        assert!(b.add_buffer(0));
        assert!(!b.add_buffer(0));
        let p=b.reserve(&r,v).unwrap();
        assert_eq!(p.address,BASE+PAD);
        assert!(b.lookup(&r,p.address,1).is_none());
        assert!(b.publish(&r,&p));
        let deferred=b.lookup(&r,p.address,1).unwrap();
        assert!(b.release(p));
        assert_eq!(b.settle(100),0);
        assert!(b.reserve(&r,v).is_none());
        assert!(deferred.submitted(101));
        drop(deferred);
        assert_eq!(b.settle(100),0);
        assert_eq!(b.settle(u64::MAX),0);
        assert_eq!(b.settle(101),1);
        assert_eq!(b.reserve(&r,v).unwrap().address,BASE+PAD);
    }

    #[test]
    fn foreign_released_and_unpublished_leases_are_not_bindable() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,1024);
        let mut a=Book::new(BASE,1).unwrap();assert!(a.add_buffer(0));
        let mut b=Book::new(BASE,1).unwrap();assert!(b.add_buffer(0));
        let p=a.reserve(&r,v).unwrap();
        let q=b.reserve(&r,v).unwrap();
        assert_eq!(p.address,q.address);
        assert!(!b.publish(&r,&p));
        assert!(!b.release(p.clone()));
        assert!(b.publish(&r,&q));
        assert!(a.release(p.clone()));
        assert!(!a.publish(&r,&p));
        assert!(!a.release(p.clone()));
        assert_eq!(a.settle(0),0);
        drop(p);
        assert_eq!(a.settle(0),1);
        assert!(b.release(q));
        assert_eq!(b.settle(0),1);
    }

    #[test]
    fn stale_generation_and_alias_cannot_bind() {
        let mut r=Registry::default();
        let old=version(&mut r,1,0x10000,1024);
        let mut b=Book::new(BASE,1).unwrap();assert!(b.add_buffer(0));
        let p=b.reserve(&r,old).unwrap();
        assert!(b.publish(&r,&p));
        assert_eq!(p.offset(p.address+16,16),Some(PAD+16));
        assert!(p.offset(p.address-1,1).is_none());
        assert!(p.offset(p.address+1023,2).is_none());
        let _alias=version(&mut r,2,0x10200,512);
        assert!(!r.current(old));
        assert!(b.lookup(&r,p.address,1).is_none());
        assert!(b.reserve(&r,old).is_none());
        assert!(b.release(p));
        assert_eq!(b.settle(0),1);
    }
}
