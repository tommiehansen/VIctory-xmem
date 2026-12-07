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
