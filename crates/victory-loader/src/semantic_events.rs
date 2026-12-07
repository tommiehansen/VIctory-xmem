// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from BoyfriendOfMandy/victory-linux-nvidia #150 (0db9a7e), based on larp.
//! Engine buffer lifecycle events: creation, lock/unlock, release and ring makers.
//! All sites must be validated and installed before any event sink is published.
//! The single master switch is VICTORY_SEMANTIC_MEMORY=1.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::semantic_detour::Site;

/// `gbuf_create_resource(buf, init) -> byte`: makes a buffer object's memory (its own allocation when `init` is null
/// or its +0x10 is 0, with `init`'s +0 source copied in), and the resource it wants. Three pushes are displaced.
pub const CREATE: Site = Site {
    at: 0x006_DC20,
    len: 5,
    hash: "d3054988057827112789262b7a10bc61c8c6ed72a3f6ef7ae7f4bfab90de3b1a",
    rip_relative: &[],
};

/// `tex_lock(lock) -> byte`: points the lock at a texture's or a buffer's memory. The ring's write lock ends in it.
/// Three pushes are displaced.
pub const LOCK: Site = Site {
    at: 0x512_1690,
    len: 6,
    hash: "3d55bbeaa91b99fa1f77dc3760e16341f2c05e8b8fa53ad4b9eae157f11b439a",
    rip_relative: &[],
};

/// `tex_unlock(lock)`: the end of every write window; called even when the lock failed (the caller zeroed the lock).
/// The lock kept in a register and the load of its unmap resource are displaced.
pub const UNLOCK: Site = Site {
    at: 0x4E8_ABE0,
    len: 7,
    hash: "e3a91d0ed54a32137e52c2d5aea7e10dd4e5830ca040c096cca8d33219bb0ef7",
    rip_relative: &[],
};

/// `gbuf_release_parts(parts)`: gives a buffer's memory back. A push and the frame's allocation are displaced.
pub const RELEASE_PARTS: Site = Site {
    at: 0x4FA_FE10,
    len: 5,
    hash: "688a4227070969424c75f0a25532a498f39eb0365a47f67325c97781706004ad",
    rip_relative: &[],
};

/// `gbuf_release(buf)`: what a buffer object's destructor calls; it passes the parts' release only memory the
/// buffer allocated, so a buffer on borrowed memory is named here only. A push and the frame's allocation.
pub const BUFFER_RELEASE: Site = Site {
    at: 0x4FA_FDB0,
    len: 5,
    hash: "b07f1ada0565de9768505b456c11e4ba0a1be7f38597cc865dae39e76e67e5bc",
    rip_relative: &[],
};

/// `gbuf_ring_fill(ring, flags, factory) -> byte`: makes a ring's two or three members, synchronously on the calling
/// thread; every buffer ring makes its members here. Three pushes.
pub const RING_FILL: Site = Site {
    at: 0x249_59D0,
    len: 6,
    hash: "63b37a95c5b17c7e2f2f46752825e4c239dfe56453201087e09a2e249c6d3219",
    rip_relative: &[],
};

/// The four makers of rings whose members are the GPU's (at most three arguments each): the shallow-water
/// simulation's two rings; the ray-tracing objects' instance rings; the three-member unordered-access ring maker;
/// and the maker of one more ring of three members with one caller.
pub const TAKEN_RINGS: [Site; 4] = [
    // Three pushes and the frame's allocation.
    Site {
        at: 0x5D1_58A0,
        len: 10,
        hash: "e929d9899d06ecbdc1429e144d8bfb36c27d85257e5d0a8e1c9ad44f6973aead",
        rip_relative: &[],
    },
    // Four pushes.
    Site { at: 0x22_C990, len: 8, hash: "e1eb1ca684404cc7b0f3385d7725c2675f6f0af8917f757a7fdd72b02d6777b5", rip_relative: &[] },
    // Three pushes and the frame's allocation.
    Site { at: 0x15E_1170, len: 7, hash: "493c52c88c46613c0026852e1add35d01b5800a61bbfdfd5dbc0b6c09e7794be", rip_relative: &[] },
    Site { at: 0xCB_C970, len: 7, hash: "b23568da02fd5d3d0eee444a41f3293e73635273e806f9b736ec7756e4dbda32", rip_relative: &[] },
];

/// The maker of the rec64 ring, whose members are buffer objects despite their copy-destination bind (no
/// argument). Two pushes and the frame's allocation.
pub const OBJECT_RINGS: [Site; 1] =
    [Site { at: 0xCB_BFE0, len: 6, hash: "80ac496f0659772fff2da8aed9f4614697f5befc9cee8b195f29990487e0fb66", rip_relative: &[] }];

/// Where the layer is told (victory-gpu `wcheap`): plain addresses of the title's objects, read there.
#[derive(Clone, Copy)]
pub struct Sinks {
    /// The creation at `buf` with `init` is about to run (`None`) or returned (`Some(ok)`).
    pub create: unsafe fn(buf: usize, init: usize, done: Option<bool>),
    /// The lock at `lock` succeeded.
    pub locked: unsafe fn(lock: usize),
    /// The unlock of `lock` is about to run.
    pub unlocking: unsafe fn(lock: usize),
    /// The parts at `parts` are about to be given back.
    pub parts_released: unsafe fn(parts: usize),
    /// The buffer object at `buf` is about to be released.
    pub buffer_releasing: unsafe fn(buf: usize),
    /// The ring fill, a maker of taken rings, the rec64 ring's maker begins (`true`) or ends on this thread.
    pub ring_filling: fn(bool),
    pub taken_rings_making: fn(bool),
    pub object_rings_making: fn(bool),
}

static SINKS: OnceLock<Sinks> = OnceLock::new();
static ATTEMPTED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);

// Shared create/lock owners dispatch to the complete Pager/Pieces
// replacement when installed. Lifecycle observations remain exactly once
// in these wrappers, including original fallback inside the replacement.
pub type Replace=fn(Four,u64,u64,u64,u64)->u64;
#[derive(Clone,Copy)]
pub struct Replacements {pub create:Replace,pub lock:Replace}
static REPLACEMENTS:OnceLock<Replacements>=OnceLock::new();

/// What to call for each function as it was, by [`Hook`].
static ORIGINAL: [AtomicUsize; HOOKS] = [const { AtomicUsize::new(0) }; HOOKS];

/// The functions hooked, in the order they are placed: the ends first (a release, an unlock, a lock), then the ring
/// fill and the ring makers, the creation last. Without the creation nothing is made final at a creation and nothing
/// is taken; without the ring fill the creation is not placed (a ring member could not be told from a buffer the GPU
/// is given).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
enum Hook {
    ReleaseParts = 0,
    BufferRelease,
    Unlock,
    Lock,
    RingFill,
    Taken0,
    Taken1,
    Taken2,
    Taken3,
    Object0,
    Create,
}

const HOOKS: usize = 11;

pub(crate) fn sites()->[&'static Site;HOOKS] {plan().map(|(_,site,_)|site)}

/// The original source's order, sites and handlers; all are mandatory for DR XV.
fn plan() -> [(Hook, &'static Site, usize); HOOKS] {
    [
        (Hook::ReleaseParts, &RELEASE_PARTS, parts_released as *const () as usize),
        (Hook::BufferRelease, &BUFFER_RELEASE, buffer_released as *const () as usize),
        (Hook::Unlock, &UNLOCK, unlocked as *const () as usize),
        (Hook::Lock, &LOCK, locked as *const () as usize),
        (Hook::RingFill, &RING_FILL, ring_filled as *const () as usize),
        (Hook::Taken0, &TAKEN_RINGS[0], taken_rings::<{ Hook::Taken0 as usize }> as *const () as usize),
        (Hook::Taken1, &TAKEN_RINGS[1], taken_rings::<{ Hook::Taken1 as usize }> as *const () as usize),
        (Hook::Taken2, &TAKEN_RINGS[2], taken_rings::<{ Hook::Taken2 as usize }> as *const () as usize),
        (Hook::Taken3, &TAKEN_RINGS[3], taken_rings::<{ Hook::Taken3 as usize }> as *const () as usize),
        (Hook::Object0, &OBJECT_RINGS[0], object_rings::<{ Hook::Object0 as usize }> as *const () as usize),
        (Hook::Create, &CREATE, created as *const () as usize),
    ]
}

pub type Four = extern "system" fn(u64, u64, u64, u64) -> u64;

/// The function `hook` as it was.
fn original(hook: usize) -> Four {
    // SAFETY: placed with the detour before the first call can reach a handler; every hooked function takes at most
    // four integer arguments, passed on in their registers.
    unsafe { std::mem::transmute::<usize, Four>(ORIGINAL[hook].load(Ordering::Acquire)) }
}

/// In place of the creation: told before, run, told after (its result is a byte).
extern "system" fn created(buf: u64, init: u64, c: u64, d: u64) -> u64 {
    let sinks = SINKS.get();
    if let Some(s) = sinks {
        // SAFETY: the buffer and initial data the title passed, alive for this call.
        unsafe { (s.create)(buf as usize, init as usize, None) };
    }
    let old=original(Hook::Create as usize);
    let result=match REPLACEMENTS.get(){Some(r)=>(r.create)(old,buf,init,c,d),None=>old(buf,init,c,d)};
    if let Some(s) = sinks {
        // SAFETY: as above.
        unsafe { (s.create)(buf as usize, init as usize, Some(result & 0xff != 0)) };
    }
    result
}

/// In place of the lock: run, then told if it succeeded (its result is a byte).
extern "system" fn locked(lock: u64, b: u64, c: u64, d: u64) -> u64 {
    let old=original(Hook::Lock as usize);
    let result=match REPLACEMENTS.get(){Some(r)=>(r.lock)(old,lock,b,c,d),None=>old(lock,b,c,d)};
    if result & 0xff != 0
        && let Some(s) = SINKS.get()
    {
        // SAFETY: the lock the title passed and its resource, alive for this call.
        unsafe { (s.locked)(lock as usize) };
    }
    result
}

/// In place of the unlock: told, then run.
extern "system" fn unlocked(lock: u64, b: u64, c: u64, d: u64) -> u64 {
    if let Some(s) = SINKS.get() {
        // SAFETY: as above.
        unsafe { (s.unlocking)(lock as usize) };
    }
    original(Hook::Unlock as usize)(lock, b, c, d)
}

/// In place of the parts' release: told, then run.
extern "system" fn parts_released(parts: u64, b: u64, c: u64, d: u64) -> u64 {
    if let Some(s) = SINKS.get() {
        // SAFETY: the record the title passed, alive for this call.
        unsafe { (s.parts_released)(parts as usize) };
    }
    original(Hook::ReleaseParts as usize)(parts, b, c, d)
}

/// In place of a buffer object's release: told, then run.
extern "system" fn buffer_released(buf: u64, b: u64, c: u64, d: u64) -> u64 {
    if let Some(s) = SINKS.get() {
        // SAFETY: the buffer object the title passed, alive for this call.
        unsafe { (s.buffer_releasing)(buf as usize) };
    }
    original(Hook::BufferRelease as usize)(buf, b, c, d)
}

/// Runs `hook` as it was between `tell(true)` and `tell(false)`.
fn around(hook: Hook, tell: Option<fn(bool)>, a: u64, b: u64, c: u64, d: u64) -> u64 {
    if let Some(tell) = tell {
        tell(true);
    }
    let result = original(hook as usize)(a, b, c, d);
    if let Some(tell) = tell {
        tell(false);
    }
    result
}

/// In place of the ring fill: the buffers made while it runs on this thread are ring members.
extern "system" fn ring_filled(a: u64, b: u64, c: u64, d: u64) -> u64 {
    around(Hook::RingFill, SINKS.get().map(|s| s.ring_filling), a, b, c, d)
}

/// In place of taken-ring maker `N` (by [`Hook`]): the ring members made while it runs on this thread are the GPU's.
extern "system" fn taken_rings<const N: usize>(a: u64, b: u64, c: u64, d: u64) -> u64 {
    let tell = SINKS.get().map(|s| s.taken_rings_making);
    if let Some(tell) = tell {
        tell(true);
    }
    let result = original(N)(a, b, c, d);
    if let Some(tell) = tell {
        tell(false);
    }
    result
}

/// In place of object-ring maker `N` (by [`Hook`]): the ring members made while it runs on this thread are buffer
/// objects.
extern "system" fn object_rings<const N: usize>(a: u64, b: u64, c: u64, d: u64) -> u64 {
    let tell = SINKS.get().map(|s| s.object_rings_making);
    if let Some(tell) = tell {
        tell(true);
    }
    let result = original(N)(a, b, c, d);
    if let Some(tell) = tell {
        tell(false);
    }
    result
}

/// Validate every site before patching any, and publish callbacks only when
/// every hook has succeeded. Failed groups restore earlier entrypoints.
fn install_all(
    mut validate: impl FnMut(&Site) -> Result<(), crate::semantic_detour::Error>,
    mut place: impl FnMut(Hook, &Site, usize) -> Result<(), crate::semantic_detour::Error>,
    publish: impl FnOnce(),
) -> Result<(), crate::semantic_detour::Error> {
    let plan = plan();
    for (_, site, _) in &plan {
        validate(site)?;
    }
    for (hook, site, handler) in plan {
        place(hook, site, handler)?;
    }
    publish();
    Ok(())
}

/// # Safety
/// The mapped image has not executed any title code and remains mapped.
/// The original executable identity must be the full BLAKE3 hash.
pub unsafe fn install(
    hash: &str, base: usize, size: usize, sinks: Sinks,
) -> Result<(), crate::semantic_detour::Error> {
    if hash != crate::root_sizes::BUILD_HASH {
        return Err(crate::semantic_detour::Error::UnsupportedBuild);
    }
    if ATTEMPTED.swap(true, Ordering::AcqRel) {
        return Err(crate::semantic_detour::Error::AlreadyAttempted);
    }
    let mut transaction=crate::semantic_detour::Transaction::new(HOOKS);
    let result=install_all(
        |site| unsafe { crate::semantic_detour::displaced(base, size, site) }.map(|_| ()),
        |hook, site, handler| unsafe {
            transaction.place(base, size, site, handler, &ORIGINAL[hook as usize])
        },
        || { assert!(SINKS.set(sinks).is_ok(), "lifecycle sink published twice"); },
    );
    if result.is_ok() {transaction.commit();} else {drop(transaction);}
    result
}

// Used by the unified stopped-image Pager/Pieces transaction. Expose the
// existing owners, not another installation of CREATE/LOCK.
#[cfg(windows)]
pub(crate) fn claim_install()->Result<(),crate::semantic_detour::Error>{
    if ATTEMPTED.swap(true,Ordering::AcqRel){Err(crate::semantic_detour::Error::AlreadyAttempted)}else{Ok(())}
}

#[cfg(windows)]
pub(crate) unsafe fn place_in(base:usize,size:usize,transaction:&mut crate::semantic_detour::Transaction)->Result<(),crate::semantic_detour::Error>{
    for (hook,site,handler) in plan(){
        unsafe{transaction.place(base,size,site,handler,&ORIGINAL[hook as usize])?;}
    }
    Ok(())
}

#[cfg(windows)]
pub(crate) fn publish(sinks:Sinks){assert!(SINKS.set(sinks).is_ok(),"lifecycle sinks already published");}

#[cfg(windows)]
pub(crate) fn publish_pager(sinks:Sinks,replacements:Replacements){
    assert!(SINKS.set(sinks).is_ok(),"lifecycle sinks already published");
    assert!(REPLACEMENTS.set(replacements).is_ok(),"pager replacements already published");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preflight_failure_never_patches_any_site() {
        let placed = std::cell::Cell::new(0);
        let published = std::cell::Cell::new(false);
        let result = install_all(
            |site| if site.at == CREATE.at { Err(crate::semantic_detour::Error::Differs) } else { Ok(()) },
            |_, _, _| { placed.set(placed.get() + 1); Ok(()) },
            || published.set(true),
        );
        assert_eq!(result, Err(crate::semantic_detour::Error::Differs));
        assert_eq!(placed.get(), 0);
        assert!(!published.get());
    }

    #[test]
    fn any_partial_install_refuses_all_events() {
        for failure in 0..HOOKS {
            let placed = std::cell::Cell::new(0);
            let published = std::cell::Cell::new(false);
            let result = install_all(
                |_| Ok(()),
                |hook, _, _| {
                    if hook as usize == failure { return Err(crate::semantic_detour::Error::Protect); }
                    placed.set(placed.get() + 1);
                    Ok(())
                },
                || published.set(true),
            );
            assert_eq!(result, Err(crate::semantic_detour::Error::Protect));
            assert_eq!(placed.get(), failure);
            assert!(!published.get());
        }
        let published = std::cell::Cell::new(false);
        assert_eq!(install_all(|_| Ok(()), |_, _, _| Ok(()), || published.set(true)), Ok(()));
        assert!(published.get());
    }

    /// Every site can be detoured as written, holds a hash only, and lies apart from the others.
    #[test]
    fn the_sites_are_well_formed_and_apart() {
        let plan = plan();
        assert_eq!(plan.len(), HOOKS);
        for (i, (hook, site, handler)) in plan.iter().enumerate() {
            assert_eq!(*hook as usize, i, "the table follows the order");
            assert_eq!(crate::semantic_detour::well_formed(site), Ok(()), "{hook:?}");
            assert_ne!(*handler, 0);
            for (other, o, _) in &plan[i + 1..] {
                assert!(site.at + site.len <= o.at || o.at + o.len <= site.at, "{hook:?} and {other:?} overlap");
                assert_ne!(site.hash, o.hash, "{hook:?} and {other:?}");
            }
        }
        // The creation goes last, after the ring fill it needs.
        assert_eq!(plan[HOOKS - 1].0, Hook::Create);
        assert!(plan.iter().position(|p| p.0 == Hook::RingFill).unwrap() < HOOKS - 1);
    }

    thread_local! {
        static TOLD: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    fn tell(what: String) {
        TOLD.with(|t| t.borrow_mut().push(what));
    }
    unsafe fn create(buf: usize, init: usize, done: Option<bool>) {
        tell(format!("create {buf:#x} {init:#x} {done:?}"));
    }
    unsafe fn lock(lock: usize) {
        tell(format!("lock {lock:#x}"));
    }
    unsafe fn unlock(lock: usize) {
        tell(format!("unlock {lock:#x}"));
    }
    unsafe fn parts(parts: usize) {
        tell(format!("parts {parts:#x}"));
    }
    unsafe fn buffer(buf: usize) {
        tell(format!("buffer {buf:#x}"));
    }
    fn fill(entering: bool) {
        tell(format!("fill {entering}"));
    }
    fn taken(entering: bool) {
        tell(format!("taken {entering}"));
    }
    fn object(entering: bool) {
        tell(format!("object {entering}"));
    }

    /// A stand-in of a title function: returns its first argument plus its fourth, and says it ran.
    extern "system" fn stand_in(a: u64, _: u64, _: u64, d: u64) -> u64 {
        tell(format!("ran {a:#x}"));
        a + d
    }

    /// The handlers run each function as it was, pass its result back, and tell the layer before or after it as the
    /// function's meaning asks: the creation both, the lock after it only if it succeeded, the unlock and the
    /// releases before, the ring makers around.
    #[test]
    fn the_handlers_run_the_functions_and_tell_the_layer_in_order() {
        for o in &ORIGINAL {
            o.store(stand_in as *const () as usize, Ordering::Release);
        }
        let _ = SINKS.set(Sinks {
            create,
            locked: lock,
            unlocking: unlock,
            parts_released: parts,
            buffer_releasing: buffer,
            ring_filling: fill,
            taken_rings_making: taken,
            object_rings_making: object,
        });
        let take = || TOLD.with(|t| std::mem::take(&mut *t.borrow_mut()));
        assert_eq!(created(0x100, 0x200, 0, 1), 0x101);
        assert_eq!(take(), ["create 0x100 0x200 None", "ran 0x100", "create 0x100 0x200 Some(true)"]);
        assert_eq!(created(0x1ff, 0, 0, 1), 0x200, "a result whose byte is 0 is a failure");
        assert_eq!(take(), ["create 0x1ff 0x0 None", "ran 0x1ff", "create 0x1ff 0x0 Some(false)"]);
        assert_eq!(locked(0x301, 0, 0, 0), 0x301);
        assert_eq!(take(), ["ran 0x301", "lock 0x301"]);
        assert_eq!(locked(0x400, 0, 0, 0), 0x400);
        assert_eq!(take(), ["ran 0x400"], "a lock that failed (its byte 0) is not told");
        assert_eq!(unlocked(0x500, 0, 0, 7), 0x507);
        assert_eq!(take(), ["unlock 0x500", "ran 0x500"]);
        parts_released(0x600, 0, 0, 0);
        buffer_released(0x700, 0, 0, 0);
        assert_eq!(take(), ["parts 0x600", "ran 0x600", "buffer 0x700", "ran 0x700"]);
        assert_eq!(ring_filled(1, 2, 3, 4), 5);
        taken_rings::<{ Hook::Taken2 as usize }>(2, 0, 0, 0);
        object_rings::<{ Hook::Object0 as usize }>(3, 0, 0, 0);
        assert_eq!(
            take(),
            ["fill true", "ran 0x1", "fill false", "taken true", "ran 0x2", "taken false", "object true", "ran 0x3", "object false"]
        );
    }
}
