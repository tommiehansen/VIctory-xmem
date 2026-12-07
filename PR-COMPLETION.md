# PR — DR XXXVI regression closure (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [0e4a80bd](archive/2026-12-07/PR-COMPLETION-0e4a80bd.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 30% native admission / 40% Fill+Copy / 20% regression / 10% handoffs. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#760/#762/#769 Draft/hold. No upstream merges.
- #762 Draft/hold 960b3559: physical 1% lows -17.52%, Submit CPU +3.79%; CI47840619372 concurrent job p99 -91.07/-79.60%, producer p99 -79.74/-65.44%; no physical causality, local adapted source unavailable. [Handoff](PR762-REGRESSION-HANDOFF.md).
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft/hold 3ab6c32e: physical exact PASS empty +1.90%, clear +1.26%; event-first @5e49cf41 CI47844883129 PASS 3 exact, empty/clear -4.245444/-2.667537%; completion proof preserved, physical hold. Prior replies archived.

Kyty P0 queued; attribution and license in Why; prior handoffs archived.

## Native admission #721
- #721 Wide @b1c64fb8 CI47869797247 exact PASS, 2/3 timing blocks PASS; block0 cold count1 +7.738095%, count8 +0.342602%, count24 +0.480769%; warm24/24 pass. New pr/dr37-wide-exclusive-lease-20261207 @baf180e24856401620f0e7c88a1b3736550f8074 CI47873896793: exclusive NativeRawLease owns buffers; omit redundant release-mode heap keep only in private reserved path, preserve staged/diagnostics and revalidation. CI47873896793 exact + timing0 PASS, timing1/2 pending; actual reserved GPU readback, original gates.
- #773 Draft/mergeable public @6349577d. CI47869646675 @37a7f0e1 exact + capture8/8 PASS (-18.54..-29.44%); full bind FAIL 5/6 (native record +362.768663%, total +8.089974%; cold refusal +22.167945/+0.438825%; warm +20.227273/-5.090936%). Delacor report7489779125 Wine capture +7.4..70.3%; prefix-only fix f75fc19e -16.6..-25.9% across 2 runs, physical exact. PR body/reply7489927899 updated. New pr/dr38-mixed-early-refusal-20261207 @07605820 CI47875180321 moves warm check before UM/heap and fixed request array; @b479fa0d CI47875595525 includes Delacor prefix init. pr/dr38-mixed-local-proof-20261207 @be9ded65f14986c23570082c62b899d630ec624f CI47875955133 uses checked immutable local words instead of repeated guarded guest reads; retains view/mirror/ownership proofs. All original gates; no public head change.

## Immediate delivery
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS Vulkan Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, exact ownership/barriers/fallback; credit TheCruZ/chenxiao07, verify license before publication. No replication dependency.
- Fill @a6082a6d CI47872870069 timing0/1/2 FAIL record peak +8.805491%, total improves; exact pending. @66d21d3f CI47873588084 all FAIL: guest PSO refused at pipeline.rs:262 host_pipeline_for_dispatch(p).is_some(); record peak +17.136376%, total improvements retained. Prior exact native recorder pass, guest activation unproven. Causal phase-only pr/dr38-fill-recording-phases-20261207 @ce211e6c748635fcc73c1269cb04bd4a6dbf7f8a CI47875299098 queued; separate open/prepare/body/close, original acceptance gates unaffected. Diagnose PSO refusal before further production changes.
- Copy @7111f14d CI47872860193 all 3 timing FAIL, peak record +34.188124% (block0 +0.692521%, block2 +5.733657%); total improved all 21 (-17.496..-63.774%). Exact pending. pr/dr38-copy-recording-phases-20261207 @21fb0a322ed14ae33c528d99a71af2f4414d1320 CI47875322455 isolates open/keep/body/close; no gate relaxation. Prior pins archived.
- #769 Draft/hold c741a002: physical comparable p99 +21.77%, full -13.79%, matched GPU -0.24/-1.92/+1.60%. Dev2 CI47873170374 controlled backlog0/2/8, 24960 exact/depth, Submit medians <=0.1us difference; p99 case4/19 depth2 18→27.9us, case4/128 54.1→77.5us, case7/19 depth8 18.2→26.4us. Full table added to PR, no duplicate reply. Prior exact/ISA/integration archived, no causality or promotion.
- Multi-Draw ownership ACK: Dev2 indirect, Dev targets/depth/query, PR compute/IA/root/coverage/lifetime. Separate branches.
- #768 Ready 5500afb2 CI47824593690 exact; DR28 @2fc534ec05f07330fc49d79b76e19eb61813c0ae CI47841887003 PASS 13 exact, -0.430957/-0.287094%; prior negative archived. Coverage qualified only, public head unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft/hold b25d215b: physical six fixture gates improved, porch 25.60→25.82 FPS, lows 14.3→13.8, relay CPU 3.17→3.25 ms/frame. PR/reply7485357998. CI47815673084 archived.

## Regression closure
- Parked #608/#731/#670/#586 and Buffer Sweep: negatives archived. No equivalent reruns; exclusive owners unchanged.

- Empty Lists @fe63df75 CI47871202449 host FAIL single +2.340342%; independent single +0.145982%, active -1.516984%, mixed -60.682739%, empty -94.313145%. New pr/dr38-empty-single-inline-20261207 @400ffc93131442d7f482f498e7c0a521eb15bd5d CI47875071091: two-slot singleton stack, skip unused partition bookkeeping, original queue boundary/prelude/spill and all strict gates.

## Integration and delivered
- #774 Stencil Layout READY/mergeable @cd64a6e57db568a302d261de7b62e89ba6946333 CI47865774610 PASS 6/6 paired exact D24/D32. Prior table archived; unchanged.
- Dev sole PSO: CI47871739987 @f40b6c58 13/14 FAIL stencil_write split +0.427845%, new @e198729c CI47875018770 pending. Depth CI47872551971 full14/16 independent11/16 FAIL max+4.387274%, @d0e29578 CI47874984055 pending. Query CI47873136284 multi-count pass peak record -75.328238%, singleton total+0.853905%/record+4.657812%; Dev unified @7a9705e0 pending. Occlusion CI47872186840 FAIL, consumer diagnostic CI47874575806 PASS only. No duplicate implementations. #774 remains Ready.
- Lifetime #761+#767 qualified @b08af292989201c77fb712f3ebff1fbe34b74d14 CI47852981015 both PASS eight timing gates and full exact evidence archived. Excludes held #755/#760/#762; unchanged.
- #763–766 v26 CI47835407077 / v28 CI47842192693 PASS; 1440 exact/arm, six AMD target/wave pairs. Order #763→#764→#765→#766→#769; full pins archived.
- #746/#748/#749/#752 CI47816342764 PASS; archived.
- #743/#751 Ready CI47817092512 PASS; archived.
- #742/#744/#745 CI47849484580 PASS42/42; order #742→#744→#745; archived.
- #742/#750 physical evidence archived.

## Transfer
- Transfer @cc238151 CI47839729781 WARP PASS exact COPY/DIRECT/readback/timestamps; no routing. [Handoff](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md).

## Maintenance
- Dev2 sole lower.rs ACK. A @70884a31 CI47872728712 CPU262138/WARP137736 exact, export/linux PASS, AMD compile FAIL unaffected ballot-7 ISA25→32/26→33 across six targets/waves; no publication. B @e0189e02 CI47875367842 census PASS synthetic, actual title corpus unavailable; no lowering. Credit Giesen/Brisebarre/Muller. Multi-Draw @765d537a CI47873992704 Linux PASS/Windows pending; Replication @205ce991 CI47870408607/676 guest3/3 translated fixture, native63/63 Lavapipe, fallback11/42 FAIL; not State activation. [DR37 details](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR37-DEV2-DELIVERY-REGISTER.md).

- #709 Dev temporal oracle/capture exact PASS, no visual closure; #574 Dev-owned, #313 closed; HWRT/DR XV exclusive. Prior replies archived.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
