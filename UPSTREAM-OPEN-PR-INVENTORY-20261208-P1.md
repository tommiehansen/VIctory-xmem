# Upstream PR snapshot — page 1

Open PR inventory, 2026-12-08. `OWN` = tommiehansen, `EXTERNAL` = explicit restored work/reserved subject (see audit), `REVIEW` = adjacent/overlapping work requiring exact scope review, `SCREEN` = no direct match identified from title/subject screening, not verified disjoint. Head prefix is from live API. Drafts included. [Scope decisions](UPSTREAM-OWNERSHIP-AUDIT-20261208.md).

| PR | Author | Head | State | Scope | Title |
|---|---|---|---|---|---|
| #871 | delacor | ceb9794e1eb9 | Draft | EXTERNAL | perf(shader): restore exact split normalized buffer conversion |
| #870 | delacor | e75a4d55edf7 | Draft | EXTERNAL | fix(gpu): verify the synchronous fence before retirement |
| #869 | delacor | 1d40fa9ac426 | Draft | EXTERNAL | fix(vkd3d): build with older MinGW PathCch headers |
| #868 | TrademarkPoIicy | b10fde7b51d6 | Ready | SCREEN | MAKO Renderer frame generation at 2x–5x, and an F3 panel that counts generated frames |
| #867 | delacor | 6a4b946f55ca | Draft | EXTERNAL | fix(gpu): retain rebound stride tables until list reset |
| #866 | tommiehansen | 0d8af23e295e | Ready | OWN | fix(gpu): match enhanced copy barrier access and synchronization scopes |
| #865 | delacor | d58bb7356aa1 | Ready | SCREEN | Fix: Honor VICTORY_D3D12_DEBUG=0 in the shader host |
| #864 | tommiehansen | df89ec2e6872 | Ready | OWN | fix(gpu): select the correct checkerboard ambient UAV |
| #862 | delacor | c9a92e9a86a6 | Ready | EXTERNAL | Perf: Restore AVX2 BCPack decoding and SSE block packing |
| #861 | delacor | 1defc9ee5e8a | Ready | EXTERNAL | Perf: Restore the two-level XMA lookup table |
| #860 | delacor | 06a7c69c9c51 | Ready | EXTERNAL | Fix: Include long live allocations in device-loss reports |
| #859 | delacor | 405bc1c7c978 | Ready | SCREEN | Fix: Restore the lower launch reserve on small RAM hosts |
| #858 | tommiehansen | f397f2cf08ad | Ready | OWN | fix(gpu): preserve sample mask coverage on supported draws |
| #857 | tommiehansen | 8704f6c71706 | Ready | OWN | fix(gpu): validate descriptor copies through shader output |
| #856 | tommiehansen | 7157578d21b8 | Ready | OWN | perf(shader): reduce bitcode optimization allocations and hashing |
| #855 | tommiehansen | 27bb9ef53f53 | Ready | OWN | fix(run): guard FidelityFX render scale on Series S |
| #854 | delacor | 7200712c0da0 | Ready | REVIEW | Perf: Restore explicit worker counts during shader repair |
| #853 | delacor | 6c61e356825c | Ready | EXTERNAL | Fix: Restore SDK validation and recovery on Linux |
| #851 | tommiehansen | 0965316f1690 | Ready | OWN | fix(dstorage): restore corrupt-source diagnostics |
| #850 | delacor | 9f4f3a383221 | Ready | REVIEW | Fix: Restore indirect draw re-clamping after compute writes |
| #849 | tommiehansen | ff25294e1de3 | Ready | OWN | fix(shader): prune unreachable CFG blocks before SSA |
| #848 | delacor | 69e65e8cd1ff | Ready | EXTERNAL | Fix: Restore the legacy Wine prerequisite check |
| #846 | delacor | a45378cb9f92 | Ready | EXTERNAL | Fix: Restore three GPU regression tests under Wine |
| #845 | delacor | 43ded826baf0 | Ready | EXTERNAL | Perf: Restore shared XMA2 scale-factor tables |
| #842 | tommiehansen | b60efe70ff4c | Draft | OWN | perf(hwrt): batch HWRT build postbuild queries |
| #841 | delacor | efc74b253ab5 | Ready | REVIEW | Fix: Keep background texture upload completion tied to its job |
| #839 | delacor | f92ea9b7c2fd | Ready | REVIEW | Fix: Publish the chunk flag after each descriptor mark |
| #838 | tommiehansen | 5ca6b1f2b9e8 | Ready | OWN | perf(gpu): skip redundant depth twin copies before full clears |
| #837 | tommiehansen | ba92b37b5b32 | Ready | OWN | fix(mesa): restore RADV upload BO tail slack |
| #836 | chefulano | ffc62bb3fb23 | Ready | SCREEN | fix(run): wire host FidelityFX frame generation on Series S when VICTORY_FSR_HOST=1 |
| #835 | chefulano | 1dfb75570273 | Ready | REVIEW | fix(gpu): scale default title VRAM room on <=14 GiB cards so 8 GB GPUs can promote title memory |
| #834 | tommiehansen | 69375653c83b | Draft | OWN | perf(hwrt): accelerate HWRT geometry preparation and refits |
| #833 | tommiehansen | 9bd893a2461c | Draft | OWN | perf(hwrt): optimize HWRT memory lifetime and allocation accounting |
| #831 | tommiehansen | a388e34b9a39 | Ready | OWN | perf(shader): restore isolated IR allocation reductions |
| #830 | tommiehansen | bf256e37b311 | Ready | OWN | perf(gpu): retain queued fences without redundant ownership work |
| #829 | delacor | 2a417376ba1e | Ready | SCREEN | Fix: Restore unsigned inputs in four shadow compute shaders |
| #828 | delacor | e2f9ea4aff40 | Ready | REVIEW | Fix: Preserve disjoint compact placed textures |
| #827 | delacor | 2645ffb8c5ff | Ready | SCREEN | Fix: Reject oversized Series S output before launch |
| #826 | delacor | 83520a9b2685 | Ready | REVIEW | Fix: Keep the submission retirement lag during startup |
| #825 | tommiehansen | 305dfcb828b2 | Ready | OWN | feat(hwrt): consolidate the HWRT foundation |
| #824 | delacor | b6060fc21626 | Ready | SCREEN | Fix: Mark all 32 replaced vertex bindings dirty |
| #823 | delacor | 207db96a0eb3 | Draft | REVIEW | Perf: Allow write-combined title pools in system RAM |
| #821 | tommiehansen | 82ebe74943a4 | Ready | OWN | perf(gpu): avoid idle twin publication scans |
| #819 | tommiehansen | 06f71972a14a | Ready | OWN | perf(gpu): cache immutable stencil copy footprints |
| #815 | tommiehansen | 3b94d697399f | Ready | OWN | fix(loader): handle concurrent console instruction patch faults |
| #813 | tommiehansen | db5321dd4ffd | Ready | OWN | perf(xmem): borrow compatible remap runs |
| #812 | tommiehansen | baaf800c893c | Ready | OWN | perf(radv): advance shown alias cursor on cached hits |
| #811 | tommiehansen | 298d1199eeb2 | Ready | OWN | fix(warm): honor used-only scope for native pipelines |
| #810 | tommiehansen | 5c3b1f39e260 | Ready | OWN | fix(launcher): handle missing Flatpak on first install |
| #809 | tommiehansen | 4eb542282dfc | Ready | OWN | perf(gpu): batch adjacent fallback query resolves |
| #808 | tommiehansen | 780bad4a0f10 | Ready | OWN | fix(run): guard built-in render scale on Series S |
| #804 | tommiehansen | a98f4708ffc9 | Ready | OWN | perf(pipeline): cache serialized root signature blobs |
| #803 | tommiehansen | 09b8244aff82 | Ready | OWN | perf(pipeline): reuse immutable shader digest in recorder |
| #802 | tommiehansen | 3761ef0cc553 | Ready | OWN | perf(formats): reconstruct BC7 with packed BMI2 indices |
| #801 | tommiehansen | 2700917efb9a | Ready | OWN | perf(gpu): check clean guard coverage one bitmap word at a time |
| #800 | tommiehansen | 3320de536652 | Ready | OWN | perf(gpu): cache placeholder classification within uncommitted regions |
| #799 | tommiehansen | 1e3a50f8b818 | Ready | OWN | perf(gpu): eliminate intermediate transfers for initial shadow fills |
| #798 | tommiehansen | a255f94657a9 | Ready | OWN | perf(gpu): avoid redundant CPU snapshots for placed scratch uploads |
| #789 | ChainedTears | 541c21846fa6 | Ready | REVIEW | fix(bench): walk the first-start screens of a profile the game has never started |
| #783 | buccanr | d5f062a92f2c | Ready | REVIEW | fix(gpu): honour VICTORY_SKIP_PIPELINES in release builds |
| #782 | buccanr | bfdc063d4a31 | Ready | REVIEW | fix(gpu): don't drop a pipeline when another thread is still writing its cache file |
| #781 | delacor | 68c8a33d838a | Draft | REVIEW | Perf: Stagger age-based command allocator replacement |
| #780 | delacor | f7a70d24eaec | Draft | REVIEW | Fix: Keep inactive lane LDS reads within shared memory |
| #770 | delacor | 3561e292b486 | Ready | SCREEN | Fix large-allocation diagnostics across realloc |
| #759 | chefulano | c74cd6d6b16c | Ready | REVIEW | perf(dstorage): cut CPU-bound streaming stalls 21% and gain +3 FPS with opt-in OS-slab fast path |
| #741 | delacor | 392e5934436e | Ready | REVIEW | Use fixed-width copies for aligned XOR texture runs |
| #740 | delacor | ebaa90ec1b72 | Ready | REVIEW | Reuse indexed descriptor uses during shader lowering |
| #739 | delacor | fbd4d3827f85 | Ready | REVIEW | Allow tuning command-list translation workers |
| #738 | delacor | e1a9a7ec08b3 | Ready | SCREEN | Keep blocking XAsync status queries waiting through cleanup |
| #737 | delacor | 1f0e774fd35c | Ready | REVIEW | Preserve unwritten rows of boxed texture readbacks |
| #736 | PoleTransformer | 21a0b5c878cf | Ready | SCREEN | input: patch plane pitch/yaw/roll |
| #734 | chefulano | ec58546909df | Ready | SCREEN | perf(build): cut CPU-bound storm time with opt-in LLVM PGO and RADV BOLT workflow |
| #706 | delacor | 0d7fba16ec6a | Ready | REVIEW | Batch consecutive legacy resource transitions |
| #702 | chefulano | f46d5fe09b6a | Ready | SCREEN | feat(tools): add portable A-B-B-A benchmark scorer, bottleneck analyzer, and fail-closed runner |
| #701 | chefulano | 4675ea8f8431 | Ready | REVIEW | feat(bench): anchor benchmark timing to world start and speed up repeated test launches |
| #700 | delacor | 95505b8856f9 | Ready | REVIEW | Use streaming stores for large texture readbacks to system RAM |
| #696 | delacor | 297b4fbd16de | Ready | REVIEW | Guard group barriers in widened multi-wave compute branches |
| #694 | delacor | efdbaba40fa7 | Ready | REVIEW | Copy tightly packed linear texture readbacks directly |
| #690 | delacor | 6fbb93e279b2 | Ready | SCREEN | Preserve unsigned shadow texture loads in deferred lighting |
| #689 | delacor | eff246d8fd6e | Ready | SCREEN | Recreate the swap chain after its window is destroyed |
| #688 | delacor | e67f3ac0a8d7 | Ready | REVIEW | Prevent stale texture snapshots after page remapping |
| #685 | XratePirate | f544df2ba073 | Ready | REVIEW | fix(audio): prevent UB, resource leaks, and OOM in WASAPI process loopback |
| #684 | erkexzcx | dbbb0ac6901c | Ready | SCREEN | feat(gpu): direct frame generation on an HDR10 swap chain (VICTORY_HDR=1) |
| #683 | erkexzcx | 0ea0692a61ab | Ready | REVIEW | fix(shader): lanes outside EXEC follow a branch on a compare of scalars (boat rectangles) |
| #681 | chefulano | ad6b12e99fb1 | Ready | REVIEW | feat(bench): add opt-in hour, weather, settle, and skip overrides for benchmark routes |
| #680 | chefulano | c7ab6fc8e075 | Ready | SCREEN | feat(loader): inspect and override native RAGE 9 graphics settings (VICTORY_RAGE_SETTINGS) |
| #679 | chefulano | 9a70b89ebdb3 | Ready | SCREEN | feat(gpu): recover crushed night shadows and add UI-safe CAS sharpening in the display composer |
| #678 | chefulano | 5f66b6c49ad2 | Ready | REVIEW | perf(formats): speed up XMA2 IMDCT audio decoding 2.2x with opt-in f32 AVX2 (VICTORY_XMA_F32) |
| #676 | chefulano | 5dacdf786bf5 | Ready | REVIEW | perf(gpu): gain +1.2 FPS on 6-core CPUs by capping thin-list workers (VICTORY_THIN_THREADS) |
| #675 | MaciejRuno | 339d87625ab9 | Ready | REVIEW | perf(gpu): cap a texture-slot pass's time (VICTORY_SLOT_PASS_MS, off by default) |
| #674 | delacor | 9facc7138312 | Ready | REVIEW | Keep CPU texture readback destinations in system RAM |
| #671 | delacor | b511faca4d3b | Ready | REVIEW | Match null buffer UAVs to their shader handles |
| #668 | delacor | 674b0aa71bb9 | Ready | REVIEW | Keep stale sampler records out of resource view heaps |
| #665 | cadae | fecf014aa244 | Ready | REVIEW | fix(gpu): fenced texture handoff, thin-list upload hoisting, and GPU ambient readiness |
| #644 | Raptorbk45 | 270b10ddad6b | Ready | SCREEN | feat(run): VICTORY_ICD chooses the Vulkan driver's ICD file (unset: deps/mesa-inst's RADV, as before) |
| #643 | Raptorbk45 | f57a628cfe16 | Ready | REVIEW | perf(draw): ExecuteIndirect uses the cached host command signature by reference (no AddRef/Release per call) |
| #642 | Raptorbk45 | 0ed70339a648 | Ready | REVIEW | perf(draw): skip Set*Root32BitConstants when the host list already holds those user-data dwords under the same root signature |
| #641 | Raptorbk45 | c9e9ee211794 | Ready | REVIEW | feat(queue): stats: send tells where the submitting thread's time in a submission goes, part by part (with VICTORY_QUEUE_STATS) |
| #640 | Raptorbk45 | f7772264684f | Ready | REVIEW | feat(queue): VICTORY_QUEUE_STATS counts the title's queue work by kind, and stats: lane_stood tells what the submitting thread stood at (off by default) |
| #639 | Raptorbk45 | d0b388b87bd7 | Draft | REVIEW | perf(um): VICTORY_LAZY_HIDDEN=1 maps lazily bound pages hidden from the card until it asks (only with VICTORY_BVH_HARDWARE=0; off by default) |
