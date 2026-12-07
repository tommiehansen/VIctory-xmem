# DR LI P0 cutover reconciliation — 2026-12-08

Issue #792 confirms upstream force-replaced main with new RDNA line. Maintainer confirmed intended, no global graph repair by us (no upstream write permission). Old main 05f0961b, old fork base 8c4e6633 preserved. Fork main 3a88eb14f865fb9678c4c49a1baa814ea3787f9a same tree as upstream 732f275cd49c9050313eb57a9622a4fa906c0879; tracking/upstream-main exact. All future branches must use live upstream SHA. [Shared P0 policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md).

## Resolved, original public PRs
#754 bf6003a3, #703 60def30d248898f3c98131cbf3533eaa5612836a CI47943538281 16/16 paired wins (-63.747518/-31.919811%), exact two buffers/placement. #715 f73e2606eea8558c5e7f66bd2b9c5a434454e7a4 CI47943524786 24 pairs, -47.791353/-15.606559/-20.453132%, exact known mutation. Windows/WARP. Both actual PRs mergeable, one file, public descriptions updated. Source base a174cc14, later changes documentation/launcher/presets only. No force pushes.
HWRT owner verified mergeable #756,#714,#713,#691,#634,#633,#602,#595,#452,#429. #381 628694f5f22b78aa0cdebb4342be27452703c955 CI47944771884 96 exact arms,21/24 wins,3/3 paired medians -4.628761/-38.321140/-67.994288%; raw GitHub clean,2 files. Latest list 122 open (new #795),16 mergeable,106 nonmergeable including #645 after verification.

## Independent qualification
|PR|candidate|CI|status|
|--:|--|--|--|
|720|c15ccfda364c0f66bcd85fef306f1bfe7d8a970c|47944580720|test-only settle API wrapper; pending|
|729|b18b12b24653dfa41eb740826a94a39291f5922a|47943620851|exact passed, reject 5/7 timing, count1/32 mode1 +0.373428/+0.476556%|
|751|bf5e4703dbc48f756717ce8a835b6cd8217e502c|47945138710 pending|prior CI47944450214 E0063/E0061 test constructors quad,writes_uav,HostPipeline::new bool fixed|
|732|bd8f67a7|47944466589/47944466866|eight regular timing gates PASS; nonzero fallback +0.351307% REJECT; missing original separate sample fixture restored on 2507eede CI47945910916 pending|
|580|ce73eab43df296eaf9529205599ccd5763c382a8|47944755476|native targeted tests/report pending|
|381|7904ba37c1296a2a02efa66ff42947bdfda05df1|47944771884|published/clean as above|
|645|8f757814dd7c28bf3f1f8ce202d6493a74006544|47944792218|published/clean;96 exact dwords,negative control fails as expected,paired isolated guard cost +5.061ns/call (correctness fix)|
|716|e14e1f2e62979df8a688d879ed5daf8e3f5759e8|47944880458|#703 prerequisite included, exact/timing pending|
|728|334ca317821717696e8648524146bd4dab1d6f20|47944896406|compile reject E0433 upstream removed crate::pull; reimplement only on actual equivalent boundary, #715 prerequisite included|

#788 2ae38f39 CI47941889559 reject singleton total+10.585555%, record-12.719584%, A/A total+2.307261%. Other gates pass. #790 f232e4a7 CI47942566035 all exact, reject singleton record+1.119691%,total+14.175285%,g256 record+0.806452%; 5/8. #779 7b01baea CI47942592064 exact owned and mixed 2/2 each, reject binary singleton record+3.086626%,total+11.318419%; #784 blocked by safe integration and retirement semantics. No promotion or equivalent reruns.

## Backlog
First actual Git census 119 conflicted heads: 13 EXACT_CONTEXT,12 THREE_WAY_REVIEW,80 CONFLICT,14 REVIEW (large/dependencies). 11 nonexclusive ready exact-context candidates prepared including four published; #652 exclusive memory, #402 draft. Second census grouping conflict paths and six ready three-way patches (#774,#760,#730,#719,#660,#656) completed:102 scoped heads,11 exact,11 three-way,75 conflict,5 review. Six patches emitted for review. Shared conflicts draw.rs11,shader/lib.rs10,host.rs6,list.rs6,pipeline.rs5,resource.rs5; see private CI register. Do not copy entire old files or bypass strict gates. Preserve original test/workflow where applicable; private CI for Linux. HWRT exclusive, semantic memory exclusive; review scopes. #773 stays closed.
