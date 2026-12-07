# PR — DR XLV final production qualification (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [a8a402ee](archive/2026-12-07/PR-COMPLETION-DR44-a8a402ee.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 30% Fill / 30% Copy / 25% regression / 15% handoffs. User DR XLIII + P0 completion. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#762/#769 Draft/hold. No upstream merges.
- #762 Draft public @4fea5b950892dcecced646684379eccf442b334c exact blob 4d9ba9db from 2ffe3e97 CI47896838205 PASS 7 ordering+2 causal+WARP, all9 strict, new -1.618476..-17.252722%, prior peak-58.116140%. Mergeable; old adapted lows-17.52%, Submit CPU+3.79%, causal closure open. [Handoff](PR762-REGRESSION-HANDOFF.md).
- #767 Ready 3d0007a8 CI47826032000 both jobs PASS six exact/five timing; archived.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 READY/mergeable @1c080bd1f58cfbdb765fa3099db14a571363ad57, exact blob 6ea7fd11 from 5e49cf41 CI47844883129 PASS3 exact, empty-4.245444%,clear-2.667537%. Original event-first sequence, completion/sentinel proof retained. Old physical+1.90/+1.26% archived.

Kyty attribution/license in Why; handoffs archived.

## Native admission #721
- #777 READY/mergeable @84bb62e942d226283ecbef1ee35b75c283e98790 CI47884671763 ALL4 PASS48/48, cold-1.51..-20.20%, warm-87.08..-94.87%; exact rollback/count25 reject. Negative CI47884616163 +5.57% archived; frozen.
- #773 CLOSED PERMANENTLY, no merge/reopen, stop all related development/CI. Full previous evidence preserved in [Persistent Native Resource ABI](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PERSISTENT-NATIVE-RESOURCE-ABI-HANDOFF.md); prefix fix reference only. Lead assigns new architecture; PR qualifies only on handoff. #777/#721 pins preserved.

## Immediate delivery
- DR XLV: Lead P0 completion ACK, Dev L replay review ACK, Dev2 XLII; no qualified new handoff. #769 CI47904477469 b0a3fe34 pending. Replication CI47903659502 native63/63,warm27/27,fallback13/42; CI47904411952 native62/63,warm27/27,fallback14/42, both population/cold FAIL despite green jobs. e74475ef WARP CI47903659588 actual State active256/257/512 exact10764288 + loose98304, four timing FAIL (record+118.60..131.83%; fallback total+1.846805%). State CI47904412018 pending; Multi-Draw CI47903961281 FAIL State1/5 exact276480,clamp354456 exact, strict timing fails. Persistent ABI only on Lead assignment.
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS Vulkan Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, exact ownership/barriers/fallback; credit TheCruZ/chenxiao07, verify license before publication. No replication dependency.
- Fill: b206dbdc CI47896344860 exact PASS, four recording FAIL, total peak-91.377060%. aa992063 CI47900068805 startup_failure/no jobs, retry403. Source b6f0359eb1a7c0b3d5b58871b70b7b7f28faade2: checked placed extent/immutable metadata/single-slot allocator under original lock, fallback/ownership/barriers preserved; JS55302 allocator cases exact only. Latest @ea1cc3d3c2f9cf2549906ed7311cbc935af1aee2 pr/dr50-fill-immutable-desc-20261207: workflow-only recovery, diagnostics compile/manual trigger, original gates. CI absent. No Ready.
- Copy: e09b7755 CI47896310106 exact guest/same-list/raw PASS, groups1024 recording+2.156772%, total peak-73.368736%. b5589306 no CI. Source ba8e0201228720793b4440fee6cbb353ecf88409 checked extent/immutable width, remove duplicate COM identity, preserve alias/alignment/overflow/ownership/waits/fallback. JS7603200 finite extent cases exact only. Latest @966c98496803ff96502aaa727f7538f3832fd79f pr/dr50-copy-immutable-desc-20261207 workflow-only recovery, diagnostics compile/manual trigger, original gates. CI47904999585 running. No Ready.
- #769 Draft c741a002: physical matched p99+21.77%, full-13.79%; CI47889105324 exact36864, caller cycles3/4, Submit wall2/4, GPU/total4/4. Dev2 test-only COM isolation; no causal frame closure; archived details.
- Multi-Draw ownership ACK: Dev2 indirect, Dev targets/depth/query, PR compute/IA/root/coverage/lifetime. Separate branches.
- #768 Ready 5500afb2 CI47824593690; DR28 CI47841887003 PASS13 exact; unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft public @c19e06d4fa37338a199cada0111ff6e2ee88fccd exact blob 044e9520 from a4c714cc CI47896581960 PASS18/18 strict and exact order/parts/ranges, normal/diagnostics; new -8.304239..-75.545726%, prior peak-97.782118%. Body updated, mergeable. Old physical lows14.3→13.8/relay3.17→3.25ms/frame; causal title closure open.

## Regression closure
- CI recovering: DR smoke47903765296 Linux+Windows PASS, Dev2 smoke47904102979 PASS; real jobs started. Prior startup failures47900068805/47900711247/47901001843 no jobs; cause unknown. Re-triggered missing Fill/Copy once, no repeated failed experiments. Ready pins verified unchanged/mergeable.
- Integration pr/dr52-lifetime-integrated-20261207 @33814af50447fd0ce1d743c5bd98d0d32440c6b9: prior137e58d4 CI47903492807 compile FAIL missing valid_completion/recover_sync_completion. Restored exact #760 helpers incl attributes; CI47904868438 running. #755/#760/#762 onto #761/#767 b08af292, owned fences and 37 strict gates retained. Causal tail pr/dr53-lifetime-causal-tail-20261207 @f86c5089dd04f9a122dd4f0d2a04fab68ec5fb90: baseline8c4e6633 vs public #755/#762, real WARP ordered relay write/fence, lane GPU/blocked, 16 pairs x128 samples, 34 strict median/p99 gates. Prior666530a9 CI47904651783 running; latest CI47905181707 queued. 
- Parked #608/#731/#670/#586 and Buffer Sweep: negatives archived. No equivalent reruns; exclusive owners unchanged.

- #776 READY/mergeable @400ffc93131442d7f482f498e7c0a521eb15bd5d CI47875071091 both PASS exact10/8 timing, mixed-62.97%, empty-95.00%; independent pass. Frozen; archived.

## Integration and delivered
- #774 Stencil Layout READY/mergeable @cd64a6e57db568a302d261de7b62e89ba6946333 CI47865774610 PASS 6/6 paired exact D24/D32. Prior table archived; unchanged.
- Dev owns PSO/Depth/Occlusion. DR L replay85bd1f52 CI47903874487,4646226e CI47903697832,b17c304c CI47902732311 compile FAIL missing slot/signal_slot; PR [review ACK](DR38-OCCLUSION-RESULT-WRITE-REVIEW.md) recorded cause and scoped replay/last owner/split/duplicate/descriptor pressure checks. Dev fix d358ee5a CI47904480415 and prior7bc80110 CI47904350134 pending. Depth1415b34f CI47904015277, PSO048942d5 CI47903780655 pending. Earlier depth ownership+5 timing,PSO2,Occlusion singleton+2.368598%/six fused FAIL archived. #779 READY/mergeable @7928a992fc39271ff6ef87f0f2e61cb246d6d30f CI47885620020 8/8 record-62.386548%,total-38.338776%, frozen.
- Lifetime #761+#767 qualified @b08af292989201c77fb712f3ebff1fbe34b74d14 CI47852981015 both PASS eight timing gates and full exact evidence archived. Excludes held #755/#760/#762; unchanged.
- #763–766 v26 CI47835407077 / v28 CI47842192693 PASS; 1440 exact/arm, six AMD target/wave pairs. Order #763→#764→#765→#766→#769; full pins archived.
- #746/#748/#749/#752 CI47816342764 PASS; archived.
- #743/#751 Ready CI47817092512 PASS; archived.
- #742/#744/#745 CI47849484580 PASS42/42; order #742→#744→#745; archived.

## Transfer
- Transfer @cc238151 CI47839729781 WARP PASS exact COPY/DIRECT/readback/timestamps; no routing. [Handoff](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md).

## Maintenance
- #778 READY/mergeable @65203b38feea463349bd73e8b1c54f43dc02e799 CI47876097774 PASS CPU262138/WARP137736 exact,AMD78/78,mean ISA-35.43%,peak-74.71%; frozen. B corpus unavailable. Dev2 prior failures archived.

- #709 Dev temporal oracle/capture exact PASS, no visual closure; #574 Dev-owned, #313 closed; HWRT/DR XV exclusive. Prior replies archived.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
