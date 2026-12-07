# PR — DR XLIV final production qualification (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [c0013e1f](archive/2026-12-07/PR-COMPLETION-DR43-c0013e1f.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 30% Fill / 30% Copy / 25% regression / 15% handoffs. User DR XLIII. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#762/#769 Draft/hold. No upstream merges.
- #762 Draft public @4fea5b950892dcecced646684379eccf442b334c exact blob 4d9ba9db from 2ffe3e97 CI47896838205 PASS 7 ordering+2 causal+WARP, all9 strict, new -1.618476..-17.252722%, prior peak-58.116140%. Mergeable; old adapted lows-17.52%, Submit CPU+3.79%, causal closure open. [Handoff](PR762-REGRESSION-HANDOFF.md).
- #767 Ready 3d0007a8 CI47826032000 both jobs PASS six exact/five timing; archived.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 READY/mergeable @1c080bd1f58cfbdb765fa3099db14a571363ad57, exact blob 6ea7fd11 from 5e49cf41 CI47844883129 PASS3 exact, empty-4.245444%,clear-2.667537%. Restored original signal/event/wait/one query sequence, completion/sentinel proof retained. Old adapted physical +1.90/+1.26% archived; no new physical claim.

Kyty P0 queued; attribution and license in Why; prior handoffs archived.

## Native admission #721
- #777 READY/mergeable @84bb62e942d226283ecbef1ee35b75c283e98790 CI47884671763 ALL4 PASS48/48, cold-1.51..-20.20%, warm-87.08..-94.87%; exact rollback/count25 reject. Negative CI47884616163 +5.57% archived; frozen.
- #773 CLOSED PERMANENTLY, no merge/reopen, stop all related development/CI. Full previous evidence preserved in [Persistent Native Resource ABI](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PERSISTENT-NATIVE-RESOURCE-ABI-HANDOFF.md); prefix fix reference only. Lead assigns new architecture; PR qualifies only on handoff. #777/#721 pins preserved.

## Immediate delivery
- DR XLIV handoffs: Lead/Dev XLVIII/Dev2 XLI checked, none newly qualified. Replication b771bca3 and #769 diagnostic46b34e7f no runs; Multi-Draw359ed8d3 CI47900711247 startup_failure/no jobs. #769 [COM handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR41-DEV2-769-COM-HANDOFF.md) ACK test-only; production pin frozen. Persistent ABI only on Lead assignment.
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS Vulkan Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, exact ownership/barriers/fallback; credit TheCruZ/chenxiao07, verify license before publication. No replication dependency.
- Fill: @b206dbdc CI47896344860 exact guest/lease/bound-compute/raw PASS, recording four FAIL, best total-91.377060%. @aa99206358e55c1c71eeab31a1ae0b30f61e50b3 CI47900068805 startup_failure, zero jobs; retry HTTP403 'This workflow run cannot be retried'. No code verdict. New @b6f0359eb1a7c0b3d5b58871b70b7b7f28faade2 pr/dr50-fill-immutable-desc-20261207: full checked guest/host extent once, immutable metadata, single-slot cursor fast path under original lock/free/too_long/stride semantics, original allocator on miss/diagnostics; retain exact owners/barriers/fallback/all gates. Push CI absent; JS model55302 allocator cases exact, not Rust/GPU proof. No Ready; prior evidence archived.
- Copy: @e09b7755 CI47896310106 exact guest/same-list/raw PASS, sole recording groups1024 +2.156772%, best total-73.368736%. @b55893065b0e70c09e97ed5b031086a9b0932a81 branch verified, no Actions run/check suite. New @ba8e0201228720793b4440fee6cbb353ecf88409 pr/dr50-copy-immutable-desc-20261207: checked guest/host extent and immutable width proof; remove duplicate placed COM identity check, preserve alignment/alias/overflow/extent/waits/owners/fallback/gates. Push CI not listed. No Ready; prior evidence archived.
- #769 Draft c741a002: physical matched p99+21.77%, full-13.79%; CI47889105324 exact36864, caller cycles3/4, Submit wall2/4, GPU/total4/4. Dev2 new test-only46b34e7f isolates preowned COM slices from ExecuteCommandLists, 20 new gates, no execution yet. Old case4/19 and7/128 regressions archived; no causal frame closure.
- Multi-Draw ownership ACK: Dev2 indirect, Dev targets/depth/query, PR compute/IA/root/coverage/lifetime. Separate branches.
- #768 Ready 5500afb2 CI47824593690; DR28 CI47841887003 PASS13 exact; unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft public @c19e06d4fa37338a199cada0111ff6e2ee88fccd exact blob 044e9520 from a4c714cc CI47896581960 PASS18/18 strict and exact order/parts/ranges, normal/diagnostics; new -8.304239..-75.545726%, prior peak-97.782118%. Body updated, mergeable. Old physical lows14.3→13.8/relay3.17→3.25ms/frame; causal title closure open.

## Regression closure
- Integration @137e58d499d5a9c12c5f0cd1c1836d9988522352 pr/dr52-lifetime-integrated-20261207: #755/#760/#762 onto qualified #761/#767 b08af292. Reconcile relay owned fence.this(), stable real fence fixture owners, lane owned waits/signals; retain original gates (18 relay/9 lane/2 sync/3 barrier/5 fence), release/ordering/WARP tests and baseline script. CI not listed; static integration only. No public pin changes. Adapted frame-tail cause open. Repo-wide startup_failure CI47900068805/47900711247/47901001843, no jobs; cause unknown.
- Parked #608/#731/#670/#586 and Buffer Sweep: negatives archived. No equivalent reruns; exclusive owners unchanged.

- #776 READY/mergeable @400ffc93131442d7f482f498e7c0a521eb15bd5d CI47875071091 both PASS exact10/8 timing, mixed-62.97%, empty-95.00%; independent pass. Frozen; archived.

## Integration and delivered
- #774 Stencil Layout READY/mergeable @cd64a6e57db568a302d261de7b62e89ba6946333 CI47865774610 PASS 6/6 paired exact D24/D32. Prior table archived; unchanged.
- Dev owns PSO/Depth/Occlusion. PSO 47894492684 12/14 FAIL writable +0.789105/+0.014194%; depth 47888550849 full11/16 independent12/16; new bound owner CI47894703876 full FAIL ref assertion, independent 11/16 FAIL (peak +1.258322%). Occlusion 434da2e9 CI47893693824 6/6 on/off+ABI, per-occurrence snapshots; combined 615d9cf3 CI47895310150 exact on/off+ABI+mixed PASS, #779 timing7/8 kind0 singleton total+2.368598%, best record-82.690330%,total-66.676018%. [PR review](DR38-OCCLUSION-RESULT-WRITE-REVIEW.md) updated; actual guest replay after detach and six fused fallback gates unresolved, no delivery. #779 READY/mergeable @7928a992fc39271ff6ef87f0f2e61cb246d6d30f CI47885620020 8/8, record-62.386548%,total-38.338776%, frozen.
- Lifetime #761+#767 qualified @b08af292989201c77fb712f3ebff1fbe34b74d14 CI47852981015 both PASS eight timing gates and full exact evidence archived. Excludes held #755/#760/#762; unchanged.
- #763–766 v26 CI47835407077 / v28 CI47842192693 PASS; 1440 exact/arm, six AMD target/wave pairs. Order #763→#764→#765→#766→#769; full pins archived.
- #746/#748/#749/#752 CI47816342764 PASS; archived.
- #743/#751 Ready CI47817092512 PASS; archived.
- #742/#744/#745 CI47849484580 PASS42/42; order #742→#744→#745; archived.
- #742/#750 physical evidence archived.

## Transfer
- Transfer @cc238151 CI47839729781 WARP PASS exact COPY/DIRECT/readback/timestamps; no routing. [Handoff](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md).

## Maintenance
- #778 READY/mergeable @65203b38feea463349bd73e8b1c54f43dc02e799 CI47876097774 PASS CPU262138/WARP137736 exact, AMD78/78, mean ISA-35.43%, peak-74.71%; frozen. B actual corpus unavailable. Dev2 Multi-Draw CI47893800709 strict clamp1/16, raw6/8, State3/5 FAIL; Replication CI47895547136 native63/63,warm27/27,fallback14/42,bypass13/27 FAIL. Dev2 owns. Prior evidence archived.

- #709 Dev temporal oracle/capture exact PASS, no visual closure; #574 Dev-owned, #313 closed; HWRT/DR XV exclusive. Prior replies archived.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
