# PR — DR XXI current delivery and qualification (2026-12-07)
Read [global compact context policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Historical evidence: [old_archive.md](archive/old_archive.md). Re-read live SHA before writes, replace superseded rows, archive old evidence verbatim, active registers <=8 KiB. 20% delivery / 40% integration / 30% regression / 10% transfer. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. No waivers or hardware-only blockers.

#760–769 published; #762 Draft/hold, #769 Ready/mergeable. No upstream merges.
- #762 Draft/hold 960b3559: Delacor physical 1% lows -17.52%, Submit CPU +3.79%; PR body updated/reply7484873400. [Handoff](PR762-REGRESSION-HANDOFF.md). pr/dr27-lane-causal-20261207 @f45cde44bade8e8aadf988e1d3a288c7e0af37c7 CI47840619372 PASS: 16 pairs each ready/folded, job p99 -91.07/-79.60%, producer p99 -79.74/-65.44%; A/A varies, no physical causality proven. Delacor fork search found no matching public adaptation branch. Lifetime/v29 holds.
- #767 Queued Fence Ready 3d0007a80bf0f721d24cb3d8c9f38b2ca2b87e6d, exact six blobs pin 158314f6d714bf236754f72ec238a7e78018756c CI47826032000 both jobs SUCCESS, six exact, five gates -48.8436/-16.7354/-4.4629/-47.3371/-23.9187%. Coordinate #755/#760/#762. Real owned fences in fixtures.
- #761 Barrier Lifetime Ready/mergeable c557250f, pin 7523e86a CI47822047411, 4 exact, global/UAV/alias -0.7148/-1.3618/-0.7182%. Full pins archived.
- #760 Sync Fence Ready/mergeable 3ab6c32e, pin 5a67f690 CI47820916103, 3 exact, empty/clear -0.0365/-4.6368%, baseline premature retirement CI47811284298. Full pins archived.

Kyty P0 queued: [source/qualification handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-KYTY-NATIVE-GPU-HANDOFF.md). Credit exact reference commits/authors in Why; verify license, distinguish inspiration/reuse, no imported FPS.

## Immediate delivery
- #769 Scalar CBV Ready/mergeable c741a00220bdf09548b0feee7d3427ba16fe89b8, production a14bf1e4ea3fac21b4a21a24b3623e2f7b2603c1, tests 8682332d08bc7c2b3030a9f726585e74a88fd715; CI47832040511 48/48 AMD, 2160 WARP; CI47834282577 wrap PASS. Cache v27. [All evidence](archive/2026-12-07/DR27-DEV2-SCALAR-CBV-HANDOFF.md).
- Dev2 Kyty multi-draw: requesting coordination with PR/Dev before draw.rs/list.rs edits; census only, no overlapping production work yet.
- #768 Sample Mask Ready/mergeable 5500afb2696a4eea6ed443c17551728f28d04f69, 12 exact production blobs pin cd4475d57acc193bcceba479be2b7a1c7b8388b5 CI47824593690 SUCCESS 13 exact, unmasked/effective-all -1.161911/-0.708693%, 16 pairs each. Preserve fallback and budget. Combined #768 + v28 + lifetime v29 @99336124722493d8f3924642fc15085597b4734a on pr/dr27-sample-mask-integration-20261207; CI47838955416 FAIL effective-all +0.265298%, exact coverage passed. DR28 pr/dr28-sample-mask-hotpath-20261207 @2fc534ec05f07330fc49d79b76e19eb61813c0ae caches immutable light-probe presence, retains legacy control, exact variant metadata oracle; strict coverage CI47841887003 running. #742/#744/#745 draw review outstanding.
- #753 Ready/mergeable; prior evidence archived.
- #754 Ready/mergeable CI47811977559; prior evidence archived.
- #747 Ready/mergeable CI47820134511; external report and exact evidence archived.
- #757 Ready/mergeable CI47817880858; timeout evidence archived.

- #755 Ready/mergeable CI47815673084; six exact paired gates, prior evidence archived.

## Regression closure
- #608 Draft/off 1ce55c1; event CI47802130847, scan-only CI47804717775, stats-only CI47812901822 rejected, latest seven positive upload gates worst +4.481%, stats -8.776/-5.734/-3.501%. Source-identical upload path; cause not proven. Fundamentally new approach only; no competing DR XV ownership.
- #731 Draft facb756 CI47802640910 exact but direct epoch +0.0917%, eager +0.508%; copied warm/mixed -91.09/-84.96%, mutation -1.52%, UAV -1.06%; actual 118 title samples zero reuse, census 8538ed30. No causal inference or unchanged rerun.
- #670 Draft/off 276f340 rejected negative title/no final ISA advantage; original rendering. #586 Dev-owned Draft/off. A1 CI47739225832 max +1.015%; A2/#469 CI47733626873 fallback +0.311%, mixed +0.260%, optimized -4.522%, cold -0.538%; A3 3fa94ed/A6 fed40248 exact but neutral ISA. Material new approach only.
- Empty Lists c3e0f628 CI47805878028 FAIL single +1.0036%. Actual-main causal CI47840040636 PASS exact, 8 ABBA blocks unprofiled -2.53/-0.78/-62.57/-95.01%; single profiled close +17.76%, no proven causality. DR28 pr/dr28-empty-close-20261207 @a814dce60d2ae4eeadd3faafff76dbc17f681919 active Close fast path; original gates plus independent 16-pair strict gate, pending.
- Buffer Sweep ec4a40f3 CI47806208090 exact FAIL four gates +0.0984/+0.7674/+0.7661/+0.0879%. Direct pair source 325bdace workflow9ca5df18 CI47818153611 FAIL dense4096 +1.7015%, alternating4096 +0.3742%, alternating_four4096 +1.0444%, alternating_four16384 +0.5255%. Gains idle/sparse/overlap not sufficient; reject, no unchanged rerun.

## Integration and delivered
- Lifetime #755/#760/#761/#762/#767 combined pr/dr27-lifetime-integration-20261207 @2df62ac5d25b32d42bd513eb32b7bf602f5573ba: all production hunks applied, real owned fence fixtures, exact original resource/fence blobs. CI47838307433 FAIL UAV +0.899091%, alias +0.095000%; separate fence A/B PASS. New pr/dr28-lifetime-barrier-20261207 @c9a5ea499e2bf085ee730f71a3cecf9023275451 removes duplicate buffer classification and owner scans; same-backing alias exact test added; full strict CI47841496979 running. Public heads unchanged.
- #763–766 combined v26 @010f7879a291ec1dc2e3818a8d543deca0a9ace9 CI47835407077 all four PASS per Lead; 4002 WARP exact + identical isolated DXIL/words. #764 includes #763; independent #765/#766; then #769. Combined v28 pr/dr23-cbv-srv-integration-20261207 @a550e3deabbcaf9c5fa700f683c4bcc728713298 adds wide scalar batching, exact scalar/wrap fixtures and CI47837710375 4/5 PASS; canonical only case4 modes0/1 DXIL differ, WARP PASS. Intentional wide scalar overlap: pr/dr28-cbv-overlap-qualification-20261207 @798544e7d6c6e43ba2ec7d75a58e08d710727caa CI47842192693 running; all other byte identities, canonical toggle neutrality and strict six AMD pairs against isolated case4. Public heads unchanged; #763–766/#769 bodies document order and v26 pass.
- #746/#748/#749/#752 combined v25 CI47816342764 PASS; exact evidence archived.
- #743/#751 Ready; combined CI47817092512 PASS, exact root/PSO evidence archived.
- #742 Shadow IA29dca71c CI47801995781, #744 Root Binding919a0a65 CI47789445849, #745 Root Table600b9116 CI47805209275 Ready; shared draw.rs combined qualification outstanding. #719–729/#730/#732 already delivered.
- #742/#750 physical evidence and reply archived; no causal FPS claim.

## Transfer
- pr/dr27-transfer-diagnostics-20261207 @cc238151ce3c7cc292e0a46c5843c7a0461c89f7: pinned VKD3D source audit, trace selected family, exact synthetic COPY/DIRECT upload/readback, GPU timestamps and dependency/fence timing. WARP CI47839729781 PASS; physical AMD/engine and title evidence absent. No routing.

## Maintenance
- Discussion audit all 109 open author PRs 2026-12-07: latest external comments checked against subsequent author replies. All Lead-flagged reports answered. #747 reply7482169674; #452 crosspost7454625490 answered7482808910 linking #658 owner reply7468359118. #756 HWRT owner reconciled/mergeable. #402 parked conflict (prior +1.44/+0.85%, #545 slice merged). Full dependency/source/draft qualification incomplete.
- External maintenance completed; detailed evidence in prior register. #574 Dev-owned, #313 closed development, HWRT/DR XV exclusive. No extra tester requests, upstream merges, force pushes or unsupported FPS claims.

- #758 Ready/mergeable; exact pins and CI47815973792 archived.

- #763 Ready/mergeable CI47819312979; exact prior evidence archived. Foundation for #764.

- #764 Ready/mergeable, CI47824472542, exact prior pins archived; depends #763.
- #765 Ready/mergeable; exact prior evidence archived.
- #766 Ready/mergeable CI47825260275; exact pins and evidence archived.
