// SPDX-License-Identifier: GPL-3.0-or-later
// Ported from BoyfriendOfMandy/victory-linux-nvidia #149 (51c18bd), adapted from larp.
//! Detours: a handler of ours runs in place of a title function, which stays
//! callable as it was.
//!
//! ```text
//! function:  jmp relay              ; E9 rel32 over its first instructions,
//!                                   ; traps over what is left of the last
//! relay:     jmp [rip+0]; <handler> ; FF 25 00000000, imm64
//! original:  <the instructions the jump displaced>
//!            jmp [rip+0]; <function + their length>
//! ```
//!
//! Adapted from the larp project's loader (`larp-loader/src/detour.rs`,
//! GPL-3.0, as this program is). The relay and the copy lie in a page of
//! ours within reach of a 32-bit jump of the function (the TLS thunks' page
//! search, `crate::tls`); the handler may lie anywhere. Calling `original`
//! runs the function as it was: from the end of the displaced instructions
//! on, the function's frame and unwind data are its own.
//!
//! A site is an offset, a length and
//! a BLAKE3 hash, never bytes of the title. The bytes the jump displaces are
//! read from the mapped image once their hash matches, so another build is
//! refused, not broken. There is no instruction decoder: the site names how
//! many bytes are whole instructions (five or more, from the disassembly of
//! the one build it is for) and where the 32-bit displacements of
//! RIP-relative operands lie in them, which are re-aimed from the copy.
//! Relative branches and calls cannot be displaced, nor can instructions
//! another branch of the function jumps to.

use std::sync::atomic::AtomicUsize;

/// A title function to detour: its offset in the image, the length of the
/// whole instructions the jump displaces (5 to [`MAX_DISPLACED`]), their
/// BLAKE3 hash (64 lower-case hex characters), and the offsets in them of
/// the 32-bit displacements of RIP-relative operands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    pub at: usize,
    pub len: usize,
    pub hash: &'static str,
    pub rip_relative: &'static [usize],
}

/// `jmp [rip+0]`, followed by the address.
const JUMP: [u8; 6] = [0xFF, 0x25, 0, 0, 0, 0];
/// The jump and its address.
pub const JUMP_LEN: usize = JUMP.len() + 8;
/// The most bytes a detour displaces: a five-byte jump can end inside an
/// instruction of up to fifteen.
pub const MAX_DISPLACED: usize = 19;
/// One detour's room in a page: the relay, the copy and the jump back.
pub const SLOT: usize = (JUMP_LEN + MAX_DISPLACED + JUMP_LEN).next_multiple_of(16);
const _: () = assert!(PAGE / SLOT >= 64, "a page holds many slots");
/// A page of ours.
const PAGE: usize = 0x1000;
/// How far from a function a page of an earlier detour may lie to serve it
/// too. A new page lies within 1 GiB, and a 32-bit displacement reaches
/// 2 GiB: the rest is for what the displaced instructions address, elsewhere
/// in the function's image.
const REACH: usize = 0x6000_0000;

/// Why a detour was not placed. The function is as it was.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("a detour displaces 5 to {MAX_DISPLACED} bytes, not {0}")]
    Length(usize),
    #[error("a displacement at {0} is not inside the displaced bytes")]
    Displacement(usize),
    #[error("the site lies outside the image")]
    Outside,
    #[error("a detour must not cross a protection page")]
    CrossPage,
    #[error("the site's hash is not 64 lower-case hex characters")]
    NoHash,
    #[error("the executable is not the supported engine build")]
    UnsupportedBuild,
    #[error("hook installation has already been attempted")]
    AlreadyAttempted,
    #[error("the title's bytes there are not the ones expected (another build?)")]
    Differs,
    #[error("no free page near the function")]
    NoRoom,
    #[error("{0:#x} is out of reach of a 32-bit displacement")]
    Reach(usize),
    #[error("Windows would not change a page's protection")]
    Protect,
}

/// Whether `hash` is 64 lower-case hex characters.
pub fn hash_ok(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Whether `site` can be detoured as it is written: its length, its
/// displacements inside the displaced bytes, its hash well formed.
pub fn well_formed(site: &Site) -> Result<(), Error> {
    if !(5..=MAX_DISPLACED).contains(&site.len) {
        return Err(Error::Length(site.len));
    }
    if let Some(&at) = site.rip_relative.iter().find(|&&at| at.checked_add(4).is_none_or(|end| end > site.len)) {
        return Err(Error::Displacement(at));
    }
    for (i,&at) in site.rip_relative.iter().enumerate() {
        if site.rip_relative[..i].iter().any(|&b|b.abs_diff(at)<4) {
            return Err(Error::Displacement(at));
        }
    }
    if !hash_ok(site.hash) {
        return Err(Error::NoHash);
    }
    Ok(())
}

/// The bytes `site` displaces in an image of `size` bytes at `base`, once
/// they are the ones it expects.
///
/// # Safety
/// `size` bytes at `base` are mapped and readable.
pub unsafe fn displaced(base: usize, size: usize, site: &Site) -> Result<Vec<u8>, Error> {
    well_formed(site)?;
    if base.checked_add(size).is_none() || site.at.checked_add(site.len).is_none_or(|end| end > size) {
        return Err(Error::Outside);
    }
    if (base + site.at) % PAGE + site.len > PAGE { return Err(Error::CrossPage); }
    // SAFETY: inside the mapped image (checked above), by the caller.
    let there = unsafe { std::slice::from_raw_parts((base + site.at) as *const u8, site.len) };
    if blake3::hash(there).to_hex().as_str() != site.hash {
        return Err(Error::Differs);
    }
    Ok(there.to_vec())
}

/// Validate a direct CALL without relocating it as a function prologue.
pub unsafe fn call_target(base:usize,size:usize,site:&Site)->Result<usize,Error>{
    let bytes=unsafe{displaced(base,size,site)?};
    if bytes.len()!=5 || bytes[0]!=0xe8 || !site.rip_relative.is_empty(){return Err(Error::Differs);}
    let next=base+site.at+5;
    let offset=i32::from_le_bytes(bytes[1..5].try_into().unwrap());
    let target=next.checked_add_signed(offset as isize).ok_or(Error::Outside)?;
    if target<base || target>=base+size{return Err(Error::Outside);}
    Ok(target)
}

pub fn call_entry(target:usize,relay:usize)->Result<Vec<u8>,Error>{
    let mut entry=entry_code(target,5,relay)?;
    entry[0]=0xe8;
    Ok(entry)
}

/// The code of one slot at `relay`, for the function at `target` whose first
/// bytes are `displaced`: the relay to `handler`, the displaced bytes copied
/// to `relay + JUMP_LEN` with each RIP-relative displacement (at the offsets
/// `rip_relative`) re-aimed at what it addressed from the function, and the
/// jump back to the function past them.
pub fn slot_code(
    target: usize,
    displaced: &[u8],
    rip_relative: &[usize],
    handler: usize,
    relay: usize,
) -> Result<Vec<u8>, Error> {
    let len = displaced.len();
    if !(5..=MAX_DISPLACED).contains(&len) {
        return Err(Error::Length(len));
    }
    let copy = relay.checked_add(JUMP_LEN).ok_or(Error::Outside)?;
    target.checked_add(len).ok_or(Error::Outside)?;
    relay.checked_add(SLOT).ok_or(Error::Outside)?;
    let mut code = Vec::with_capacity(SLOT);
    code.extend_from_slice(&JUMP);
    code.extend_from_slice(&(handler as u64).to_le_bytes());
    code.extend_from_slice(displaced);
    for &at in rip_relative {
        if at.checked_add(4).is_none_or(|end| end > len) {
            return Err(Error::Displacement(at));
        }
        // The operand is where it was; the instruction is not. (A
        // displacement is relative to the end of its instruction; for an
        // operand at the instruction's end, as in every load the sites name,
        // that is the end of the displacement.)
        let field = JUMP_LEN + at;
        let old = i32::from_le_bytes(code[field..field + 4].try_into().expect("four bytes"));
        let aimed = (target + at + 4).checked_add_signed(old as isize).ok_or(Error::Outside)?;
        let new = i32::try_from(aimed as i128 - (copy + at + 4) as i128).map_err(|_| Error::Reach(aimed))?;
        code[field..field + 4].copy_from_slice(&new.to_le_bytes());
    }
    code.extend_from_slice(&JUMP);
    code.extend_from_slice(&((target + len) as u64).to_le_bytes());
    Ok(code)
}

/// The bytes written over the function's first `len` bytes at `target`: a
/// five-byte jump to `relay`, and traps over the rest.
pub fn entry_code(target: usize, len: usize, relay: usize) -> Result<Vec<u8>, Error> {
    if !(5..=MAX_DISPLACED).contains(&len) {
        return Err(Error::Length(len));
    }
    let next=target.checked_add(5).ok_or(Error::Outside)?;
    let jump = i32::try_from(relay as i128 - next as i128).map_err(|_| Error::Reach(relay))?;
    let mut code = vec![0xCC; len];
    code[0] = 0xE9;
    code[1..5].copy_from_slice(&jump.to_le_bytes());
    Ok(code)
}

/// Where the next slot goes among `pages` (start, bytes used) for a function
/// at `target`: the index of a page in reach with room left, if any.
pub fn page_for(pages: &[(usize, usize)], target: usize) -> Option<usize> {
    pages
        .iter()
        .position(|&(page, used)| page.abs_diff(target) <= REACH && used + SLOT <= PAGE)
}

/// Puts `handler` in place of the function `site` names in the image of
/// `size` bytes at `base`, and stores in `original` what to call for the
/// function as it was (same signature), before the first call can reach the
/// handler. On an error the function is as it was.
///
/// # Safety
/// `size` bytes at `base` are a mapped image whose code no thread runs yet;
/// `site` names whole instructions at the start of a function, none a
/// relative branch or a branch's target; `handler` has the function's
/// signature and lives as long as the process.
#[cfg(windows)]
pub unsafe fn detour(
    base: usize,
    size: usize,
    site: &Site,
    handler: usize,
    original: &AtomicUsize,
) -> Result<(), Error> {
    use std::sync::Mutex;
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    /// Our pages and how much of each is used.
    static PAGES: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

    // SAFETY: by the caller.
    let _one = crate::console_insn::PATCHING.lock().unwrap_or_else(|e| e.into_inner());
    let bytes = unsafe { displaced(base, size, site) }?;
    let target = base + site.at;
    if (target % PAGE) + site.len > PAGE {
        return Err(Error::CrossPage);
    }
    let mut pages = PAGES.lock().unwrap_or_else(|e| e.into_inner());
    let index = match page_for(&pages, target) {
        Some(index) => index,
        None => {
            let page = crate::tls::near(target, 0).map_err(|_| Error::NoRoom)?;
            pages.push((page as usize, 0));
            pages.len() - 1
        }
    };
    let (page, used) = pages[index];
    let relay = page + used;
    let code = slot_code(target, &bytes, site.rip_relative, handler, relay)?;
    let entry = entry_code(target, site.len, relay)?;
    // SAFETY: our page, executable whenever a slot in it can run; then the
    // function's first bytes (by the caller, no thread runs them), made
    // writable for the jump and given their protection back.
    unsafe {
        let mut old = 0u32;
        if VirtualProtect(page as *const _, PAGE, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return Err(Error::Protect);
        }
        std::ptr::copy_nonoverlapping(code.as_ptr(), relay as *mut u8, code.len());
        if VirtualProtect(page as *const _, PAGE, PAGE_EXECUTE_READ, &mut old) == 0 {
            return Err(Error::Protect);
        }
        if FlushInstructionCache(GetCurrentProcess(), relay as *const _, code.len()) == 0 {
            return Err(Error::Protect);
        }
        pages[index].1 = used + SLOT;
        publish_entry(target, &bytes, &entry)?;
        // Publish only after the entry and relay are executable and coherent.
        original.store(relay + JUMP_LEN, Ordering::Release);
    }
    Ok(())
}

/// Shared transactional publication, with the caller holding PATCHING.
#[cfg(windows)]
unsafe fn publish_entry(target: usize, bytes: &[u8], entry: &[u8]) -> Result<(), Error> {
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    assert_eq!(bytes.len(), entry.len());
    let len = bytes.len();
    let mut old = 0u32;
    // SAFETY: caller validated the mapped, single-page entry, before execution.
    unsafe {
        if VirtualProtect(target as *const _, len, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return Err(Error::Protect);
        }
        let protection = old;
        std::ptr::copy_nonoverlapping(entry.as_ptr(), target as *mut u8, entry.len());
        let restored = VirtualProtect(target as *const _, len, protection, &mut old) != 0;
        let flushed = FlushInstructionCache(GetCurrentProcess(), target as *const _, len) != 0;
        if !restored || !flushed {
            // No title thread runs yet. Restore the original bytes before refusing.
            if VirtualProtect(target as *const _, len, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
                std::process::abort();
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), target as *mut u8, bytes.len());
            if VirtualProtect(target as *const _, len, protection, &mut old) == 0
                || FlushInstructionCache(GetCurrentProcess(), target as *const _, len) == 0 {
                std::process::abort();
            }
            return Err(Error::Protect);
        }
    }
    Ok(())
}

/// A verified in-place instruction rewrite (Mandy #152's root loads).
/// New bytes are generated instructions, not a copy of the title.
#[derive(Clone,Copy,Debug)]
pub struct Patch {
    pub at:usize,
    pub len:usize,
    pub hash:&'static str,
    pub new:&'static [u8],
}

impl Patch {
    pub fn well_formed(&self)->Result<(),Error> {
        if self.len==0 || self.len>MAX_DISPLACED || self.new.len()!=self.len {
            return Err(Error::Length(self.len));
        }
        if !hash_ok(self.hash) {return Err(Error::NoHash);}
        Ok(())
    }

    /// # Safety
    /// The entire mapped image is readable and no title thread runs.
    pub unsafe fn original(&self,base:usize,size:usize)->Result<Vec<u8>,Error> {
        self.well_formed()?;
        if base.checked_add(size).is_none() || self.at.checked_add(self.len).is_none_or(|end|end>size) {
            return Err(Error::Outside);
        }
        if (base+self.at)%PAGE+self.len>PAGE {return Err(Error::CrossPage);}
        let bytes=unsafe{std::slice::from_raw_parts((base+self.at) as *const u8,self.len)};
        if blake3::hash(bytes).to_hex().as_str()!=self.hash {return Err(Error::Differs);}
        Ok(bytes.to_vec())
    }
}

/// A group of detours with all-or-none entrypoint publication. This guard
/// must live until the group's final operation has succeeded. On error
/// restore earlier entrypoints in reverse order, before title execution.
pub(crate) struct Transaction {
    placed: Vec<(usize, Vec<u8>, Vec<u8>, Option<&'static AtomicUsize>)>,
    call_relays:Vec<usize>,
}

impl Transaction {
    pub(crate) fn new(count:usize)->Self {
        Self {placed:Vec::with_capacity(count),call_relays:Vec::new()}
    }

    /// # Safety
    /// As detour; every successful place is exclusively owned by this
    /// transaction until commit. No title thread runs until then.
    pub(crate) unsafe fn place(&mut self,base:usize,size:usize,site:&Site,
        handler:usize,original:&'static AtomicUsize)->Result<(),Error> {
        use std::sync::atomic::Ordering;
        // Reserve undo storage before modifying executable code.
        self.placed.try_reserve(1).map_err(|_|Error::NoRoom)?;
        let bytes=unsafe {displaced(base,size,site)}?;
        let target=base+site.at;
        unsafe {detour(base,size,site,handler,original)}?;
        let relay=original.load(Ordering::Acquire).checked_sub(JUMP_LEN)
            .unwrap_or_else(||std::process::abort());
        let entry=entry_code(target,site.len,relay).unwrap_or_else(|_|std::process::abort());
        self.placed.push((target,bytes,entry,Some(original)));
        Ok(())
    }

    /// # Safety
    /// Same stopped-image contract as place(). The patch must not overlap
    /// any existing detour or another rewrite in the transaction.
    #[cfg(windows)]
    pub(crate) unsafe fn patch(&mut self,base:usize,size:usize,patch:&Patch)->Result<(),Error> {
        self.placed.try_reserve(1).map_err(|_|Error::NoRoom)?;
        let _one=crate::console_insn::PATCHING.lock().unwrap_or_else(|e|e.into_inner());
        let bytes=unsafe{patch.original(base,size)}?;
        let target=base+patch.at;
        let entry=patch.new.to_vec();
        unsafe{publish_entry(target,&bytes,&entry)}?;
        self.placed.push((target,bytes,entry,None));
        Ok(())
    }

    #[cfg(windows)]
    pub(crate) unsafe fn leaf(&mut self,base:usize,size:usize,leaf:&Leaf,
        handler:usize,original:&'static AtomicUsize)->Result<(),Error>{
        self.placed.try_reserve(1).map_err(|_|Error::NoRoom)?;
        let bytes=unsafe{leaf_bytes(base,size,leaf)}?;
        let entry=leaf_entry(leaf.len,handler)?;
        unsafe{detour_leaf(base,size,leaf,handler,original)?;}
        self.placed.push((base+leaf.at,bytes,entry,Some(original)));
        Ok(())
    }

    /// Retarget a pinned direct call; its original return address and ABI
    /// remain unchanged. The relay is retained for process lifetime.
    #[cfg(windows)]
    pub(crate) unsafe fn call(&mut self,base:usize,size:usize,site:&Site,
        handler:usize,original:&'static AtomicUsize)->Result<(),Error>{
        use std::sync::atomic::Ordering;
        use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
        use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READ,PAGE_EXECUTE_READWRITE,VirtualProtect};
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        self.placed.try_reserve(1).map_err(|_|Error::NoRoom)?;
        let _one=crate::console_insn::PATCHING.lock().unwrap_or_else(|e|e.into_inner());
        let target=unsafe{call_target(base,size,site)?};
        let bytes=unsafe{displaced(base,size,site)?};
        let at=base+site.at;
        self.call_relays.try_reserve(1).map_err(|_|Error::NoRoom)?;
        let relay=crate::tls::near(at,0).map_err(|_|Error::NoRoom)? as usize;
        self.call_relays.push(relay);
        let entry=call_entry(at,relay)?;
        let mut code=JUMP.to_vec();
        code.extend_from_slice(&(handler as u64).to_le_bytes());
        unsafe{
            let mut old=0;
            if VirtualProtect(relay as *const _,PAGE,PAGE_EXECUTE_READWRITE,&mut old)==0{return Err(Error::Protect);}
            std::ptr::copy_nonoverlapping(code.as_ptr(),relay as *mut u8,code.len());
            if VirtualProtect(relay as *const _,PAGE,PAGE_EXECUTE_READ,&mut old)==0
                || FlushInstructionCache(GetCurrentProcess(),relay as *const _,code.len())==0{return Err(Error::Protect);}
            publish_entry(at,&bytes,&entry)?;
        }
        original.store(target,Ordering::Release);
        self.placed.push((at,bytes,entry,Some(original)));
        Ok(())
    }

    pub(crate) fn commit(mut self) {
        self.placed.clear();
        self.call_relays.clear();
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            use std::sync::atomic::Ordering;
            let _one=crate::console_insn::PATCHING.lock().unwrap_or_else(|e|e.into_inner());
            for (target,bytes,entry,original) in self.placed.drain(..).rev() {
                // SAFETY: the title is still stopped and the transaction
                // owns the entrypoint. A mismatch cannot safely be ignored.
                unsafe {
                    if std::slice::from_raw_parts(target as *const u8,entry.len())!=entry.as_slice()
                        || publish_entry(target,&entry,&bytes).is_err() {
                        std::process::abort();
                    }
                }
                if let Some(original)=original {original.store(0,Ordering::Release);}
            }
            use windows_sys::Win32::System::Memory::{VirtualFree,MEM_RELEASE};
            for relay in self.call_relays.drain(..){
                if unsafe{VirtualFree(relay as *mut _,0,MEM_RELEASE)}==0{std::process::abort();}
            }
        }
        #[cfg(not(windows))]
        assert!(self.placed.is_empty());
    }
}

/// Complete verified leaf, adapted from Mandy #151's flush_hook.rs.
#[derive(Clone, Copy)]
pub struct Leaf {
    pub at: usize,
    pub len: usize,
    pub hash: &'static str,
}

pub fn leaf_entry(len: usize, handler: usize) -> Result<Vec<u8>, Error> {
    if !(JUMP_LEN..=PAGE).contains(&len) { return Err(Error::Length(len)); }
    let mut out = vec![0xcc; len];
    out[..JUMP.len()].copy_from_slice(&JUMP);
    out[JUMP.len()..JUMP_LEN].copy_from_slice(&(handler as u64).to_le_bytes());
    Ok(out)
}

/// # Safety
/// The complete mapped image is readable and no thread executes it.
pub unsafe fn leaf_bytes(base: usize, size: usize, leaf: &Leaf) -> Result<Vec<u8>, Error> {
    if !hash_ok(leaf.hash) { return Err(Error::NoHash); }
    if !(JUMP_LEN..=PAGE).contains(&leaf.len) { return Err(Error::Length(leaf.len)); }
    if base.checked_add(size).is_none() || leaf.at.checked_add(leaf.len).is_none_or(|end| end > size) {
        return Err(Error::Outside);
    }
    let target = base + leaf.at;
    if target % PAGE + leaf.len > PAGE { return Err(Error::CrossPage); }
    // SAFETY: checked complete image extent; copy owned bytes for rollback.
    let bytes = unsafe { std::slice::from_raw_parts(target as *const u8, leaf.len) };
    if blake3::hash(bytes).to_hex().as_str() != leaf.hash { return Err(Error::Differs); }
    Ok(bytes.to_vec())
}

/// Observe a complete position-independent leaf without changing its
/// original behavior. A private executable copy retains internal branches.
/// # Safety
/// As leaf_bytes. The pinned full leaf has no references outside its own
/// code (including RIP-relative operands), no external branch targets or
/// stack/unwind frame; handler and original have the exact leaf ABI.
#[cfg(windows)]
pub unsafe fn detour_leaf(base:usize,size:usize,leaf:&Leaf,handler:usize,
    original:&AtomicUsize)->Result<(),Error> {
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,VirtualProtect,MEM_COMMIT,MEM_RESERVE,MEM_RELEASE,PAGE_READWRITE,PAGE_EXECUTE_READ};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let _one=crate::console_insn::PATCHING.lock().unwrap_or_else(|e|e.into_inner());
    let bytes=unsafe {leaf_bytes(base,size,leaf)}?;
    let entry=leaf_entry(leaf.len,handler)?;
    // SAFETY: private page, never executable while it is written.
    unsafe {
        let copy=VirtualAlloc(std::ptr::null(),PAGE,MEM_RESERVE|MEM_COMMIT,PAGE_READWRITE);
        if copy.is_null(){return Err(Error::NoRoom);}
        std::ptr::copy_nonoverlapping(bytes.as_ptr(),copy.cast::<u8>(),bytes.len());
        let mut old=0;
        if VirtualProtect(copy,PAGE,PAGE_EXECUTE_READ,&mut old)==0
            || FlushInstructionCache(GetCurrentProcess(),copy,bytes.len())==0 {
            VirtualFree(copy,0,MEM_RELEASE);
            return Err(Error::Protect);
        }
        if let Err(e)=publish_entry(base+leaf.at,&bytes,&entry) {
            VirtualFree(copy,0,MEM_RELEASE);
            return Err(e);
        }
        original.store(copy as usize,Ordering::Release);
    }
    Ok(())
}

#[cfg(not(windows))]
pub unsafe fn detour_leaf(_:usize,_:usize,_:&Leaf,_:usize,_:&AtomicUsize)->Result<(),Error> {
    Err(Error::NoRoom)
}

/// Stand-in off Windows: nothing is ever placed.
///
/// # Safety
/// None needed.
#[cfg(not(windows))]
pub unsafe fn detour(_: usize, _: usize, _: &Site, _: usize, _: &AtomicUsize) -> Result<(), Error> {
    Err(Error::NoRoom)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leak_hash(bytes: &[u8]) -> &'static str {
        Box::leak(blake3::hash(bytes).to_hex().to_string().into_boxed_str())
    }

    #[test]
    fn direct_call_retarget_keeps_return_address_and_original_destination(){
        #[repr(align(4096))]
        struct Image([u8;64]);
        let mut image=Image([0u8;64]);
        let base=image.0.as_ptr() as usize;
        let entry=call_entry(base+8,base+40).unwrap();
        assert_eq!(entry[0],0xe8);
        image.0[8..13].copy_from_slice(&entry);
        let site=Site{at:8,len:5,hash:leak_hash(&entry),rip_relative:&[]};
        assert_eq!(unsafe{call_target(base,64,&site)},Ok(base+40));
        assert_eq!(unsafe{call_target(base,32,&site)},Err(Error::Outside));
        let bad=entry_code(base+8,5,base+40).unwrap();
        image.0[8..13].copy_from_slice(&bad);
        let site=Site{hash:leak_hash(&bad),..site};
        assert_eq!(unsafe{call_target(base,64,&site)},Err(Error::Differs));
    }

    #[cfg(windows)]
    #[test]
    fn call_transaction_restores_original_call_and_clears_publication(){
        use std::sync::atomic::Ordering;
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualProtect,VirtualFree,MEM_COMMIT,MEM_RESERVE,MEM_RELEASE,PAGE_READWRITE,PAGE_EXECUTE_READ};
        static ORIGINAL:AtomicUsize=AtomicUsize::new(0);
        extern "system" fn replacement()->u64{73}
        unsafe{
            let page=VirtualAlloc(std::ptr::null(),4096,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE).cast::<u8>();
            assert!(!page.is_null());
            // Win64 shadow space and stack alignment at the call.
            let prefix=[0x48,0x83,0xec,0x28];
            let suffix=[0x48,0x83,0xc4,0x28,0xc3];
            let base=page as usize;
            let bytes=call_entry(base+4,base+32).unwrap();
            std::ptr::copy_nonoverlapping(prefix.as_ptr(),page,prefix.len());
            std::ptr::copy_nonoverlapping(bytes.as_ptr(),page.add(4),5);
            std::ptr::copy_nonoverlapping(suffix.as_ptr(),page.add(9),suffix.len());
            let callee=[0xb8,19,0,0,0,0xc3];
            std::ptr::copy_nonoverlapping(callee.as_ptr(),page.add(32),callee.len());
            let mut old=0;
            assert_ne!(VirtualProtect(page.cast(),4096,PAGE_EXECUTE_READ,&mut old),0);
            let f:extern "system" fn()->u64=std::mem::transmute(page);
            assert_eq!(f(),19);
            let site=Site{at:4,len:5,hash:leak_hash(&bytes),rip_relative:&[]};
            {
                let mut tx=Transaction::new(1);
                tx.call(base,4096,&site,replacement as *const () as usize,&ORIGINAL).unwrap();
                assert_eq!(ORIGINAL.load(Ordering::Acquire),base+32);
                assert_eq!(f(),73);
            }
            assert_eq!(ORIGINAL.load(Ordering::Acquire),0);
            assert_eq!(f(),19);
            assert_ne!(VirtualFree(page.cast(),0,MEM_RELEASE),0);
        }
    }

    #[cfg(windows)]
    #[test]
    fn sixty_site_transaction_rolls_back_late_failure_and_commits_all_kinds(){
        use std::sync::atomic::Ordering;
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualProtect,VirtualFree,MEM_COMMIT,MEM_RESERVE,MEM_RELEASE,PAGE_READWRITE,PAGE_EXECUTE_READ};
        static ORIGINALS:[AtomicUsize;60]=[const{AtomicUsize::new(0)};60];
        extern "system" fn replacement()->u64{73}
        const STRIDE:usize=64;
        const CALLEE:usize=4032;
        let code=[0xb8,7,0,0,0,0xc3];
        let base=unsafe{VirtualAlloc(std::ptr::null(),PAGE,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE)} as usize;
        assert_ne!(base,0);
        let mut image=vec![0x90u8;PAGE];
        for i in 0..60{
            let at=i*STRIDE;
            if i%4==3{
                image[at..at+4].copy_from_slice(&[0x48,0x83,0xec,0x28]);
                image[at+4..at+9].copy_from_slice(&call_entry(base+at+4,base+CALLEE).unwrap());
                image[at+9..at+14].copy_from_slice(&[0x48,0x83,0xc4,0x28,0xc3]);
            }else{
                image[at..at+code.len()].copy_from_slice(&code);
            }
        }
        image[CALLEE..CALLEE+code.len()].copy_from_slice(&code);
        unsafe{
            std::ptr::copy_nonoverlapping(image.as_ptr(),base as *mut u8,PAGE);
            let mut old=0;
            assert_ne!(VirtualProtect(base as *const _,PAGE,PAGE_EXECUTE_READ,&mut old),0);
        }
        let place=|tx:&mut Transaction,i:usize|{
            let at=i*STRIDE;
            let hook=replacement as *const () as usize;
            unsafe{
                match i%4{
                    0=>tx.place(base,PAGE,&Site{at,len:5,hash:leak_hash(&image[at..at+5]),rip_relative:&[]},hook,&ORIGINALS[i]),
                    1=>tx.patch(base,PAGE,&Patch{at:at+1,len:4,hash:leak_hash(&image[at+1..at+5]),new:&[9,0,0,0]}),
                    2=>tx.leaf(base,PAGE,&Leaf{at,len:30,hash:leak_hash(&image[at..at+30])},hook,&ORIGINALS[i]),
                    _=>tx.call(base,PAGE,&Site{at:at+4,len:5,hash:leak_hash(&image[at+4..at+9]),rip_relative:&[]},hook,&ORIGINALS[i]),
                }
            }
        };
        let check=|committed:bool|{
            for i in 0..60{
                let f:extern "system" fn()->u64=unsafe{std::mem::transmute(base+i*STRIDE)};
                let expected=if !committed{7}else if i%4==1{9}else{73};
                assert_eq!(f(),expected,"site {i}");
                assert_eq!(ORIGINALS[i].load(Ordering::Acquire)!=0,committed && i%4!=1,"original {i}");
            }
        };
        check(false);
        {
            let mut tx=Transaction::new(60);
            for i in 0..59{place(&mut tx,i).unwrap();}
            // Reject the final site after every preceding operation has
            // published executable bytes and its original pointer.
            let bad=Site{at:59*STRIDE+4,len:5,hash:leak_hash(&[0u8;5]),rip_relative:&[]};
            assert_eq!(unsafe{tx.call(base,PAGE,&bad,replacement as *const () as usize,&ORIGINALS[59])},Err(Error::Differs));
        }
        assert_eq!(unsafe{std::slice::from_raw_parts(base as *const u8,PAGE)},image.as_slice());
        check(false);
        let mut tx=Transaction::new(60);
        for i in 0..60{place(&mut tx,i).unwrap();}
        tx.commit();
        check(true);
        assert_ne!(unsafe{VirtualFree(base as *mut _,0,MEM_RELEASE)},0);
    }

    #[test]
    fn a_site_is_whole_instructions_of_five_to_nineteen_bytes_with_its_displacements_inside() {
        let hash = leak_hash(b"x");
        let site = |len, rip: &'static [usize]| Site { at: 0, len, hash, rip_relative: rip };
        assert_eq!(well_formed(&site(4, &[])), Err(Error::Length(4)));
        assert_eq!(well_formed(&site(20, &[])), Err(Error::Length(20)));
        assert_eq!(well_formed(&site(7, &[4])), Err(Error::Displacement(4)));
        assert_eq!(well_formed(&site(7, &[3])), Ok(()));
        assert_eq!(well_formed(&site(9, &[3,4])),Err(Error::Displacement(4)));
        assert_eq!(well_formed(&site(5, &[])), Ok(()));
        let upper = Site { hash: "B5F350944D522A7931D90CCF29586793029E98B63A69DBAC975909953924A23D", ..site(7, &[]) };
        assert_eq!(well_formed(&upper), Err(Error::NoHash));
        assert_eq!(well_formed(&Site { hash: "", ..site(7, &[]) }), Err(Error::NoHash));
    }

    #[test]
    fn the_displaced_bytes_are_read_only_when_their_hash_matches() {
        let image: Vec<u8> = (0..64u8).collect();
        let base = image.as_ptr() as usize;
        let ok = Site { at: 8, len: 7, hash: leak_hash(&image[8..15]), rip_relative: &[] };
        // SAFETY: the image is ours and readable.
        assert_eq!(unsafe { displaced(base, image.len(), &ok) }, Ok(image[8..15].to_vec()));
        let other = Site { hash: leak_hash(&image[9..16]), ..ok };
        // SAFETY: as above.
        assert_eq!(unsafe { displaced(base, image.len(), &other) }, Err(Error::Differs));
        let outside = Site { at: 60, ..ok };
        // SAFETY: as above (the range is checked before anything is read).
        assert_eq!(unsafe { displaced(base, image.len(), &outside) }, Err(Error::Outside));
        let wrapping = Site { at: usize::MAX - 2, ..ok };
        // SAFETY: as above.
        assert_eq!(unsafe { displaced(base, image.len(), &wrapping) }, Err(Error::Outside));
    }

    #[test]
    fn the_slot_relays_to_the_handler_runs_the_copy_and_jumps_back_past_it() {
        let target = 0x1_4000_1000;
        let relay = 0x1_3fff_0000;
        let handler = 0x7ff6_1234_5678;
        let displaced = [0x55, 0x56, 0x57, 0x48, 0x83, 0xEC, 0x40];
        let code = slot_code(target, &displaced, &[], handler, relay).unwrap();
        assert_eq!(code.len(), JUMP_LEN + displaced.len() + JUMP_LEN);
        assert!(code.len() <= SLOT);
        assert_eq!(code[..6], JUMP);
        assert_eq!(u64::from_le_bytes(code[6..14].try_into().unwrap()), handler as u64);
        assert_eq!(code[14..21], displaced);
        assert_eq!(code[21..27], JUMP);
        assert_eq!(u64::from_le_bytes(code[27..35].try_into().unwrap()), (target + 7) as u64);
    }

    #[test]
    fn a_rip_relative_operand_still_addresses_what_it_did_from_the_copy() {
        // mov rax, [rip + disp]: REX.W 8B /0 with ModRM 05, the displacement
        // at offset 3, the instruction 7 bytes long.
        let target: usize = 0x1_4248_ff90;
        let data: usize = 0x1_4600_0010;
        let disp = i32::try_from(data as i64 - (target + 7) as i64).unwrap();
        let mut displaced = vec![0x48, 0x8B, 0x05];
        displaced.extend_from_slice(&disp.to_le_bytes());
        for relay in [target - 0x3000_0000, target + 0x2000_0000, target - 0x10_0000] {
            let code = slot_code(target, &displaced, &[3], 0x1000, relay).unwrap();
            let copy = relay + JUMP_LEN;
            let moved = i32::from_le_bytes(code[JUMP_LEN + 3..JUMP_LEN + 7].try_into().unwrap());
            assert_eq!((copy + 7).wrapping_add_signed(moved as isize), data, "relay {relay:#x}");
            // The rest of the instruction is unchanged.
            assert_eq!(code[JUMP_LEN..JUMP_LEN + 3], displaced[..3]);
        }
        // Without the re-aiming (the negative control), the copy would read
        // somewhere else.
        let relay = target - 0x3000_0000;
        let code = slot_code(target, &displaced, &[], 0x1000, relay).unwrap();
        let kept = i32::from_le_bytes(code[JUMP_LEN + 3..JUMP_LEN + 7].try_into().unwrap());
        assert_ne!((relay + JUMP_LEN + 7).wrapping_add_signed(kept as isize), data);
    }

    #[test]
    fn what_a_32_bit_displacement_cannot_reach_is_refused() {
        let target: usize = 0x1_4000_0000;
        let mut displaced = vec![0x48, 0x8B, 0x05];
        displaced.extend_from_slice(&0x7000_0000i32.to_le_bytes());
        let far = target - 0x7000_0000;
        assert!(matches!(slot_code(target, &displaced, &[3], 0, far), Err(Error::Reach(_))));
        assert!(matches!(entry_code(target, 7, target + 0x9000_0000), Err(Error::Reach(_))));
        assert_eq!(slot_code(target, &displaced[..4], &[], 0, target), Err(Error::Length(4)));
        assert_eq!(slot_code(target, &displaced, &[4], 0, target), Err(Error::Displacement(4)));
    }

    #[test]
    fn the_entry_jumps_to_the_relay_and_traps_over_the_rest() {
        let target = 0x1_4f80_0240;
        for relay in [target - 0x4000_0000, target + 0x10, target + 0x3fff_0000] {
            let code = entry_code(target, 7, relay).unwrap();
            assert_eq!(code.len(), 7);
            assert_eq!(code[0], 0xE9);
            let jump = i32::from_le_bytes(code[1..5].try_into().unwrap());
            assert_eq!((target + 5).wrapping_add_signed(jump as isize), relay);
            assert_eq!(code[5..], [0xCC, 0xCC]);
        }
        assert_eq!(entry_code(target, 5, target).unwrap().len(), 5);
        assert_eq!(entry_code(target, 3, target), Err(Error::Length(3)));
    }

    #[test]
    fn a_page_serves_functions_in_reach_until_it_is_full() {
        let target = 0x1_4000_0000;
        let pages = [(target + REACH + PAGE, 0), (target - PAGE, PAGE - SLOT + 1), (target + 0x1000_0000, 0)];
        assert_eq!(page_for(&pages, target), Some(2), "the first is out of reach, the second full");
        assert_eq!(page_for(&pages[..2], target), None);
        assert_eq!(page_for(&[(target - PAGE, PAGE - SLOT)], target), Some(0), "room for exactly one more");
    }

    #[test]
    fn short_instruction_patch_requires_exact_extent_and_hash() {
        let image=vec![0u8;8192];
        let base=image.as_ptr() as usize;
        let at=(PAGE-base%PAGE)%PAGE;
        let patch=Patch{at,len:4,hash:leak_hash(&[0;4]),new:&[1,2,3,4]};
        assert_eq!(unsafe{patch.original(base,image.len())},Ok(vec![0;4]));
        assert_eq!(unsafe{Patch{hash:leak_hash(&[1;4]),..patch}.original(base,image.len())},Err(Error::Differs));
        assert_eq!(unsafe{patch.original(base,at+3)},Err(Error::Outside));
        assert_eq!(unsafe{Patch{len:5,..patch}.original(base,image.len())},Err(Error::Length(5)));
    }

    #[cfg(windows)]
    #[test]
    fn short_instruction_rewrite_rolls_back_with_detours() {
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,VirtualProtect,MEM_COMMIT,MEM_RESERVE,MEM_RELEASE,PAGE_READWRITE,PAGE_EXECUTE_READ};
        let base=unsafe{VirtualAlloc(std::ptr::null(),PAGE,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE)} as usize;
        assert_ne!(base,0);
        // Synthetic function: mov eax,7; ret. Rewrite the 4-byte immediate.
        let code=[0xb8,7,0,0,0,0xc3];
        unsafe{
            std::ptr::copy_nonoverlapping(code.as_ptr(),base as *mut u8,code.len());
            let mut old=0;
            assert_ne!(VirtualProtect(base as *const _,PAGE,PAGE_EXECUTE_READ,&mut old),0);
        }
        let call:extern "system" fn()->u32=unsafe{std::mem::transmute(base)};
        let patch=Patch{at:1,len:4,hash:leak_hash(&code[1..5]),new:&[9,0,0,0]};
        {
            let mut txn=Transaction::new(1);
            unsafe{txn.patch(base,PAGE,&patch)}.unwrap();
            assert_eq!(call(),9);
            assert_eq!(unsafe{txn.patch(base,PAGE,&patch)},Err(Error::Differs));
        }
        assert_eq!(call(),7);
        let mut txn=Transaction::new(1);
        unsafe{txn.patch(base,PAGE,&patch)}.unwrap();
        txn.commit();
        assert_eq!(call(),9);
        assert_ne!(unsafe{VirtualFree(base as *mut _,0,MEM_RELEASE)},0);
    }

    #[test]
    fn full_leaf_entry_and_extent_are_checked() {
        let code = leaf_entry(30, 0x1234).unwrap();
        assert_eq!(&code[..6], &JUMP);
        assert_eq!(u64::from_le_bytes(code[6..14].try_into().unwrap()), 0x1234);
        assert!(code[14..].iter().all(|&b| b == 0xcc));
        assert!(leaf_entry(13, 0).is_err());
        let mut image = vec![0u8; 8192];
        let base = image.as_mut_ptr() as usize;
        let at = (PAGE - base % PAGE) % PAGE;
        let leaf = Leaf { at, len: 30, hash: leak_hash(&[0u8; 30]) };
        assert_eq!(unsafe { leaf_bytes(base, image.len(), &leaf) }, Ok(vec![0;30]));
        image[at+29]=1;
        assert_eq!(unsafe { leaf_bytes(base, image.len(), &leaf) }, Err(Error::Differs));
        assert_eq!(unsafe { leaf_bytes(base, at+29, &leaf) }, Err(Error::Outside));
        let crossed = Leaf { at: at+PAGE-1, ..leaf };
        // Use the full mapped length only if the crossed extent fits.
        if crossed.at + crossed.len <= image.len() {
            assert_eq!(unsafe { leaf_bytes(base,image.len(),&crossed) }, Err(Error::CrossPage));
        }
    }

    #[cfg(windows)]
    #[test]
    fn complete_leaf_keeps_original_internal_branch_and_result() {
        use std::sync::atomic::Ordering;
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualProtect,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE,PAGE_EXECUTE_READ};
        static ORIGINAL:AtomicUsize=AtomicUsize::new(0);
        extern "system" fn handler(a:u64)->u64 {
            let original:extern "system" fn(u64)->u64=unsafe{std::mem::transmute(ORIGINAL.load(Ordering::Acquire))};
            original(a)+100
        }
        // Our own leaf: jump over a trap to mov rax,rcx; add rax,1; ret.
        let mut code=vec![0xeb,0x01,0xcc,0x48,0x89,0xc8,0x48,0x83,0xc0,0x01,0xc3];
        code.resize(30,0x90);
        let page=unsafe{VirtualAlloc(std::ptr::null(),PAGE,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE)} as usize;
        assert_ne!(page,0);
        unsafe {
            std::ptr::copy_nonoverlapping(code.as_ptr(),page as *mut u8,code.len());
            let mut old=0;
            assert_ne!(VirtualProtect(page as *const _,PAGE,PAGE_EXECUTE_READ,&mut old),0);
        }
        let call:extern "system" fn(u64)->u64=unsafe{std::mem::transmute(page)};
        assert_eq!(call(7),8);
        let leaf=Leaf{at:0,len:30,hash:leak_hash(&code)};
        unsafe{detour_leaf(page,PAGE,&leaf,handler as *const () as usize,&ORIGINAL)}.unwrap();
        assert_eq!(call(7),108);
    }

    /// A detour of a function of ours, run: the handler is called in its
    /// place, calls the function as it was through `original`, and the
    /// function's RIP-relative load, moved into the copy, still reads its
    /// own data.
    #[cfg(windows)]
    #[test]
    fn a_detoured_function_runs_the_handler_which_runs_the_original() {
        use std::sync::atomic::Ordering;
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_READWRITE, VirtualAlloc, VirtualProtect,
        };

        static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
        extern "system" fn handler(a: u64) -> u64 {
            // SAFETY: the copy of the function, its signature.
            let original: extern "system" fn(u64) -> u64 =
                unsafe { std::mem::transmute(ORIGINAL.load(Ordering::Acquire)) };
            original(a) + 1000
        }

        // The "image": one page of code and data. The function at +0x100:
        //   mov rax, [rip + to the data at +0x800]  ; 7 bytes, displaced
        //   add rax, rcx                             ; 3 bytes
        //   ret
        // padded with traps; the data is 40.
        // SAFETY: a fresh allocation.
        let page = unsafe { VirtualAlloc(std::ptr::null(), PAGE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) } as usize;
        assert_ne!(page, 0);
        let image = page;
        let f = image + 0x100;
        let data = image + 0x800;
        let disp = i32::try_from(data as i64 - (f + 7) as i64).unwrap();
        let mut code = vec![0x48, 0x8B, 0x05];
        code.extend_from_slice(&disp.to_le_bytes());
        code.extend_from_slice(&[0x48, 0x01, 0xC8, 0xC3]);
        // SAFETY: our page, writable.
        unsafe {
            std::ptr::write_bytes(image as *mut u8, 0xCC, PAGE);
            std::ptr::copy_nonoverlapping(code.as_ptr(), f as *mut u8, code.len());
            std::ptr::write_unaligned(data as *mut u64, 40);
            let mut old = 0;
            assert_ne!(VirtualProtect(image as *const _, PAGE, PAGE_EXECUTE_READ, &mut old), 0);
        }
        // SAFETY: our function, as written.
        let call: extern "system" fn(u64) -> u64 = unsafe { std::mem::transmute(f) };
        assert_eq!(call(2), 42);

        let site = Site { at: 0x100, len: 7, hash: leak_hash(&code[..7]), rip_relative: &[3] };
        // SAFETY: our page holds the function; nothing else runs it.
        unsafe { detour(image, PAGE, &site, handler as *const () as usize, &ORIGINAL) }.unwrap();
        assert_eq!(call(2), 1042, "the handler ran, and the original through it");
        assert_eq!(call(5), 1045);

        // Another build's bytes are refused, and the function stays as it is.
        let other = Site { hash: leak_hash(&[0u8; 7]), ..site };
        static UNUSED: AtomicUsize = AtomicUsize::new(0);
        // SAFETY: as above.
        assert_eq!(unsafe { detour(image, PAGE, &other, handler as *const () as usize, &UNUSED) }, Err(Error::Differs));
        assert_eq!(UNUSED.load(Ordering::Relaxed), 0);

        // A second independent synthetic function has the same code, but
        // a different RIP displacement. Force failure after placing it,
        // then execute the real restored entrypoint, not a mock rollback.
        let second=image+0x200;
        let mut second_code=code.clone();
        let disp=i32::try_from(data as i64-(second+7) as i64).unwrap();
        second_code[3..7].copy_from_slice(&disp.to_le_bytes());
        unsafe {
            let mut old=0;
            assert_ne!(VirtualProtect(image as *const _,PAGE,PAGE_READWRITE,&mut old),0);
            std::ptr::copy_nonoverlapping(second_code.as_ptr(),second as *mut u8,second_code.len());
            assert_ne!(VirtualProtect(image as *const _,PAGE,PAGE_EXECUTE_READ,&mut old),0);
        }
        static SECOND:AtomicUsize=AtomicUsize::new(0);
        let second_site=Site{at:0x200,len:7,hash:leak_hash(&second_code[..7]),rip_relative:&[3]};
        {
            let mut transaction=Transaction::new(2);
            unsafe {transaction.place(image,PAGE,&second_site,handler as *const () as usize,&SECOND)}.unwrap();
            assert_ne!(SECOND.load(Ordering::Acquire),0);
            assert!(unsafe {transaction.place(image,PAGE,&other,handler as *const () as usize,&UNUSED)}.is_err());
        }
        assert_eq!(SECOND.load(Ordering::Acquire),0);
        assert_eq!(unsafe {displaced(image,PAGE,&second_site)},Ok(second_code[..7].to_vec()));
        let call_second:extern "system" fn(u64)->u64=unsafe {std::mem::transmute(second)};
        assert_eq!(call_second(2),42);
    }
}
