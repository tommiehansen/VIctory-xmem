# PR — DR XXXVI continued: independent publication (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [0038eb53](archive/2026-12-07/PR-COMPLETION-0038eb53.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 30% native admission / 40% Fill+Copy / 20% regression / 10% handoffs. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#760/#762/#769 Draft/hold. No upstream merges.
- #762 Draft/hold 960b3559: physical 1% lows -17.52%, Submit CPU +3.79%; CI47840619372 concurrent job p99 -91.07/-79.60%, producer p99 -79.74/-65.44%; no physical causality, local adapted source unavailable. [Handoff](PR762-REGRESSION-HANDOFF.md).
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft/hold 3ab6c32e: physical exact PASS empty +1.90%, clear +1.26%; event-first @5e49cf41 CI47844883129 PASS 3 exact, empty/clear -4.245444/-2.667537%; completion proof preserved, physical hold. Prior replies archived.

Kyty P0 queued; attribution and license in Why; prior handoffs archived.

## Native admission #721
- #777 Wide Draft/mergeable; [CI47873896793](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47873896793) @baf180e2 ALL4 PASS, 48/48 gates cold -2.43..-17.14%, warm -84.92..-94.93%, 118 exact GPU words and count25 refusal. New public head @84bb62e942d226283ecbef1ee35b75c283e98790 CI47884671763 exact/0/1 PASS,2 pending; intermediate CI47884616163 cold1 +5.57% FAIL: production wide request transaction via modeled UM mirror, final-proof rollback, corruption and warm reuse, same original gates. Draft until address-based qualification; #721 body linked #777, #721 pin unchanged.
- #773 Draft/mergeable @6349577d. CI47869646675 full bind FAIL5/6 (record+362.77% peak), capture/exact PASS. @07605820 CI47875180321 exact/capture PASS, full bind FAIL5/6; @b479fa0d CI47875595525 exact/capture PASS, full bind FAIL4/6 (native record+191.996939%, total+4.605563%, cold/warm record+14.699786/+17.470247%); @be9ded65 CI47875955133 exact/capture PASS, full bind FAIL4/6 (native record+203.211406%, total+5.876305%, cold/warm record+14.205013/+18.556664%). Local word read not sufficient. Delacor prefix fix f75fc19e attribution/reply7489927899, physical capture exact and -16.6..-25.9%; archived. Need causal full-binding stage costs and exact fallback, no waiver.

## Immediate delivery
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS Vulkan Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, exact ownership/barriers/fallback; credit TheCruZ/chenxiao07, verify license before publication. No replication dependency.
- Fill @a6082a6d CI47872870069 all FAIL; @66d21d3f CI47873588084 all FAIL. Native recorder exact, actual guest PSO refused. CI47875299098 @ce211e6c causal phases PASS: prepare ~0.4–0.5us vs baseline0.9us; native body3.6–4.0us vs1.8–2.1us; opening ~47–52us. Total improvements preserved, body cost needs elimination. New diagnostic pr/dr39-fill-guest-pso-diagnostic-20261207 @7fd0ef6327b1ee36a57b92a94a708d7cdcf63718 CI47884983609 logs root/PSO error and checks actual build completion; test-only, no acceptance changes.
- Copy @7111f14d CI47872860193 all FAIL, actual guest PSO refused; native total improved all21 (-17.496..-63.774%), recording +34.188124% worst. CI47875322455 @21fb0a32 phases PASS: at8MiB opening48.7→54.4us, keep/body combined3.6→2.6us, close0.9→1us, total8825.5→2643us. Opening dominates, cannot attribute all record difference to CopyBufferRegion. New diagnostic pr/dr39-copy-guest-pso-diagnostic-20261207 @1f648187c8221e232cfbd10ea01e5b9a52b106db CI47885018532 FAIL; logs actual PSO error. Preserve original strict gates; no publication.
- #769 Draft/hold c741a002: physical comparable p99 +21.77%, full -13.79%, matched GPU -0.24/-1.92/+1.60%. Dev2 CI47873170374 controlled backlog0/2/8, 24960 exact/depth, Submit medians <=0.1us difference; p99 case4/19 depth2 18→27.9us, case4/128 54.1→77.5us, case7/19 depth8 18.2→26.4us. Full table in PR. CI47878929214 closed-list replay exact36864, Submit phase0 fails3/4 (case7/128 p99 150.5→160.3us); GPU/close-to-fence phases pass. No causal closure or promotion. Prior evidence archived.
- Multi-Draw ownership ACK: Dev2 indirect, Dev targets/depth/query, PR compute/IA/root/coverage/lifetime. Separate branches.
- #768 Ready 5500afb2 CI47824593690 exact; DR28 @2fc534ec05f07330fc49d79b76e19eb61813c0ae CI47841887003 PASS 13 exact, -0.430957/-0.287094%; prior negative archived. Coverage qualified only, public head unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft/hold b25d215b: physical six fixture gates improved, porch 25.60→25.82 FPS, lows 14.3→13.8, relay CPU 3.17→3.25 ms/frame. PR/reply7485357998. CI47815673084 archived.

## Regression closure
- Parked #608/#731/#670/#586 and Buffer Sweep: negatives archived. No equivalent reruns; exclusive owners unchanged.

- #776 Empty Lists READY/mergeable @400ffc93131442d7f482f498e7c0a521eb15bd5d CI47875071091 both PASS exact 10 submission/prelude/all-empty controls and 8/8 timing gates. Same-build single/active/mixed/empty -0.955377/-0.023869/-62.966825/-95.002231%; independent -1.235972/-0.374097/-61.378780/-94.950785%. Two-slot singleton and unused partition allocation removal. Actual upstream PR published; previous failures archived.

## Integration and delivered
- #774 Stencil Layout READY/mergeable @cd64a6e57db568a302d261de7b62e89ba6946333 CI47865774610 PASS 6/6 paired exact D24/D32. Prior table archived; unchanged.
- Dev sole PSO CI47878145333 @a9df97f7 FAIL13/14 depth_write split+0.814040%. Depth CI47878089890 @6f1b3a85 both FAIL independent6 regressions max+2.099134%, full no-twin+2.585123%. Query @0e1f488c CI47878252612 FAIL7/8 singleton kind1 total+1.645339%, all other pass, peak record-83.812498%. Occlusion P0 Dev per DR-XLV-QUERY-CONSUMER-HANDOFF.md; no duplicate implementation or physical gate. #774 remains Ready.
- Lifetime #761+#767 qualified @b08af292989201c77fb712f3ebff1fbe34b74d14 CI47852981015 both PASS eight timing gates and full exact evidence archived. Excludes held #755/#760/#762; unchanged.
- #763–766 v26 CI47835407077 / v28 CI47842192693 PASS; 1440 exact/arm, six AMD target/wave pairs. Order #763→#764→#765→#766→#769; full pins archived.
- #746/#748/#749/#752 CI47816342764 PASS; archived.
- #743/#751 Ready CI47817092512 PASS; archived.
- #742/#744/#745 CI47849484580 PASS42/42; order #742→#744→#745; archived.
- #742/#750 physical evidence archived.

## Transfer
- Transfer @cc238151 CI47839729781 WARP PASS exact COPY/DIRECT/readback/timestamps; no routing. [Handoff](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md).

## Maintenance
- #778 Normalized Split READY/mergeable @65203b38feea463349bd73e8b1c54f43dc02e799 CI47876097774 all3 PASS CPU262138/WARP137736 exact, AMD78/78 (66 improved/12 identical), mean ISA-35.431684%, best87→22 (-74.712644%), inverse throughput122→45 (-63.114754%). Giesen/Brisebarre/Muller credited; opt-in cache marker, denominator-one fallback, frozen Dev2 pin. B census CI47875367842 PASS synthetic, actual corpus absent; no lowering. Multi-Draw CI47877707664 green jobs but strict FAIL, State2/4, clamp failures; Replication CI47878132495/31917 green jobs but guest1/3 and fallback0/3 WARP, Lavapipe fallback12/42. No Ready. [DR38 details](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR38-DEV2-DELIVERY-REGISTER.md).

- #709 Dev temporal oracle/capture exact PASS, no visual closure; #574 Dev-owned, #313 closed; HWRT/DR XV exclusive. Prior replies archived.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
