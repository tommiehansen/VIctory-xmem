# PR #1 — DR LI cutover (2026-12-08)

100% migration, zero new features. Read Lead DR-LI-UPSTREAM-CUTOVER-P0.md first. PR1 native-transfer-query, queue-lifetime, pipeline, texture-memory, other; PR2 shader/descriptor-ABI; preserve pre-existing ownership. #730/#660/#656 three-way patches PR2, no duplicate; #732 pre-existing PR1. HWRT/semantic memory/Dev #574 exclusive. #773 closed. Upstream b2c61bcc49fdd8c687300132c1274f8cd0d06b9e (docs-only advance from 732f275c); fetch live main before each new branch/publication. No upstream merges/force push.

## Public verification
#580 de8eeb5ef7083d6d7dad57755ef435456f927f51, CI47944755476, 512→1 queries,16 pairs -99.370083%, debug/release exact. #716 89b161dbccf902d9f115be892ec2f8a5c8434452, CI47944880458,96 pairs,3/3 medians -0.926004/-3.797507/-93.286705%, both placement/readback regressions pass; #703 prerequisite. Both were already advanced by concurrent work; PR1 verified raw mergeability and exact tested blobs and added public CI evidence, did not repeat ref writes. 122 open/18 mergeable/104 nonmergeable at live check (temporary unknown after docs commit resolved). Earlier #754/#703/#715/#381/#645 clean.

## Active owned migration, no duplicate job
|PR|Branch|Candidate|CI|State|
|--|--|--|--|--|
|725|pr1/dr-li-reconcile-725-20261208|d1a96c45eeaae140c5f63eadce72bfa8618c605e|47947731679|running; upstream wake preserved, fixture stage masks/sample metadata adapted; base b2c61bcc|
|774|pr1/dr-li-reconcile-774-20261208|0061e520da0c3cf252f05b92e6cb879076d6fa76|47947821022|running; prior 47947121509 E0277 fixed retirement refs(&b.buffer); base 732f275c|
|760|pr1/dr-li-reconcile-760-20261208|50fbd6d459fc12f18e48220811d066fa804c046c|47947138946|running; base 732f275c|
|719|pr1/dr-li-reconcile-719-20261208|f41b76249abc2c5e3dc65763af2b31bdf2fe47ea|47947298501|running; base 732f275c|
|720|pr/dr-li-reconcile-720-20261208|a39cc83fb019db3bb2cd88bcbb6fd1c8c2702600|47947175125|running; prior 47944580720 initial exact8 passed, missing paired fixture restored; base  a174cc14 plus source-identical subsequent docs/launcher|
|732|pr/dr-li-reconcile-732-sampled-20261208|2507eede9b96c0993f1abbfeeee62a4464c3b20e|47945910916|sample fixture success; prior timing nonzero +0.351307% reject, no promotion|
|751|pr/dr-li-reconcile-751-20261208|bf5e4703dbc48f756717ce8a835b6cd8217e502c|47945138710|correctness PASS, timing5/6 compute +0.9151% reject|
|729|pr/dr-li-reconcile-729-20261208|b18b12b24653dfa41eb740826a94a39291f5922a|47943620851|exact PASS timing5/7 reject|
|728|pr/dr-li-reconcile-728-20261208|334ca317821717696e8648524146bd4dab1d6f20|47944896406|crate::pull removed; no blind reintroduction|

#788/#790/#779/#784 exact blockers in DR51-CUTOVER-DELIVERY.md, no feature expansion; #755/#762/Lifetime regressions remain frozen except required migration. #743 source audit: three files, HostPipeline::new quad arg, translated() quad-stage selection, new stage masks and samples; preserve new semantics, coordinate #751. Private CI globally coordinated; previous census complete, do not duplicate six patches. Common register rows refresh only with verified public results, do not overwrite PR2.
