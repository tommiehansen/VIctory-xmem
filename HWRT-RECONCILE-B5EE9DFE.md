# HWRT reconciliation after upstream history cutover

Main: b5ee9dfe45797078b6494f318ad55d2b1bafe21c. Old feature base 8c4e6633098326b94873f86140974306824b0cce. All ten original public heads retained until qualified; no public ref changes yet. Preserve old and new main as candidate parents, fast-forward only after tests. No force pushes, no upstream merges.

- Foundation #691: conflict-free b47283a361a3903b7f2bff5aef9dc11d7cfa8a16; initial Windows CI47940796269 blocked by upstream private ir::build. Minimal visibility repair 78655ee89e9ed3b90ac374ad7707137c88af14cb; CI47941384202 all-targets and rayquery passed, full shader suite still running.
- Shared #633 resolution: hwrt/reconcile-633-b5ee9dfe-work, 55c5bb8e4aae64845d0f5c0789bc9615800b2f5d. Reconciled structure/emit lowering, TLAS descriptors/direct alias, ordered external lists, submit compaction, diagnostics/tally, size-class pool, quad-mask shader cache and pipeline, docs/HWRT.md; retain upstream semantics and variants. CI47941734988 confirmed #429/#452/#602/#633 reconstruct cleanly. #429 failed compile: synthetic quad-mask Translated missing ray_queries and cache test tuple access. Both fixed at 9c23d4aa389f8dfcb5d8d28b430259340dcee190. New exact matrix CI47942102488, workflow 5a6d4f80f95a38bcc337731db03710bd93f8b581. Output branches hwrt/reconcile-<PR>-b5ee9dfe-v3. Verify current upstream and original public pins again before publishing.
- #595 variant structure.rs conflict remains (CI47941734988 job 147056723384). Resolve exact variant against common code; do not overwrite unrelated upstream or add unrelated feature delta. Other variants still pending in matrix.
- CI47938893928 stale pin, CI47939693074 exposed actual conflict set. Keep both as evidence.
- Require production compilation, exact correctness, relevant independent performance gates and integrated qualification. Preserve all prior negative evidence. Once qualified, fast-forward original public branch or publish a replacement then close old PR with cross-link. No duplicate abandoned public PRs.

## 2026-12-08 — public conflict elimination delivered

All ten original upstream PRs are updated by lease-checked fast-forward (no replacement/abandoned PRs, no force push, no merge). GitHub REST verified mergeable=true, mergeable_state=clean on upstream b5ee9dfe45797078b6494f318ad55d2b1bafe21c. Temporarily draft until exact cutover qualification completes; descriptions retain original benchmark provenance and disclose the upstream control failures.

| PR | Published head |
| --- | --- |
| 429 | e87baf38630821b742c7e0db97caaeaec2c3d915 |
| 452 | 139bd0cd7837ce7f6ad35124e96fdc229efe559a |
| 595 | c511a0a87da044ff14dd4fac125a30b6e2a0c3f6 |
| 602 | 4a81cd84f3444c70828af9ea23a334df0b921a08 |
| 633 | 9736bcd5dc71edbd637067dda4ee1e5d889867cf |
| 634 | 2024aaf265fea33152f40992527debe52452e90b |
| 691 | e6f13947fe984f48ece345c4341dc6abc3ac85ec |
| 713 | 47a8af08a834df20f4656b24a2b5abc8ee5d55b0 |
| 714 | fc421cd859258e32adc9400c59ae684329f5daf2 |
| 756 | 8366dc639d0097da88f24f9dc1fce0603d56ef8c |

#595/#756 structure variant: exact byte-identical prefix/suffix and exact multiset of eight reordered test blocks; no semantic differences. All four HWRT-specific structure proof tests preserved (shared blob d0853bca076cfff56741043fe756d54144e37809). #756 reconstructed using complete recursive tree comparison against #595; only seven old-variant paths differ, independently restored correct feature blobs and upstream xmem.rs. Four public heads #633/#634/#713/#714 are v2 candidate children with only three corrected blobs; compare complete trees against v4 matrix before claiming exact qualification. #756 tree likewise must match v4. CI47942955581 tests current production; v3 CI47942102488 superseded, #429 all-targets passed; its full shader failed on same two pre-existing WARP tests. Current baseline CI47942955581 job147060921623: 423 passed, two failed (a_reused_descriptor_register_read_only_behind_its_flag, immediate_sampler_chosen_by_control_flow; WARP compute_pipeline E_INVALIDARG), 4 ignored. Foundation predecessor 78655ee8: all-targets/rayquery PASS, 433/2/7 full shader. Both failures confirmed identical on current main; shared shader owner/Lead needs upstream repair, do not waive. Full runtime/performance requalification not complete. Preserve exact prior rejects; no assertion of new game performance.

## 2026-12-08 — exact current-main requalification; HOLD ALL DRAFTS

User directive supersedes prior Ready restoration: do not mark any of the ten PRs Ready, even after qualification. No upstream merges. Issue #792 confirms intentional new RDNA 2/3 main, old-main archived. Independently checked all ten published heads using GitHub compare against current main 732f275cd49c9050313eb57a9622a4fa906c0879: merge-base is b5ee9dfe45797078b6494f318ad55d2b1bafe21c for every PR; 4 commits behind current tip, all open/draft/mergeable at metadata snapshot. Large ahead counts retain old ancestry; actual file diffs contain HWRT stack dependencies, not full old-main tree. Four upstream commits modify launcher, presets, README and run.conf.default only; check config integration rather than copy old config. New exact-head Windows matrix [CI47946204471](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47946204471), workflow-only 0c79b90bffdb98fb81e145baa67ecf7336ff6960: ten published SHA pins plus current-main control, merge pinned current upstream locally without touching public refs; compile, exact runtime tests and independent full shader suite. No public Ready transitions.

CI47942955581: exact published #429 114 HWRT + 5 HLE + 20 freed; #595 115 HWRT + 5 HLE + 6 lean; #602 127 HWRT + 5 HLE; all exact targeted tests passed; all three full shader runs failed identical 2 WARP tests seen in baseline. Several other jobs exited before reconstruction after upstream advanced; not runtime failures. #756 separate CI47943976604 passed shader and integration; 96 HWRT, 5 HLE, two single-case targeted runs. Physical native RADV parity for #634 passed 4992 observations, zero mismatches; A/A shader parity only, not performance or production D3D12 equivalence. Separate direct-vs-fused physical GPU A/B submitted; private provenance stays in private CI repo. No performance waivers, no new FPS claim. Complete current matrix before publishing any source revision. Shared upstream WARP failures remain Lead/shader owner scope; preserve both failures.

### Physical qualification #634 — direct vs fused REJECTED

Exact #633 direct source blob 052d3056d1bd5e92d0a7aaaf06f9f494e70d4070 and #634 source blob dcd69a496d7308f7b13c6b68c07d02515f597c7c. Original direct shader identical in both heads. Native RADV RX 9060 XT / Mesa 26.2.8, 26 shapes, 24 ABBA + 24 A/A blocks per shape, 4992 observations, zero mismatches; 32/78 gates passed (all 26 GPU medians +15.205..+48.285%, CPU record -72.297..-63.701%, 6/26 wall nonpositive). Native Vulkan diagnostic only: bindings/unsigned atomics and explicit dst bias model D3D12 root UAV offsets. Not equivalent to D3D12 or in-game performance. No Ready transition; keep prior WARP evidence and this physical rejection.

Causal diagnostic: specialize invariant kind/mode in four generated fused shader variants, not production edits. Same physical oracle, 9984 observations zero mismatches. Against original fused 78/78 gates passed: GPU -20.349..-1.738%, wall -9.800..-0.381%, recording -6.856..-3.290%. Against direct 38/78 passed: GPU +13.160..+20.499% in all 26 shapes, wall -2.795..+2.174%, recording -71.350..-62.888%. Overall REJECTED; no production specialization or gate waiver. Invariant format dispatch branch explains part, not all, of GPU penalty. Further investigation should isolate dynamic geometry parameter access and dispatch topology before another source revision. Private raw logs and mapping retained in immutable private CI jobs.

Current exact-head CI47946204471 initial progress: #429/#452/#595/#602 merge against 732f275c and workspace all-targets succeeded; runtime and shader tests pending. Baseline all-targets failed; full shader control running. Latest raw GitHub PR metadata still reports all 10 clean/draft; base metadata snapshot b5ee9dfe, current main 732f275c. Do not equate metadata with full latest-head integration until matrix completes.
