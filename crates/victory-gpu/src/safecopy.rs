//! Copies between our memory and the title's that fail instead of faulting.
//!
//! Title memory may be unmapped, remapped or made read-only by the title's
//! other threads while we copy it, so copies went through the kernel
//! (`ReadProcessMemory`, `NtWriteVirtualMemory`), which reports a missing
//! page instead of faulting: some 35,000 calls a frame, each of which locks
//! the pages it copies, 39 ms of kernel time on the submitting thread alone.
//!
//! [`copy`] is one `rep movsb`. A fault in it is taken by the handler of
//! [`crate::watch`] (`on_write`, the first in the process), which opens a
//! block we guard ourselves and lets the copy go on, and otherwise sends it
//! to its failing exit.

use std::sync::OnceLock;
use std::sync::atomic::Ordering;

std::arch::global_asm!(
    ".globl victory_safe_copy",
    ".globl victory_safe_copy_at",
    ".globl victory_safe_copy_after",
    ".globl victory_safe_copy_failed",
    // rcx destination, rdx source, r8 bytes; eax: whether all were copied.
    // A leaf that leaves the stack alone (the two registers it must give
    // back are kept in volatile ones), so a stack walk through it works.
    "victory_safe_copy:",
    "mov r10, rsi",
    "mov r11, rdi",
    "mov rdi, rcx",
    "mov rsi, rdx",
    "mov rcx, r8",
    "victory_safe_copy_at:",
    "rep movsb",
    "victory_safe_copy_after:",
    "mov eax, 1",
    "mov rsi, r10",
    "mov rdi, r11",
    "ret",
    "victory_safe_copy_failed:",
    "xor eax, eax",
    "mov rsi, r10",
    "mov rdi, r11",
    "ret",
    // Larp a02f9164 copy_known: the mapped source either reads exactly or
    // fails; unlike the ordinary copier it must not materialize lazy
    // pages or take guard locks while the event registry is held.
    ".globl victory_event_copy",
    ".globl victory_event_copy_at",
    ".globl victory_event_copy_after",
    ".globl victory_event_copy_failed",
    "victory_event_copy:",
    "mov r10, rsi",
    "mov r11, rdi",
    "mov rdi, rcx",
    "mov rsi, rdx",
    "mov rcx, r8",
    "victory_event_copy_at:",
    "rep movsb",
    "victory_event_copy_after:",
    "sfence",
    "mov eax, 1",
    "mov rsi, r10",
    "mov rdi, r11",
    "ret",
    "victory_event_copy_failed:",
    "sfence",
    "xor eax, eax",
    "mov rsi, r10",
    "mov rdi, r11",
    "ret",
    // Streaming stores avoid read-for-ownership on an exclusive cold mapped snapshot.
    // Windows x64 volatile registers only; the event handler discards faults.
    ".globl victory_event_stream",
    ".globl victory_event_stream_at",
    ".globl victory_event_stream_after",
    ".globl victory_event_stream_failed",
    "victory_event_stream:",
    "victory_event_stream_at:",
    "vmovdqu ymm0, ymmword ptr [rdx + 0]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovdqu ymm4, ymmword ptr [rdx + 128]",
    "vmovdqu ymm5, ymmword ptr [rdx + 160]",
    "vmovntdq ymmword ptr [rcx + 0], ymm0",
    "vmovntdq ymmword ptr [rcx + 32], ymm1",
    "vmovntdq ymmword ptr [rcx + 64], ymm2",
    "vmovntdq ymmword ptr [rcx + 96], ymm3",
    "vmovntdq ymmword ptr [rcx + 128], ymm4",
    "vmovntdq ymmword ptr [rcx + 160], ymm5",
    "vmovdqu ymm0, ymmword ptr [rdx + 192]",
    "vmovdqu ymm1, ymmword ptr [rdx + 224]",
    "vmovntdq ymmword ptr [rcx + 192], ymm0",
    "vmovntdq ymmword ptr [rcx + 224], ymm1",
    "add rcx, 256",
    "add rdx, 256",
    "sub r8, 256",
    "jnz victory_event_stream_at",
    "victory_event_stream_after:",
    "sfence",
    "vzeroupper",
    "mov eax, 1",
    "ret",
    "victory_event_stream_failed:",
    "sfence",
    "vzeroupper",
    "xor eax, eax",
    "ret",
    // Fused immutable event snapshot and exact changed-page detection.
    // rcx dst, rdx src, r8 prior, r9 pages (1..=16). Bit 63 means
    // the source faulted; the caller discards the whole partial capture.
    // Only Windows x64 volatile integer/vector registers are touched.
    ".globl victory_event_compare",
    ".globl victory_event_compare_at",
    ".globl victory_event_compare_after",
    ".globl victory_event_compare_failed",
    "victory_event_compare:",
    "xor r10d, r10d",
    "xor r11d, r11d",
    "5:",
    "vpxor ymm2, ymm2, ymm2",
    "vpxor ymm3, ymm3, ymm3",
    "mov eax, 64",
    "6:",
    "victory_event_compare_at:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "victory_event_compare_after:",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vpxor ymm0, ymm0, ymmword ptr [r8]",
    "vpxor ymm1, ymm1, ymmword ptr [r8 + 32]",
    "vpor ymm2, ymm2, ymm0",
    "vpor ymm3, ymm3, ymm1",
    "add rcx, 64",
    "add rdx, 64",
    "add r8, 64",
    "dec eax",
    "jnz 6b",
    "vpor ymm2, ymm2, ymm3",
    "vptest ymm2, ymm2",
    "jz 7f",
    "bts r10, r11",
    "7:",
    "inc r11",
    "cmp r11, r9",
    "jb 5b",
    "mov rax, r10",
    "vzeroupper",
    "ret",
    "victory_event_compare_failed:",
    "mov rax, 0x8000000000000000",
    "vzeroupper",
    "ret",
    // Exact sparse page capture: compare until the first mismatching
    // vector pair, reconstruct only its already-matched prefix from the
    // immutable prior snapshot, then copy the remaining source once.
    // Unchanged pages need no output stores. Dense late mismatches fall
    // back to the original fused loop within this 16-page group.
    // rcx dst, rdx src, r8 prior, r9 pages. Low 16 bits are changed pages;
    // bit 63 means a fault. Only Windows x64 volatile registers are used.
    ".globl victory_event_sparse",
    ".globl victory_event_sparse_at",
    ".globl victory_event_sparse_after",
    ".globl victory_event_sparse_failed",
    "victory_event_sparse:",
    "xor r10d, r10d",
    // Keep the 1..16 page count in the high half of r11; its low
    // half is the page index (BTS uses only its low six bits).
    "shl r9, 32",
    "mov r11, r9",
    ".Ldr15_spage:",
    "btr r10, 34",
    "mov eax, 32",
    ".Ldr15_scan:",
    "victory_event_sparse_at:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    // Retain all four live vectors; only one branch per 128 bytes.
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vpxor ymm4, ymm0, ymmword ptr [r8]",
    "vpxor ymm5, ymm1, ymmword ptr [r8 + 32]",
    "vpor ymm4, ymm4, ymm5",
    "vpxor ymm5, ymm2, ymmword ptr [r8 + 64]",
    "vpor ymm4, ymm4, ymm5",
    "vpxor ymm5, ymm3, ymmword ptr [r8 + 96]",
    "vpor ymm4, ymm4, ymm5",
    "vptest ymm4, ymm4",
    "jnz .Ldr15_changed",
    "add rcx, 128",
    "add rdx, 128",
    "add r8, 128",
    "dec eax",
    "jnz .Ldr15_scan",
    "jmp .Ldr15_next",
    ".Ldr15_changed:",
    "bts r10, r11",
    // Bits 32/33/34 are internal late-mismatch/full-loop hints.
    "cmp eax, 16",
    "ja .Ldr15_early",
    "bt r10, 32",
    "jnc .Ldr15_firstlate",
    "bts r10, 33",
    ".Ldr15_firstlate:",
    "bts r10, 32",
    "bts r10, 34",
    ".Ldr15_early:",
    "mov r9d, eax",
    "sub r9d, 32",
    "shl r9d, 7",
    "movsxd r9, r9d",
    "test r9, r9",
    "jz .Ldr15_store",
    ".Ldr15_prefix:",
    "vmovdqu ymm4, ymmword ptr [r8 + r9]",
    "vmovdqu ymm5, ymmword ptr [r8 + r9 + 32]",
    "vmovdqu ymmword ptr [rcx + r9], ymm4",
    "vmovdqu ymmword ptr [rcx + r9 + 32], ymm5",
    "add r9, 64",
    "jnz .Ldr15_prefix",
    ".Ldr15_store:",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vmovdqu ymmword ptr [rcx + 64], ymm2",
    "vmovdqu ymmword ptr [rcx + 96], ymm3",
    "add rcx, 128",
    "add rdx, 128",
    "add r8, 128",
    "dec eax",
    "jz .Ldr15_next",
    // The existing tail loop counts 64-byte pairs.
    "shl eax, 1",
    ".Ldr15_tail:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "add rcx, 64",
    "add rdx, 64",
    "add r8, 64",
    "dec eax",
    "jnz .Ldr15_tail",
    ".Ldr15_next:",
    "inc r11",
    "mov r9, r11",
    "shr r9, 32",
    "cmp r11d, r9d",
    "jae .Ldr15_done",
    "bt r10, 33",
    "jc .Ldr15_fullpage",
    "bt r10, 34",
    "jnc .Ldr15_spage",
    ".Ldr15_fullpage:",
    "vpxor ymm2, ymm2, ymm2",
    "vpxor ymm3, ymm3, ymm3",
    "mov eax, 64",
    ".Ldr15_full_loop:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vpxor ymm0, ymm0, ymmword ptr [r8]",
    "vpxor ymm1, ymm1, ymmword ptr [r8 + 32]",
    "vpor ymm2, ymm2, ymm0",
    "vpor ymm3, ymm3, ymm1",
    "add rcx, 64",
    "add rdx, 64",
    "add r8, 64",
    "dec eax",
    "jnz .Ldr15_full_loop",
    "vpor ymm2, ymm2, ymm3",
    "vptest ymm2, ymm2",
    "jz .Ldr15_fullsame",
    "bts r10, r11",
    "bts r10, 34",
    "jmp .Ldr15_next",
    ".Ldr15_fullsame:",
    "btr r10, 34",
    "jmp .Ldr15_next",
    "victory_event_sparse_after:",
    ".Ldr15_done:",
    // Low 16 bits are the exact mask; bit 32 is a late-mismatch hint.
    "mov rax, r10",
    "vzeroupper",
    "ret",
    "victory_event_sparse_failed:",
    "mov rax, 0x8000000000000000",
    "vzeroupper",
    "ret",
    // Exclusive, detached CPU snapshot. Compare before writing each
    // vector; equal prefixes already exist in their final allocation.
    // No published cache or earlier capture may own this destination.
    ".globl victory_event_inplace",
    ".globl victory_event_inplace_at",
    ".globl victory_event_inplace_after",
    ".globl victory_event_inplace_failed",
    "victory_event_inplace:",
    "xor r10d, r10d",
    "xor r11d, r11d",
    ".Ldr15_ip_page:",
    "mov eax, 32",
    ".Ldr15_ip_scan:",
    "victory_event_inplace_at:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vpxor ymm4, ymm0, ymmword ptr [rcx]",
    "vpxor ymm5, ymm1, ymmword ptr [rcx + 32]",
    "vpor ymm4, ymm4, ymm5",
    "vpxor ymm5, ymm2, ymmword ptr [rcx + 64]",
    "vpor ymm4, ymm4, ymm5",
    "vpxor ymm5, ymm3, ymmword ptr [rcx + 96]",
    "vpor ymm4, ymm4, ymm5",
    "vptest ymm4, ymm4",
    "jnz .Ldr15_ip_changed",
    "add rcx, 128",
    "add rdx, 128",
    "dec eax",
    "jnz .Ldr15_ip_scan",
    "jmp .Ldr15_ip_next",
    ".Ldr15_ip_changed:",
    "bts r10, r11",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vmovdqu ymmword ptr [rcx + 64], ymm2",
    "vmovdqu ymmword ptr [rcx + 96], ymm3",
    "add rcx, 128",
    "add rdx, 128",
    "dec eax",
    "jz .Ldr15_ip_next",
    // The remaining page is already known changed. Peel one 128-byte
    // group for odd counts, then copy 256 bytes per branch. No read or
    // write may cross this page or the fault-recovery instruction range.
    "test eax, 1",
    "jz .Ldr15_ip_tail_wide",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vmovdqu ymmword ptr [rcx + 64], ymm2",
    "vmovdqu ymmword ptr [rcx + 96], ymm3",
    "add rcx, 128",
    "add rdx, 128",
    "dec eax",
    "jz .Ldr15_ip_next",
    ".Ldr15_ip_tail_wide:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vmovdqu ymmword ptr [rcx + 64], ymm2",
    "vmovdqu ymmword ptr [rcx + 96], ymm3",
    "vmovdqu ymm0, ymmword ptr [rdx + 128]",
    "vmovdqu ymm1, ymmword ptr [rdx + 160]",
    "vmovdqu ymm2, ymmword ptr [rdx + 192]",
    "vmovdqu ymm3, ymmword ptr [rdx + 224]",
    "vmovdqu ymmword ptr [rcx + 128], ymm0",
    "vmovdqu ymmword ptr [rcx + 160], ymm1",
    "vmovdqu ymmword ptr [rcx + 192], ymm2",
    "vmovdqu ymmword ptr [rcx + 224], ymm3",
    "add rcx, 256",
    "add rdx, 256",
    "sub eax, 2",
    "jnz .Ldr15_ip_tail_wide",
    ".Ldr15_ip_next:",
    "inc r11",
    "cmp r11, r8",
    "jb .Ldr15_ip_page",
    "victory_event_inplace_after:",
    "mov rax, r10",
    "vzeroupper",
    "ret",
    "victory_event_inplace_failed:",
    "mov rax, 0x8000000000000000",
    "vzeroupper",
    "ret",
    // Dense watched captures already own the old snapshot. Cache the
    // first mismatching group, then stream the remaining exact page.
    // 64-byte alignment is checked by the Rust caller; fault exits fence.
    ".globl victory_event_inplace_stream",
    ".globl victory_event_inplace_stream_at",
    ".globl victory_event_inplace_stream_after",
    ".globl victory_event_inplace_stream_failed",
    "victory_event_inplace_stream:",
    "xor r10d, r10d",
    "xor r11d, r11d",
    ".Ldr15_ips_page:",
    "mov eax, 32",
    ".Ldr15_ips_scan:",
    "victory_event_inplace_stream_at:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vpxor ymm4, ymm0, ymmword ptr [rcx]",
    "vpxor ymm5, ymm1, ymmword ptr [rcx + 32]",
    "vpor ymm4, ymm4, ymm5",
    "vpxor ymm5, ymm2, ymmword ptr [rcx + 64]",
    "vpor ymm4, ymm4, ymm5",
    "vpxor ymm5, ymm3, ymmword ptr [rcx + 96]",
    "vpor ymm4, ymm4, ymm5",
    "vptest ymm4, ymm4",
    "jnz .Ldr15_ips_changed",
    "add rcx, 128",
    "add rdx, 128",
    "dec eax",
    "jnz .Ldr15_ips_scan",
    "jmp .Ldr15_ips_next",
    ".Ldr15_ips_changed:",
    "bts r10, r11",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vmovdqu ymmword ptr [rcx + 64], ymm2",
    "vmovdqu ymmword ptr [rcx + 96], ymm3",
    "add rcx, 128",
    "add rdx, 128",
    "dec eax",
    "jz .Ldr15_ips_next",
    // The remaining page is already known changed. Peel one 128-byte
    // group for odd counts, then copy 256 bytes per branch. No read or
    // write may cross this page or the fault-recovery instruction range.
    "test eax, 1",
    "jz .Ldr15_ips_tail_wide",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovntdq ymmword ptr [rcx], ymm0",
    "vmovntdq ymmword ptr [rcx + 32], ymm1",
    "vmovntdq ymmword ptr [rcx + 64], ymm2",
    "vmovntdq ymmword ptr [rcx + 96], ymm3",
    "add rcx, 128",
    "add rdx, 128",
    "dec eax",
    "jz .Ldr15_ips_next",
    ".Ldr15_ips_tail_wide:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovntdq ymmword ptr [rcx], ymm0",
    "vmovntdq ymmword ptr [rcx + 32], ymm1",
    "vmovntdq ymmword ptr [rcx + 64], ymm2",
    "vmovntdq ymmword ptr [rcx + 96], ymm3",
    "vmovdqu ymm0, ymmword ptr [rdx + 128]",
    "vmovdqu ymm1, ymmword ptr [rdx + 160]",
    "vmovdqu ymm2, ymmword ptr [rdx + 192]",
    "vmovdqu ymm3, ymmword ptr [rdx + 224]",
    "vmovntdq ymmword ptr [rcx + 128], ymm0",
    "vmovntdq ymmword ptr [rcx + 160], ymm1",
    "vmovntdq ymmword ptr [rcx + 192], ymm2",
    "vmovntdq ymmword ptr [rcx + 224], ymm3",
    "add rcx, 256",
    "add rdx, 256",
    "sub eax, 2",
    "jnz .Ldr15_ips_tail_wide",
    ".Ldr15_ips_next:",
    "inc r11",
    "cmp r11, r8",
    "jb .Ldr15_ips_page",
    "victory_event_inplace_stream_after:",
    "sfence",
    "mov rax, r10",
    "vzeroupper",
    "ret",
    "victory_event_inplace_stream_failed:",
    "sfence",
    "mov rax, 0x8000000000000000",
    "vzeroupper",
    "ret",
    ".globl victory_wc_lines",
    ".globl victory_wc_at",
    ".globl victory_wc_after",
    ".globl victory_wc_failed",
    "victory_wc_lines:",
    "victory_wc_at:",
    "movntdqa xmm0, xmmword ptr [rdx]",
    "movntdqa xmm1, xmmword ptr [rdx + 16]",
    "movntdqa xmm2, xmmword ptr [rdx + 32]",
    "movntdqa xmm3, xmmword ptr [rdx + 48]",
    "movdqu xmmword ptr [rcx], xmm0",
    "movdqu xmmword ptr [rcx + 16], xmm1",
    "movdqu xmmword ptr [rcx + 32], xmm2",
    "movdqu xmmword ptr [rcx + 48], xmm3",
    "victory_wc_after:",
    "add rdx, 64",
    "add rcx, 64",
    "dec r8",
    "jnz victory_wc_at",
    "mfence",
    "mov eax, 1",
    "ret",
    "victory_wc_failed:",
    "mfence",
    "xor eax, eax",
    "ret",
    ".globl victory_safe_changed",
    ".globl victory_safe_changed_at",
    ".globl victory_safe_changed_after",
    ".globl victory_safe_changed_failed",
    // rcx title memory, rdx what was last seen there, r8 records of 32
    // bytes, r9 a bit per record (zeroed by the caller): each record of
    // title memory is read once; where it differs from the one last seen it
    // goes over that one, and then its bit is set. eax: whether all could
    // be read (where one could not, those before it are done).
    "victory_safe_changed:",
    "xor r10d, r10d",
    "test r8, r8",
    "jz 3f",
    "2:",
    "victory_safe_changed_at:",
    "vmovdqu ymm0, ymmword ptr [rcx]",
    "victory_safe_changed_after:",
    "vpcmpeqb ymm1, ymm0, ymmword ptr [rdx]",
    "vpmovmskb eax, ymm1",
    "cmp eax, -1",
    "je 4f",
    "vmovdqu ymmword ptr [rdx], ymm0",
    "bts qword ptr [r9], r10",
    "4:",
    "add rcx, 32",
    "add rdx, 32",
    "inc r10",
    "cmp r10, r8",
    "jb 2b",
    "3:",
    "vzeroupper",
    "mov eax, 1",
    "ret",
    "victory_safe_changed_failed:",
    "vzeroupper",
    "xor eax, eax",
    "ret",
);

unsafe extern "system" {
    fn victory_safe_copy(dst: *mut u8, src: *const u8, len: usize) -> u32;
    fn victory_event_copy(dst: *mut u8, src: *const u8, len: usize) -> u32;
    fn victory_event_copy_at();
    fn victory_event_copy_after();
    fn victory_event_copy_failed();
    fn victory_event_stream(dst:*mut u8,src:*const u8,len:usize)->u32;
    fn victory_event_stream_at();
    fn victory_event_stream_after();
    fn victory_event_stream_failed();
    fn victory_event_compare(dst:*mut u8,src:*const u8,prior:*const u8,pages:usize)->u64;
    fn victory_event_compare_at();
    fn victory_event_compare_after();
    fn victory_event_compare_failed();
    fn victory_event_sparse(dst:*mut u8,src:*const u8,prior:*const u8,pages:usize)->u64;
    fn victory_event_sparse_at();
    fn victory_event_sparse_after();
    fn victory_event_sparse_failed();
    fn victory_event_inplace(dst:*mut u8,src:*const u8,pages:usize)->u64;
    fn victory_event_inplace_at();
    fn victory_event_inplace_after();
    fn victory_event_inplace_failed();
    fn victory_event_inplace_stream(dst:*mut u8,src:*const u8,pages:usize)->u64;
    fn victory_event_inplace_stream_at();
    fn victory_event_inplace_stream_after();
    fn victory_event_inplace_stream_failed();
    fn victory_wc_lines(dst: *mut u8, src: *const u8, lines: usize) -> u32;
    fn victory_wc_at();
    fn victory_wc_after();
    fn victory_wc_failed();
    fn victory_safe_copy_at();
    fn victory_safe_copy_after();
    fn victory_safe_copy_failed();
    fn victory_safe_changed_at();
    fn victory_safe_changed_after();
    fn victory_safe_changed_failed();
}

/// Whether copies are made here and not by the kernel.
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(crate::watch::try_install)
}

/// Exact mapped event capture, adapted from Larp's copy_known. The caller
/// must have installed the handler outside the event/ownership lock.
/// Does not materialize lazy pages or read through alternate mappings.
/// On failure, a partial destination is never a published capture.
/// # Safety
/// Destination is valid, exclusively owned mapped memory of len bytes;
/// no Rust reference covers it. Source is a title-announced range.
pub(crate) unsafe fn copy_event(dst:*mut u8,src:*const u8,len:usize)->bool {
    unsafe {victory_event_copy(dst,src,len)!=0}
}

/// Copy an exclusive, aligned, write-back snapshot without allocating
/// destination cache lines on the producer core. Never used for WC arenas.
/// SAFETY: identical to copy_event; caller owns the mapped destination.
pub(crate) unsafe fn copy_event_mapped(dst:*mut u8,src:*const u8,len:usize)->bool{
    if len>=1<<20 && len%256==0 && (dst as usize)%64==0 &&
        std::is_x86_feature_detected!("avx2"){
        let ok=unsafe{victory_event_stream(dst,src,len)!=0};
        #[cfg(test)]
        if ok{STREAM_EVENT_BYTES.fetch_add(len as u64,Ordering::Relaxed);}
        ok
    }else{
        unsafe{copy_event(dst,src,len)}
    }
}

#[cfg(test)]
pub(crate) static STREAM_EVENT_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

/// Capture and compare ordinary owned CPU memory in one traversal.
/// None means the source faulted or this CPU/length is unsupported.
/// The caller must discard partial bytes or overwrite the entire snapshot.
#[cfg(test)]
pub(crate) static FUSED_EVENT_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

pub(crate) fn compare_event(dst:&mut[u8],src:usize,prior:&[u8])->Option<Vec<u16>>{
    if dst.len()!=prior.len(){return None;}
    // SAFETY: dst is a disjoint, writable slice of exactly prior.len().
    unsafe{compare_event_raw(dst.as_mut_ptr(),src,prior)}
}

/// Full capture into possibly uninitialized storage.
/// SAFETY: dst must be writable and exclusively owned for prior.len()
/// bytes, disjoint from prior and source. Only Some initializes all bytes.
pub(crate) unsafe fn compare_event_raw(dst:*mut u8,src:usize,prior:&[u8])->Option<Vec<u16>>{
    let len=prior.len();
    if len==0 || len%4096!=0 || src.checked_add(len).is_none() ||
        !std::is_x86_feature_detected!("avx2") || !on(){return None;}
    let mut masks=Vec::new();
    masks.try_reserve_exact(len.div_ceil(64<<10)).ok()?;
    for at in (0..len).step_by(64<<10){
        let pages=(len-at).min(64<<10)/4096;
        // SAFETY: checked exact bounds, AVX2 and event fault handler.
        let mask=unsafe{victory_event_compare(dst.add(at),
            (src+at) as *const u8,prior.as_ptr().add(at),pages)};
        if mask>>63!=0{return None;}
        masks.push(mask as u16);
    }
    #[cfg(test)]
    FUSED_EVENT_BYTES.fetch_add(len as u64,Ordering::Relaxed);
    Some(masks)
}

// Shared group leaf: the full-group hint never affects exact masks.
fn sparse_event_group(dst:&mut[u8],src:usize,prior:&[u8],full_group:&mut bool)->Option<u16>{
    debug_assert_eq!(dst.len(),prior.len());
    let pages=dst.len()/4096;
    let mask=unsafe{
        if *full_group{victory_event_compare(dst.as_mut_ptr(),src as *const u8,prior.as_ptr(),pages)}
        else{victory_event_sparse(dst.as_mut_ptr(),src as *const u8,prior.as_ptr(),pages)}
    };
    if mask>>63!=0{return None;}
    let late=*full_group || mask&(1u64<<32)!=0;
    let bits=mask as u16;
    *full_group=late && bits.count_ones() as usize*2>=pages;
    Some(bits)
}

fn sparse_event_supported(src:usize,len:usize)->bool{
    len!=0 && len%4096==0 && src.checked_add(len).is_some()
        && std::is_x86_feature_detected!("avx2") && on()
}

/// Exact sparse capture. A changed page is complete; unchanged dst
/// pages are unspecified. Source bytes are never read twice.
pub(crate) fn compare_event_sparse(dst:&mut[u8],src:usize,prior:&[u8])->Option<Vec<u16>>{
    if dst.len()!=prior.len() || !sparse_event_supported(src,dst.len()){return None;}
    let mut masks=Vec::new();
    masks.try_reserve_exact(dst.len().div_ceil(64<<10)).ok()?;
    let mut full_group=false;
    for at in (0..dst.len()).step_by(64<<10){
        let n=(dst.len()-at).min(64<<10);
        masks.push(sparse_event_group(&mut dst[at..at+n],src+at,&prior[at..at+n],&mut full_group)?);
    }
    #[cfg(test)]
    FUSED_EVENT_BYTES.fetch_add(dst.len() as u64,Ordering::Relaxed);
    Some(masks)
}

/// Reuse one 64 KiB output group and visit only its exact changed mask.
/// The same late-mismatch hint and fault handling span every group.
/// No per-group mask allocation or repeated feature/handler checks.
pub(crate) fn visit_event_sparse(
    scratch:&mut[u8],src:usize,prior:&[u8],
    mut visit:impl FnMut(usize,u16,&[u8])->Option<()>,
)->Option<()>{
    if scratch.len()!=64<<10 || !sparse_event_supported(src,prior.len()){return None;}
    let mut full_group=false;
    for at in (0..prior.len()).step_by(64<<10){
        let n=(prior.len()-at).min(scratch.len());
        let group=&mut scratch[..n];
        let mask=sparse_event_group(group,src+at,&prior[at..at+n],&mut full_group)?;
        if mask!=0{visit(at,mask,group)?;}
    }
    #[cfg(test)]
    FUSED_EVENT_BYTES.fetch_add(prior.len() as u64,Ordering::Relaxed);
    Some(())
}

#[cfg(test)]
pub(crate) static INPLACE_EVENT_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

// Large event snapshots are compared in disjoint 1 MiB pieces on the
// existing shared workers. No registry lock or published snapshot is held.
const INPLACE_JOB:usize=1<<20;
const INPLACE_PARALLEL_MIN:usize=4<<20;

#[cfg(test)]
static INPLACE_PARALLEL_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

/// Update only a detached exclusive snapshot; any failure discards it.
pub(crate) fn compare_event_inplace(bytes:&mut[u8],src:usize)->Option<Vec<u16>>{
    compare_event_inplace_mode(bytes,src,false)
}

#[cfg(test)]
pub(crate) static WATCH_STREAM_COMPARED:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

#[inline]
unsafe fn inplace_leaf(dst:*mut u8,src:*const u8,pages:usize,stream:bool)->u64{
    if stream && (dst as usize)%64==0{
        let result=unsafe{victory_event_inplace_stream(dst,src,pages)};
        #[cfg(test)]
        if result>>63==0{WATCH_STREAM_COMPARED.fetch_add((pages*4096) as u64,Ordering::Relaxed);}
        result
    }else{
        unsafe{victory_event_inplace(dst,src,pages)}
    }
}

pub(crate) fn compare_event_inplace_mode(bytes:&mut[u8],src:usize,stream:bool)->Option<Vec<u16>>{
    if !sparse_event_supported(src,bytes.len()){return None;}
    let len=bytes.len();
    let groups=len.div_ceil(64<<10);
    let mut masks=Vec::new();
    masks.try_reserve_exact(groups).ok()?;
    if len>=INPLACE_PARALLEL_MIN && src%4096==0{
        // Page-aligned source partitions cannot share a faulting page.
        // Each job owns a disjoint destination and result-mask interval.
        masks.resize(groups,0u16);
        let dst=bytes.as_mut_ptr() as usize;
        let output=masks.as_mut_ptr() as usize;
        let failed=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let failure=failed.clone();
        crate::shadow::wide_each(len.div_ceil(INPLACE_JOB),move |job|{
            let first=job*INPLACE_JOB;
            let end=(first+INPLACE_JOB).min(len);
            for at in (first..end).step_by(64<<10){
                let pages=(end-at).min(64<<10)/4096;
                // SAFETY: all jobs access disjoint valid snapshot bytes
                // and mask slots. wide_each joins before either allocation
                // can be observed or freed. The handler is already installed
                // and the leaf returns a failure sentinel on any source fault.
                let mask=unsafe{inplace_leaf((dst+at) as *mut u8,(src+at) as *const u8,pages,stream)};
                if mask>>63!=0{
                    failure.store(true,Ordering::Relaxed);
                    break;
                }
                unsafe{(output as *mut u16).add(at/(64<<10)).write(mask as u16);}
            }
        });
        if failed.load(Ordering::Relaxed){return None;}
        #[cfg(test)]
        INPLACE_PARALLEL_BYTES.fetch_add(len as u64,Ordering::Relaxed);
    }else{
        for at in (0..len).step_by(64<<10){
            let pages=(len-at).min(64<<10)/4096;
            let mask=unsafe{inplace_leaf(bytes.as_mut_ptr().add(at),(src+at) as *const u8,pages,stream)};
            if mask>>63!=0{return None;}
            masks.push(mask as u16);
        }
    }
    #[cfg(test)]
    {
        FUSED_EVENT_BYTES.fetch_add(len as u64,Ordering::Relaxed);
        INPLACE_EVENT_BYTES.fetch_add(len as u64,Ordering::Relaxed);
    }
    Some(masks)
}

/// Compare only pages selected by a fresh exact journal cut. A dirty
/// bit is not proof of changed bytes: the normal fault-safe leaf still
/// establishes the exact difference. The detached cache owns clean bytes.
pub(crate) fn compare_event_inplace_watched(bytes:&mut[u8],src:usize,dirty:&[u16])->Option<Vec<u16>>{
    if !sparse_event_supported(src,bytes.len()) || bytes.len()%(64<<10)!=0 ||
        dirty.len()!=bytes.len()/(64<<10){return None;}
    let stream=dirty.iter().map(|m|m.count_ones() as usize).sum::<usize>()*2>=bytes.len()/4096;
    if dirty.iter().all(|&bits|bits==u16::MAX){return compare_event_inplace_mode(bytes,src,stream);}
    let mut masks=Vec::new();
    masks.try_reserve_exact(dirty.len()).ok()?;
    #[cfg(test)]
    let mut compared=0usize;
    for (group,&dirty) in dirty.iter().enumerate(){
        let mut bits=dirty;
        let mut changed=0u16;
        while bits!=0{
            let page=bits.trailing_zeros() as usize;
            let pages=(bits>>page).trailing_ones() as usize;
            let at=group*(64<<10)+page*4096;
            // Each run is wholly inside the original detached snapshot.
            let mask=unsafe{inplace_leaf(bytes.as_mut_ptr().add(at),(src+at) as *const u8,pages,stream)};
            if mask>>63!=0{return None;}
            changed|=(mask as u16)<<page;
            bits&=!((((1u32<<pages)-1)<<page) as u16);
            #[cfg(test)]
            {compared+=pages*4096;}
        }
        masks.push(changed);
    }
    #[cfg(test)]
    {
        FUSED_EVENT_BYTES.fetch_add(compared as u64,Ordering::Relaxed);
        INPLACE_EVENT_BYTES.fetch_add(compared as u64,Ordering::Relaxed);
    }
    Some(masks)
}

pub(crate) fn event_failure(at:usize)->Option<usize> {
    if (victory_event_inplace_stream_at as *const () as usize..victory_event_inplace_stream_after as *const () as usize).contains(&at){
        return Some(victory_event_inplace_stream_failed as *const () as usize);
    }
    if (victory_event_stream_at as *const () as usize..victory_event_stream_after as *const () as usize).contains(&at){
        return Some(victory_event_stream_failed as *const () as usize);
    }
    if (victory_event_inplace_at as *const () as usize..victory_event_inplace_after as *const () as usize).contains(&at){
        return Some(victory_event_inplace_failed as *const () as usize);
    }
    if (victory_event_sparse_at as *const () as usize..victory_event_sparse_after as *const () as usize).contains(&at){
        return Some(victory_event_sparse_failed as *const () as usize);
    }
    if (victory_event_compare_at as *const () as usize..victory_event_compare_after as *const () as usize).contains(&at){
        return Some(victory_event_compare_failed as *const () as usize);
    }
    (victory_event_copy_at as *const () as usize..victory_event_copy_after as *const () as usize)
        .contains(&at).then_some(victory_event_copy_failed as *const () as usize)
}

/// Copies `len` bytes. False if a page of the source cannot be read or one
/// of the destination cannot be written; then some of the bytes may have
/// been copied.
///
/// # Safety
/// Of the two ranges, what is not title memory must be valid, and no Rust
/// reference may cover the destination. [`on`] must have been asked.
pub(crate) unsafe fn copy(dst: *mut u8, src: *const u8, len: usize) -> bool {
    if crate::um::lazy::touches(src as usize, len) || crate::um::lazy::touches(dst as usize, len) {
        return unsafe { through(dst, src, len) };
    }
    // SAFETY: a fault on either side leaves through the failing exit
    // ([`failing_exit`]); the rest is the caller's.
    unsafe { victory_safe_copy(dst, src, len) != 0 }
}

unsafe fn through(dst: *mut u8, src: *const u8, len: usize) -> bool {
    use crate::um::lazy::{Piece, read_through, refused, run, wrote_through};
    let mut done = 0;
    while done < len {
        let (from, n) = run(src as usize + done, len - done);
        let (to, m) = run(dst as usize + done, len - done);
        let n = n.min(m);
        let at = dst as usize + done;
        // A read or write through a pool window holds its pages: no move of
        // them begins meanwhile, and one under way is waited out (the window
        // shows a moving page's old frame, read-only, until it ends).
        let (from, _read) = match from {
            Piece::Plain => (src as usize + done, None),
            Piece::Through(window) => {
                read_through(n);
                crate::um::residency::read_through(src as usize + done, n);
                (window, Some(crate::um::hold_window(window, n)))
            }
            Piece::Hole => {
                refused();
                return false;
            }
        };
        let (to, written) = match to {
            Piece::Plain => (at, None),
            Piece::Through(window) => {
                let held = crate::um::hold_window(window, n);
                crate::um::window_written(window, n);
                (window, Some(held))
            }
            Piece::Hole => {
                refused();
                return false;
            }
        };
        if unsafe { victory_safe_copy(to as *mut u8, from as *const u8, n) } == 0 {
            return false;
        }
        if written.is_some() {
            drop(written);
            wrote_through(n);
            crate::watch::written_through(at, n);
        }
        done += n;
    }
    true
}

pub(crate) unsafe fn read_wc(dst: *mut u8, src: *const u8, len: usize) -> bool {
    use crate::um::lazy::{Piece, read_through, refused, run};
    if !crate::um::lazy::touches(src as usize, len) {
        return unsafe { read_wc_at(dst, src, len) };
    }
    let mut done = 0;
    while done < len {
        let (from, n) = run(src as usize + done, len - done);
        let (from, _read) = match from {
            Piece::Plain => (src as usize + done, None),
            Piece::Through(window) => {
                read_through(n);
                (window, Some(crate::um::hold_window(window, n)))
            }
            Piece::Hole => {
                refused();
                return false;
            }
        };
        if !unsafe { read_wc_at(dst.add(done), from as *const u8, n) } {
            return false;
        }
        done += n;
    }
    true
}

unsafe fn read_wc_at(dst: *mut u8, src: *const u8, len: usize) -> bool {
    let head = ((src as usize).wrapping_neg() & 63).min(len);
    let lines = (len - head) / 64;
    let tail = head + lines * 64;
    unsafe {
        (head == 0 || victory_safe_copy(dst, src, head) != 0)
            && (lines == 0 || victory_wc_lines(dst.add(head), src.add(head), lines) != 0)
            && (tail == len || victory_safe_copy(dst.add(tail), src.add(tail), len - tail) != 0)
    }
}

/// For the fault handler: where a fault at instruction `at` is to go on, if
/// it is [`copy`]'s.
pub(crate) fn failing_exit(at: usize) -> Option<usize> {
    if (victory_wc_at as *const () as usize..victory_wc_after as *const () as usize).contains(&at) {
        return Some(victory_wc_failed as *const () as usize);
    }
    let (from, to) = (
        victory_safe_copy_at as *const () as usize,
        victory_safe_copy_after as *const () as usize,
    );
    if (from..to).contains(&at) {
        return Some(victory_safe_copy_failed as *const () as usize);
    }
    let (from, to) = (
        victory_safe_changed_at as *const () as usize,
        victory_safe_changed_after as *const () as usize,
    );
    (from..to)
        .contains(&at)
        .then_some(victory_safe_changed_failed as *const () as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_DECOMMIT, MEM_RELEASE, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_GUARD,
        PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, VirtualAlloc, VirtualFree, VirtualProtect,
        VirtualQuery,
    };

    struct Pages(*mut u8, usize);

    impl Pages {
        fn new(len: usize) -> Pages {
            // SAFETY: plain allocation.
            let at = unsafe {
                VirtualAlloc(
                    std::ptr::null(),
                    len,
                    MEM_RESERVE | MEM_COMMIT,
                    PAGE_READWRITE,
                )
            };
            assert!(!at.is_null());
            Pages(at.cast(), len)
        }
        fn fill(&self) {
            for i in 0..self.1 {
                // SAFETY: inside the allocation.
                unsafe { self.0.add(i).write((i * 31 + 7) as u8) };
            }
        }
    }

    impl Drop for Pages {
        fn drop(&mut self) {
            // SAFETY: our allocation.
            unsafe { VirtualFree(self.0.cast(), 0, MEM_RELEASE) };
        }
    }

    // Each event producer owns its source until publication, as required
    // by the engine's statement boundary. Concurrent remaps of another
    // source must not enter the normal fault/materialization path.
    #[test]
    fn dr15_event_capture_concurrent_writes_guards_and_remaps() {
        assert!(on());
        const PAGE:usize=4096;
        const THREADS:usize=4;
        const ROUNDS:usize=128;
        let gate=std::sync::Barrier::new(THREADS);
        std::thread::scope(|scope|{
            for worker in 0..THREADS {
                let gate=&gate;
                scope.spawn(move||{
                    let from=Pages::new(2*PAGE);
                    let to=Pages::new(2*PAGE);
                    gate.wait();
                    for round in 0..ROUNDS {
                        let value=(worker*37+round) as u8;
                        unsafe{
                            std::ptr::write_bytes(from.0,value,2*PAGE);
                            std::ptr::write_bytes(to.0,0xee,2*PAGE);
                        }
                        unsafe {
                            // Disjoint writers and faulting copies run in
                            // parallel, with the same handler installed once.
                            assert!(copy_event(to.0,from.0,2*PAGE));
                            assert!(std::slice::from_raw_parts(to.0,2*PAGE).iter().all(|&b|b==value));
                            let tail=from.0.add(PAGE);
                            let mut old=0;
                            assert_ne!(VirtualProtect(tail.cast(),PAGE,PAGE_READWRITE|PAGE_GUARD,&mut old),0);
                            assert!(!copy_event(to.0,from.0,2*PAGE));
                            let mut info:MEMORY_BASIC_INFORMATION=std::mem::zeroed();
                            assert_ne!(VirtualQuery(tail.cast(),&mut info,std::mem::size_of_val(&info)),0);
                            assert_ne!(info.Protect&PAGE_GUARD,0,"guard restored after exact read refusal");
                            assert_ne!(VirtualProtect(tail.cast(),PAGE,PAGE_READWRITE,&mut old),0);
                            assert_ne!(VirtualFree(tail.cast(),PAGE,MEM_DECOMMIT),0);
                            assert!(!copy_event(to.0,from.0,2*PAGE));
                            assert_eq!(VirtualAlloc(tail.cast(),PAGE,MEM_COMMIT,PAGE_READWRITE),tail.cast());
                            // A new mapping at the same address supplies new
                            // bytes, not any retained generation's contents.
                            std::ptr::write_bytes(tail,value.wrapping_add(1),PAGE);
                            assert!(copy_event(to.0,from.0,2*PAGE));
                            assert!(std::slice::from_raw_parts(to.0,PAGE).iter().all(|&b|b==value));
                            assert!(std::slice::from_raw_parts(to.0.add(PAGE),PAGE).iter().all(|&b|b==value.wrapping_add(1)));
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn copies_every_length_and_alignment() {
        assert!(on());
        let (a, b) = (Pages::new(1 << 16), Pages::new(1 << 16));
        a.fill();
        for len in [0usize, 1, 3, 4, 8, 31, 64, 255, 4095, 4096, 4097, 60_000] {
            for (da, sa) in [(0usize, 0usize), (1, 0), (0, 3), (5, 2)] {
                // SAFETY: inside the two allocations.
                unsafe {
                    std::ptr::write_bytes(b.0, 0xEE, b.1);
                    assert!(copy(b.0.add(da), a.0.add(sa), len));
                    let (to, from) = (
                        std::slice::from_raw_parts(b.0, b.1),
                        std::slice::from_raw_parts(a.0, a.1),
                    );
                    assert_eq!(to[da..da + len], from[sa..sa + len]);
                    assert!(to[..da].iter().chain(&to[da + len..]).all(|&x| x == 0xEE));
                }
            }
        }
    }

    /// What the copies cost (ignored: a measurement): 64 KiB pieces of
    /// scattered memory into a buffer the card reads, by the kernel and here.
    #[test]
    #[ignore]
    fn copy_costs() {
        use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        assert!(on());
        let Some(host) = crate::host::host() else {
            return;
        };
        const N: usize = 128 << 20;
        let from = Pages::new(N);
        from.fill();
        let (_buffer, shared) = host.shared_buffer(N as u64).expect("a shared buffer");
        let plain = Pages::new(N);
        plain.fill();
        for (what, to) in [
            ("a buffer the card reads", shared),
            ("plain memory", plain.0),
        ] {
            for piece in [256usize, 4 << 10, 64 << 10] {
                let count = (N / piece).min(4096);
                // A different, scattered piece each time.
                let at = |i: usize| (i * 7919 % (N / piece)) * piece;
                let time = |f: &dyn Fn(usize) -> bool| {
                    let mut best = f64::MAX;
                    for _ in 0..5 {
                        let t = crate::clock::Instant::now();
                        for i in 0..count {
                            assert!(f(at(i)));
                        }
                        best = best.min(t.elapsed().as_secs_f64());
                    }
                    (
                        best * 1e6 / count as f64,
                        count as f64 * piece as f64 / best / 1e9,
                    )
                };
                // SAFETY: inside the buffers.
                let kernel = time(&|o| unsafe {
                    let mut done = 0;
                    ReadProcessMemory(
                        GetCurrentProcess(),
                        from.0.add(o).cast(),
                        to.add(o).cast(),
                        piece,
                        &mut done,
                    ) != 0
                });
                // SAFETY: as above.
                let here = time(&|o| unsafe { copy(to.add(o), from.0.add(o), piece) });
                // SAFETY: as above.
                let std_copy = time(&|o| unsafe {
                    std::ptr::copy_nonoverlapping(from.0.add(o), to.add(o), piece);
                    true
                });
                println!(
                    "{piece:>6} bytes into {what}: kernel {:.2} us ({:.1} GB/s), rep movsb {:.2} us ({:.1} GB/s), memcpy {:.2} us ({:.1} GB/s)",
                    kernel.0, kernel.1, here.0, here.1, std_copy.0, std_copy.1
                );
            }
        }
    }

    #[test]
    fn dr15_fused_event_compare_exact_and_fault_safe(){
        if !std::is_x86_feature_detected!("avx2") {return;}
        assert!(on());
        let src=Pages::new(19*4096);
        let mut old=vec![0x31u8;src.1];
        let mut out=vec![0u8;src.1];
        unsafe{src.0.write_bytes(0x31,src.1);}
        assert_eq!(compare_event(&mut out,src.0 as usize,&old),Some(vec![0,0]));
        assert_eq!(out,old);
        // Exercise both halves of a vector pair, page and block boundaries.
        for at in [0,32,4095,4096,16*4096,19*4096-1]{
            unsafe{src.0.add(at).write(0x92);}
        }
        assert_eq!(compare_event(&mut out,src.0 as usize,&old),Some(vec![3,5]));
        let mut sparse=vec![0xAAu8;src.1];
        assert_eq!(compare_event_sparse(&mut sparse,src.0 as usize,&old),Some(vec![3,5]));
        for page in 0..19{
            let range=page*4096..(page+1)*4096;
            if [0,1,16,18].contains(&page){
                assert_eq!(sparse[range.clone()],out[range]);
            }else{
                assert!(sparse[range].iter().all(|&b|b==0xAA));
            }
        }
        for at in [0,32,4095,4096,16*4096,19*4096-1]{old[at]=0x92;}
        assert_eq!(out,old);
        let mut fresh=Vec::<u8>::with_capacity(src.1);
        assert_eq!(unsafe{compare_event_raw(fresh.as_mut_ptr(),src.0 as usize,&old)},Some(vec![0,0]));
        // SAFETY: successful full capture initialized the exact prefix.
        unsafe{fresh.set_len(src.1);}
        assert_eq!(fresh,old);
        let mut protection=0;
        unsafe{
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_NOACCESS,&mut protection),0);
            assert!(compare_event(&mut out,src.0 as usize,&old).is_none());
            fresh.clear();
            assert!(compare_event_raw(fresh.as_mut_ptr(),src.0 as usize,&old).is_none());
            assert!(fresh.is_empty());
            assert!(compare_event_sparse(&mut sparse,src.0 as usize,&old).is_none());
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_READWRITE,&mut protection),0);
        }
        assert_eq!(compare_event(&mut out,src.0 as usize,&old),Some(vec![0,0]));
        assert_eq!(out,old);
    }

    #[test]
    fn dr15_watched_stream_tail_exact(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        assert!(on());
        let n=1<<20;
        let src=Pages::new(n+4096);
        let dst=Pages::new(n);
        let mut protection=0;
        unsafe{
            let live=std::slice::from_raw_parts_mut(src.0.add(17),n);
            let actual=std::slice::from_raw_parts_mut(dst.0,n);
            for offset in [0,127,128,255,256,2048,4095]{
                live.fill(0x31);actual.fill(0x31);
                for page in [0,15,16,127,255]{live[page*4096+offset]=0x92;}
                let mut reference=actual.to_vec();
                let expected=compare_event_inplace(&mut reference,live.as_ptr() as usize).unwrap();
                let before=WATCH_STREAM_COMPARED.load(Ordering::Relaxed);
                assert_eq!(compare_event_inplace_mode(actual,live.as_ptr() as usize,true),Some(expected));
                assert_eq!(actual,reference);
                assert_eq!(WATCH_STREAM_COMPARED.load(Ordering::Relaxed)-before,n as u64);
            }
            live.fill(0x77);actual.fill(0x31);
            let dirty=vec![0xffffu16;n/(64<<10)];
            assert_eq!(compare_event_inplace_watched(actual,live.as_ptr() as usize,&dirty),Some(dirty.clone()));
            assert_eq!(actual,live);
            for offset in [4096,n-4096]{
                actual.fill(0x31);
                assert_ne!(VirtualProtect(src.0.add(offset).cast(),4096,PAGE_NOACCESS,&mut protection),0);
                assert!(compare_event_inplace_mode(actual,live.as_ptr() as usize,true).is_none());
                assert_ne!(VirtualProtect(src.0.add(offset).cast(),4096,PAGE_READWRITE,&mut protection),0);
                assert!(compare_event_inplace_mode(actual,live.as_ptr() as usize,true).is_some());
                assert_eq!(actual,live);
            }
        }
        println!("DR15_WATCH_STREAM_TAIL_EXACT boundaries=7 faults=2 dense=1");
    }

    #[test]
    fn dr15_stream_event_exact_and_fault_safe(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        assert!(on());
        let n=1<<20;
        let src=Pages::new(n+4096);
        let dst=Pages::new(n+4096);
        let mut protection=0;
        unsafe{
            for i in 0..n+4096{src.0.add(i).write((i.wrapping_mul(17)^(i>>11)) as u8);}
            dst.0.write_bytes(0x71,n+4096);
            let before=STREAM_EVENT_BYTES.load(Ordering::Relaxed);
            assert!(copy_event_mapped(dst.0,src.0.add(17),n));
            assert_eq!(std::slice::from_raw_parts(dst.0,n),std::slice::from_raw_parts(src.0.add(17),n));
            assert!(std::slice::from_raw_parts(dst.0.add(n),4096).iter().all(|&b|b==0x71));
            assert_eq!(STREAM_EVENT_BYTES.load(Ordering::Relaxed)-before,n as u64);
            for offset in [0,4096,n-4096]{
                assert_ne!(VirtualProtect(src.0.add(offset).cast(),4096,PAGE_NOACCESS,&mut protection),0);
                assert!(!copy_event_mapped(dst.0,src.0,n));
                assert_ne!(VirtualProtect(src.0.add(offset).cast(),4096,PAGE_READWRITE,&mut protection),0);
                assert!(copy_event_mapped(dst.0,src.0,n));
                assert_eq!(std::slice::from_raw_parts(dst.0,n),std::slice::from_raw_parts(src.0,n));
            }
            // Unaligned output uses the original exact copier.
            assert!(copy_event_mapped(dst.0.add(1),src.0,n));
            assert_eq!(std::slice::from_raw_parts(dst.0.add(1),n),std::slice::from_raw_parts(src.0,n));
        }
        println!("DR15_STREAM_EVENT_EXACT unaligned_source=1 unaligned_fallback=1 faults=3");
    }

    #[test]
    fn dr15_inplace_snapshot_dense_exact_and_fault_safe(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        assert!(on());
        let n=19*4096;
        let prior=vec![7u8;n];
        for page in [0usize,15,16,18]{
            for at in (0..4096).step_by(4){
                let mut live=prior.clone();live[page*4096+at]=9;
                let mut new=prior.clone();
                let mut expected=vec![0u16;2];expected[page/16]=1u16<<(page%16);
                assert_eq!(compare_event_inplace(&mut new,live.as_ptr() as usize).unwrap(),expected);
                assert_eq!(new,live);
            }
        }
        let mut live=prior.clone();live[..n/2].fill(9);
        let mut new=prior.clone();
        assert_eq!(compare_event_inplace(&mut new,live.as_ptr() as usize).unwrap(),[0x03ff,0]);
        assert_eq!(new,live);
        let src=Pages::new(n);
        unsafe{src.0.write_bytes(9,n);}
        let mut protection=0;
        unsafe{
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_NOACCESS,&mut protection),0);
            let mut failed=prior.clone();
            assert!(compare_event_inplace(&mut failed,src.0 as usize).is_none());
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_READWRITE,&mut protection),0);
        }
        let mut retry=prior;
        assert_eq!(compare_event_inplace(&mut retry,src.0 as usize).unwrap(),[0xffff,7]);
        assert!(retry.iter().all(|&b|b==9));
        // An unaligned source can fault inside the copy tail, after
        // earlier bytes were already stored. Its whole snapshot is discarded.
        let crossing=Pages::new(8192);
        unsafe{
            crossing.0.write_bytes(9,8192);
            assert_ne!(VirtualProtect(crossing.0.add(4096).cast(),4096,PAGE_NOACCESS,&mut protection),0);
            let mut failed=vec![7u8;4096];
            assert!(compare_event_inplace(&mut failed,crossing.0.add(256) as usize).is_none());
            assert_ne!(VirtualProtect(crossing.0.add(4096).cast(),4096,PAGE_READWRITE,&mut protection),0);
            let mut exact=vec![7u8;4096];
            assert_eq!(compare_event_inplace(&mut exact,crossing.0.add(256) as usize).unwrap(),[1]);
            assert!(exact.iter().all(|&b|b==9));
        }
        // Exercise the real worker path across four full partitions and
        // a partial fifth partition, then a fault in an interior worker.
        let n=4*INPLACE_JOB+3*4096;
        let src=Pages::new(n);
        let prior=vec![0x31u8;n];
        unsafe{src.0.write_bytes(0x31,n);}
        let mut expected=prior.clone();
        for page in [0,15,16,255,256,511,512,767,768,1023,1024,1026]{
            let at=page*4096+4095;
            expected[at]=0x92;
            unsafe{src.0.add(at).write(0x92);}
        }
        let count=INPLACE_PARALLEL_BYTES.load(Ordering::Relaxed);
        let mut actual=prior.clone();
        let masks=compare_event_inplace(&mut actual,src.0 as usize).unwrap();
        let oracle:Vec<u16>=expected.chunks(64<<10).zip(prior.chunks(64<<10))
            .map(|(a,b)|a.chunks(4096).zip(b.chunks(4096)).enumerate()
                .fold(0u16,|mask,(i,(a,b))|mask|(u16::from(a!=b)<<i))).collect();
        assert_eq!(masks,oracle);
        assert_eq!(actual,expected);
        assert!(INPLACE_PARALLEL_BYTES.load(Ordering::Relaxed)-count>=n as u64);
        unsafe{
            assert_ne!(VirtualProtect(src.0.add(2*INPLACE_JOB+4096).cast(),4096,PAGE_NOACCESS,&mut protection),0);
            let mut failed=prior.clone();
            assert!(compare_event_inplace(&mut failed,src.0 as usize).is_none());
            assert_ne!(VirtualProtect(src.0.add(2*INPLACE_JOB+4096).cast(),4096,PAGE_READWRITE,&mut protection),0);
        }
        let mut retry=prior.clone();
        assert_eq!(compare_event_inplace(&mut retry,src.0 as usize).unwrap(),oracle);
        assert_eq!(retry,expected);
        println!("DR15_INPLACE_PARALLEL_EXACT bytes={n} partitions=5 interior_fault=1");
        println!("DR15_INPLACE_DENSE_EXACT cases=4096 fault_retry=1 tail_fault=1");
    }

    #[test]
    fn dr15_inplace_snapshot_exact_every_vector_boundary(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        assert!(on());
        let n=19*4096;
        let prior=vec![7u8;n];
        for at in [0usize,31,32,63,64,95,96,127,128,191,2047,2048,4031,4032,4095]{
            let mut live=prior.clone();
            live[17*4096+at]=9;
            let mut actual=prior.clone();
            assert_eq!(compare_event_inplace(&mut actual,live.as_ptr() as usize).unwrap(),[0,2]);
            assert_eq!(actual,live);
            assert_eq!(compare_event_inplace(&mut actual,live.as_ptr() as usize).unwrap(),[0,0]);
        }
        let mut live=prior.clone();live[..n/2].fill(9);
        let mut actual=prior.clone();
        let mut full=vec![0u8;n];
        assert_eq!(compare_event_inplace(&mut actual,live.as_ptr() as usize),
            compare_event(&mut full,live.as_ptr() as usize,&prior));
        assert_eq!(actual,live);
        // Fault after earlier pages were already modified: the whole
        // detached snapshot must be discarded, not used as a new proof.
        let src=Pages::new(n);
        unsafe{src.0.write_bytes(9,n);}
        let mut protection=0;
        unsafe{
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_NOACCESS,&mut protection),0);
            let mut failed=prior.clone();
            assert!(compare_event_inplace(&mut failed,src.0 as usize).is_none());
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_READWRITE,&mut protection),0);
        }
        let mut retry=prior.clone();
        assert_eq!(compare_event_inplace(&mut retry,src.0 as usize).unwrap(),[0xffff,7]);
        assert!(retry.iter().all(|&b|b==9));
    }

    #[test]
    fn dr15_sparse_quad_scan_exact_every_vector_boundary(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        assert!(on());
        let src=Pages::new(19*4096);
        let old=vec![0x31u8;src.1];
        let mut sparse=vec![0xAAu8;src.1];
        for at in [0usize,31,32,63,64,95,96,127,128,191,2047,2048,4031,4032,4095]{
            unsafe{src.0.write_bytes(0x31,src.1);}
            sparse.fill(0xAA);
            let page=17usize;
            unsafe{src.0.add(page*4096+at).write(0x92);}
            assert_eq!(compare_event_sparse(&mut sparse,src.0 as usize,&old),Some(vec![0,2]));
            let mut expected=vec![0x31u8;4096];
            expected[at]=0x92;
            assert_eq!(&sparse[page*4096..(page+1)*4096],expected.as_slice());
            assert!(sparse[..page*4096].iter().all(|&b|b==0xAA));
        }
    }

    #[test]
    fn dr15_sparse_capture_late_mismatch_and_dense_fallback_exact(){
        if !std::is_x86_feature_detected!("avx2"){return;}
        assert!(on());
        let src=Pages::new(16*4096);
        let old=vec![0x31u8;src.1];
        unsafe{src.0.write_bytes(0x31,src.1);}
        for at in [4095usize,3*4096-1,4*4096+32,15*4096+4095]{
            unsafe{src.0.add(at).write(0x92);}
        }
        let mut full=vec![0u8;src.1];
        let mut sparse=vec![0xAAu8;src.1];
        let expected=compare_event(&mut full,src.0 as usize,&old).unwrap();
        assert_eq!(expected,[0x8015]);
        assert_eq!(compare_event_sparse(&mut sparse,src.0 as usize,&old).unwrap(),expected);
        for page in [0usize,2,4,15]{
            let range=page*4096..(page+1)*4096;
            assert_eq!(sparse[range.clone()],full[range]);
        }
        let mut protect=0;
        unsafe{
            // The late first mismatch selects the full loop on page 1.
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_NOACCESS,&mut protect),0);
            assert!(compare_event_sparse(&mut sparse,src.0 as usize,&old).is_none());
            assert_ne!(VirtualProtect(src.0.add(4096).cast(),4096,PAGE_READWRITE,&mut protect),0);
        }
        assert_eq!(compare_event_sparse(&mut sparse,src.0 as usize,&old).unwrap(),expected);
        // A dense late-mismatch group selects the original leaf for the
        // next group. A sparse group then restores mismatch-first capture.
        let src=Pages::new(48*4096);
        let old=vec![0x31u8;src.1];
        unsafe{src.0.write_bytes(0x31,src.1);}
        for page in (0..16).chain([16]){
            unsafe{src.0.add(page*4096+4095).write(0x92);}
        }
        // Third group has an early mismatch. A late mismatch here
        // legitimately selects full capture for its following page.
        unsafe{src.0.add(32*4096+32).write(0x92);}
        let mut full=vec![0u8;src.1];
        let mut sparse=vec![0xAAu8;src.1];
        let expected=compare_event(&mut full,src.0 as usize,&old).unwrap();
        assert_eq!(expected,[0xffff,1,1]);
        assert_eq!(compare_event_sparse(&mut sparse,src.0 as usize,&old).unwrap(),expected);
        for page in (0..16).chain([16,32]){
            let range=page*4096..(page+1)*4096;
            assert_eq!(sparse[range.clone()],full[range]);
        }
        assert!(sparse[33*4096..34*4096].iter().all(|&b|b==0xAA));
    }

    /// Missing, forbidden and read-only pages: the copy fails, at any byte,
    /// and the process goes on.
    #[test]
    fn faults_are_failures() {
        assert!(on());
        let (a, b) = (Pages::new(3 << 12), Pages::new(3 << 12));
        a.fill();
        let mut old = 0;
        // SAFETY: pages of our allocations.
        unsafe {
            assert!(copy(b.0, a.0, b.1));
            VirtualProtect(a.0.add(4096).cast(), 4096, PAGE_NOACCESS, &mut old);
            assert!(!copy(b.0, a.0, b.1));
            assert!(copy(b.0, a.0, 4096));
            assert!(!copy(b.0, a.0.add(8191), 1));
            assert!(copy(b.0, a.0.add(8192), 4096));
            VirtualProtect(a.0.add(4096).cast(), 4096, PAGE_READWRITE, &mut old);
            VirtualFree(a.0.add(8192).cast(), 4096, MEM_DECOMMIT);
            assert!(!copy(b.0, a.0, b.1));
            VirtualProtect(b.0.add(4096).cast(), 4096, PAGE_READONLY, &mut old);
            assert!(!copy(b.0, a.0, 8192));
            assert!(!copy(std::ptr::without_provenance_mut(0x10), a.0, 4));
            assert!(!copy(b.0, std::ptr::without_provenance(usize::MAX - 7), 4));
            VirtualProtect(b.0.add(4096).cast(), 4096, PAGE_READWRITE, &mut old);
        }
        // Many faults, on several threads at once.
        let at = a.0 as usize;
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(move || {
                    let mut to = [0u8; 64];
                    for _ in 0..500 {
                        // SAFETY: a decommitted page and our own buffer.
                        assert!(!unsafe { copy(to.as_mut_ptr(), (at + 8192) as *const u8, 64) });
                    }
                });
            }
        });
    }

    /// Whether the page at `at` is a guard page.
    fn guarded(at: usize) -> bool {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        // SAFETY: a valid out pointer of the right size.
        assert_ne!(
            unsafe { VirtualQuery(at as *const _, &mut info, size_of_val(&info)) },
            0
        );
        info.Protect & PAGE_GUARD != 0
    }

    /// A guard page in the source fails the copy, and stays a guard page: the
    /// fault that reported it cleared the flag, so it is set again.
    #[test]
    fn a_guard_page_fails_the_copy_and_stays_a_guard_page() {
        assert!(on());
        let (a, mut to) = (Pages::new(2 << 12), vec![0u8; 2 << 12]);
        let mut old = 0;
        // SAFETY: pages of our allocation; the second is made a guard page.
        unsafe {
            assert_ne!(
                VirtualProtect(
                    a.0.add(4096).cast(),
                    4096,
                    PAGE_READWRITE | PAGE_GUARD,
                    &mut old
                ),
                0
            );
            assert!(!copy(to.as_mut_ptr(), a.0, 8192));
        }
        assert!(guarded(a.0.addr() + 4096), "the guard flag was consumed");
    }

    /// Two pages, the second a guard page.
    fn guard_second_page() -> Pages {
        let pages = Pages::new(2 << 12);
        let mut old = 0;
        // SAFETY: the second page of our allocation.
        unsafe {
            assert_ne!(
                VirtualProtect(
                    pages.0.add(4096).cast(),
                    4096,
                    PAGE_READWRITE | PAGE_GUARD,
                    &mut old
                ),
                0
            );
        }
        pages
    }

    /// A copy into a guard page fails, and the page stays a guard page.
    #[test]
    fn a_guard_page_in_the_destination_fails_a_copy_and_stays_guarded() {
        assert!(on());
        let pages = guard_second_page();
        let at = pages.0.addr() + 4096;
        let src = vec![0x5Au8; 4096];
        // SAFETY: the destination is a guard page of our allocation; the source is ours.
        assert!(!unsafe { copy(at as *mut u8, src.as_ptr(), 4096) });
        assert!(guarded(at), "the copy's fault cleared the guard flag");
    }
}
