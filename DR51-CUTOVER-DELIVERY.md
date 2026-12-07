# PR1 — DR LI P0 cutover reconciliation — 2026-12-08

Issue #792 confirms upstream force-replaced main with new RDNA line. Maintainer confirmed intended, no global graph repair by us (no upstream write permission). Old main 05f0961b, old fork base 8c4e6633 preserved. Fork main 3a88eb14f865fb9678c4c49a1baa814ea3787f9a same tree as upstream 732f275cd49c9050313eb57a9622a4fa906c0879; tracking/upstream-main exact. All future branches must use live upstream SHA. [Shared P0 policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md).

**Ownership:** PR1 original, 100% migration / 0% new feature development. New branches `pr1/`; retain previously started `pr/` branches incl #732. PR2 owns shader/descriptor-ABI except in-flight PR1. HWRT/DRXV/Dev #574 exclusive. Three-way patches #730/#660/#656 handed to PR2 for review (private census job 147069152287); PR1 does not implement these. Coordinate private runner slots before submission.

## Resolved, original public PRs
#754 bf6003a3, #703 60def30d248898f3c98131cbf3533eaa5612836a CI47943538281 16/16 paired wins (-63.747518/-31.919811%), exact two buffers/placement. #715 f73e2606eea8558c5e7f66bd2b9c5a434454e7a4 CI47943524786 24 pairs, -47.791353/-15.606559/-20.453132%, exact known mutation. Windows/WARP. Both actual PRs mergeable, one file, public descriptions updated. Source base a174cc14, later changes documentation/launcher/presets only. No force pushes.
HWRT owner verified mergeable #756,#714,#713,#691,#634,#633,#602,#595,#452,#429. #381 628694f5f22b78aa0cdebb4342be27452703c955 CI47944771884 96 exact arms,21/24 wins,3/3 paired medians -4.628761/-38.321140/-67.994288%; raw GitHub clean,2 files. Latest list 122 open (new #795),18 mergeable,104 nonmergeable including new public reconciliations #580/#716.

## Independent qualification
|PR|candidate|CI|status|
|--:|--|--|--|
|720|a39cc83fb019db3bb2cd88bcbb6fd1c8c2702600|47947175125|CI PASS compile/diagnostics/exact; 64 pairs (4x16); strict paired recording gate REJECT +1.666667% no-prior-read/no-producer, submit -65.542159%; remaining record 0/-25/-23.928571%, submit -1.821844/-34.258649/-34.114687%. No publication.|
|729|b18b12b24653dfa41eb740826a94a39291f5922a|47943620851|exact passed, reject 5/7 timing, count1/32 mode1 +0.373428/+0.476556%|
|751|bf5e4703dbc48f756717ce8a835b6cd8217e502c|47945138710|exact PASS, 5/6 timing REJECT compute +0.9151%; fixture metadata corrected|
|732|bd8f67a7|47944466589/47944466866|eight regular timing gates PASS; nonzero fallback +0.351307% REJECT; missing original separate sample fixture restored on 2507eede CI47945910916 PASS 16/16 exact sampled-output arms; timing regression remains, no promotion|
|580|de8eeb5ef7083d6d7dad57755ef435456f927f51|47944755476|published clean; debug/release exact,512→1 native queries,paired -99.370083%|
|381|7904ba37c1296a2a02efa66ff42947bdfda05df1|47944771884|published/clean as above|
|645|8f757814dd7c28bf3f1f8ce202d6493a74006544|47944792218|published/clean;96 exact dwords,negative control fails as expected,paired isolated guard cost +5.061ns/call (correctness fix)|
|716|89b161dbccf902d9f115be892ec2f8a5c8434452|47944880458|published clean;96 pairs,3/3 medians -0.926004/-3.797507/-93.286705%;exact readback/offsets,#703 prerequisite|
|728|334ca317821717696e8648524146bd4dab1d6f20|47944896406|compile reject E0433 upstream removed crate::pull; reimplement only on actual equivalent boundary, #715 prerequisite included|

|774|15e2bea639a714c949deba930ce7facbcdaa2fa3|47947121509|compile REJECT E0277 Box<StencilCopy> not Interface; adapt to new upstream stencil ownership, no timing result|
|760|50fbd6d459fc12f18e48220811d066fa804c046c|47947138946|compile/diagnostics PASS, WARP 2/3 tests PASS; empty median +0.413918% REJECT, clear -1.608003%; prior physical local regression not waived|
|719|f41b76249abc2c5e3dc65763af2b31bdf2fe47ea|47947298501|compile/diagnostics and adjacent_placed_snapshot_requires_exact_disjoint_ranges PASS; paired/remaining checks still running|

#788 2ae38f39 CI47941889559 reject singleton total+10.585555%, record-12.719584%, A/A total+2.307261%. Other gates pass. #790 f232e4a7 CI47942566035 all exact, reject singleton record+1.119691%,total+14.175285%,g256 record+0.806452%; 5/8. #779 7b01baea CI47942592064 exact owned and mixed 2/2 each, reject binary singleton record+3.086626%,total+11.318419%; #784 blocked by safe integration and retirement semantics. No promotion or equivalent reruns.

## Backlog
First actual Git census 119 conflicted heads: 13 EXACT_CONTEXT,12 THREE_WAY_REVIEW,80 CONFLICT,14 REVIEW (large/dependencies). 11 nonexclusive ready exact-context candidates prepared including six published; #652 exclusive memory, #402 draft. Second census grouping conflict paths and six ready three-way patches (#774,#760,#730,#719,#660,#656) completed:102 scoped heads,11 exact,11 three-way,75 conflict,5 review. Six patches emitted for review. Shared conflicts draw.rs11,shader/lib.rs10,host.rs6,list.rs6,pipeline.rs5,resource.rs5; see private CI register. Do not copy entire old files or bypass strict gates. Preserve original test/workflow where applicable; private CI for Linux. HWRT exclusive, semantic memory exclusive; review scopes. #773 stays closed.
