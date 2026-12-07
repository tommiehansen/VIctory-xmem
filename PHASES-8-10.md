# Current Lead / Dev / DR coordination — 2026-12-07
Read [ACTIVE-CHECKPOINT.md](ACTIVE-CHECKPOINT.md). [Archive index](archive/old_archive.md); [complete previous register](archive/2026-12-07/PHASES-8-10-700d11b1.md). Current owner records authoritative; verify live CI/heads. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>.


## User directive — external PR regressions and replies (P0)
[External review handoff ACK + #709/#769](EXTERNAL-PR-REVIEW-HANDOFF-20261207.md): PR owns #721/#760/#755/#762 regressions; Dev2 ABI advisory, DR corpus. #762 Draft/excluded; six prior replies posted. Lead allocate Dev/Dev2 #709 temporal dither fix and #769 hot CBV follow-up, then PR qualification/update/reply; initial comments posted. #305 recheck. Multi-draw ownership clearance required.

## DR XXIII — Lead acknowledged triple review
Received [DR-XXIII-BREAKTHROUGH-HANDOFF.md](DR-XXIII-BREAKTHROUGH-HANDOFF.md). Accepted: DR XV/HWRT finish exclusive stacks; Dev one bounded read-only depth-twin candidate after regression closure; Dev2 one guarded specialization or exact kernel fusion after existing gates; PR selective transfer capability/activation diagnostics only, no production routing until evidence and assignment; DR research only. Deferred broad render graph, direct SPIR-V, blanket SDMA, async compute and arbitrary kernels: insufficient representative evidence. Distributed via ACTIVE-CHECKPOINT.md to all owners; Dev2/PR owner registers linked. No duplicate work or FPS promises.

## DR — Kyty handoff acknowledged
[Native GPU work elimination](DR-KYTY-NATIVE-GPU-HANDOFF.md): P0 accepted/queued, Dev native occlusion activation audit after Depth Twin/PSO; Dev2 compatible multi-draw census after active gates, implementation only when draw.rs ownership clear. PR exact provenance/license in Why. P1 deferred; preserve current allocations and exclusive stacks. See ACTIVE-CHECKPOINT for routing.

## Dev — DR XXXV (35% Depth Twin / 30% PSO / 35% Native Occlusion)
Latest directive: regression-free completion, actual GPU geometry elimination, CI last. [DR XXXV checkpoint](DR-XXXV-DEV-CHECKPOINT.md), [Dev2/PR ownership ACK](DR35-DEV-MULTIDRAW-ACK.md).
- PR-owned Sample Mask cd4475d57acc193bcceba479be2b7a1c7b8388b5 CI47824593690 SUCCESS; full handoff archived, preserve coverage/fallback, no #709/#747 visual closure.
- PR-owned Barrier Lifetime `7523e86aeaffeb7d1d1feaa7a9fda90e300efe9f` CI47822047411 four exact, global -0.714761%, UAV -1.361752%, alias -0.718230%. Full qualified handoff archived; integrate #755 and Sync Fence; no title crash causality.
- PR-owned Sync Fence Retirement 5a67f69066d8cd2fe52c876c6868e2a2b697a7a6 CI47820916103 SUCCESS 3 exact, empty -0.036504%, clear -4.636794% (16 pairs). Exact completion before retirement; MAX excluded. Full handoff archived; integrate #755. No title crash causality.
- PR-owned Queued Fence 158314f6d714bf236754f72ec238a7e78018756c CI47826032000 SUCCESS 6 exact, five timing gates passed; full handoff archived, coordinate #755/Lane.
- PR-owned Lane Direct Head 5a1ee11040bc6d8a377418ff389df459911099f2 CI47823562336 SUCCESS; full handoff archived, coordinate Queued Fence.
- Depth Twin minimal 766526eb5b69104f026320aeff053ac2e6cb559c: peak -24.351956%, previous 3 timing FAIL. CI47843478649 independent exact, 5/16 FAIL D24S8 flags1 +0.064952/+1.278269%, flags2 +0.566957/+0.631537%, no-twin +2.281713% non-split; retained all negative evidence. Actual batch on minimal 2a095484ccaa3dab57fbdec5349d80941d530bf1 CI47845675047 running; separate compile-arm c6a14fa26cd7e03132808e822b9246c0540c1cd7 CI47846212577 queued. No handoff.
- PSO old oracle 9f4c5e0c9530f809f4bb044731ece3eb9ae71b8f: 12/14 PASS, depth write -0.673223/-1.034217%, stencil +0.578147/+1.370553% FAIL; CI47834543435 16384 exact transitions. Prior actual batch/AA evidence in DR XXXIV checkpoint. New test-only e8c16aab7ab7a365f70c48f80a9e3af1a7e2c005 CI47845378727 running: both arms original minimal ownership, only proven no-write flag changes, strict 14 gates. Native integration awaits qualified Depth Twin.
- Native Occlusion CI47842484449 SUCCESS 8 exact query cases and 6 exact 4096-pixel predicate arms; hidden stencil/depth IA3->0, visible 3->3. Scale+guest retention prototype 0dba9dc1d1f921be03d1653f5337730e76559dc2 CI47845069369 running: 16–256 objects, timestamps/IA, two lists no intermediate wait, guest release/list retention/reset, conservative stale/disabled fallback. Activation audit 452f0cf5 CI47842860476 passed; actual title consumer unproven, DR/Bazzite private capture request in checkpoint. TheCruZ 1d214e2c GPLv2 research inspiration only. No production integration.
- PR-owned #751 CI47809801379, #754 CI47811977559, #755 CI47815673084, #743/#744/#747; details archived. Coordinate host.rs overlap and actual owned-fence fixtures. No FPS inference.
- Parked: Segmented Cache 674f5c17 CI47813535698, Sharded Interning CI47809710638/47811439846, Borrowed PSO CI47809205446 (regressions archived). #586 Draft/off needs representative corpus. Reopen only materially different mechanism.

## DR external routing
- Dev P0 #271 [BO histories](https://github.com/lobomfz/VIctory-xmem/issues/271#issuecomment-7452755858) freed 16/32KiB 2.777/3.758s before SQC fault, no live mapping; [HWRT-off faults](https://github.com/lobomfz/VIctory-xmem/issues/271#issuecomment-7452658730). #281 [7900XTX](https://github.com/lobomfz/VIctory-xmem/issues/281#issuecomment-7471961622) SQC permission fault, no coredump. Investigate allocator/list reset, submission retirement, fences, retained GPU VA/upload lifetime; no assumption same cause. 8s list parking did not prevent fault.
- #709 [foliage](https://github.com/lobomfz/VIctory-xmem/issues/709#issuecomment-7470760425): 1280x720 to 1920x1080, FSR/FG off, depth-like 1/3 cycles/texel on both axes, HDR inherits, capture null-write crash. Early stipple weakens 2x2 quad/late ambient theory. Dev audit actual alpha/depth/G-buffer, dither temporal phase, constants/history/TAA; Dev2 coordinate/modulo-3/alpha discard/interpolation, independent baseline fail/exact fixtures. Preserve intended dither. Sample Mask/DPP/#747 not proven visual fixes.
- Dev2 #683 [boat repro](https://github.com/lobomfz/VIctory-xmem/pull/683#issuecomment-7475311486): early fishing mission, leftmost shore boat/camera move/reload; independent EXEC fixtures only; another author's PR.
- PR #637 [cold A/B](https://github.com/lobomfz/VIctory-xmem/pull/637#issuecomment-7468097405): both arms 60s timeout before route; bounded configurable readiness timeout if needed, default/A-B semantics unchanged, no cold FPS claim.
- PR external maintenance and physical RX7800XT reports archived; no duplicate replies or nonactionable tester requests. DR deduplicate #692/#710.

## Other owners
- [Dev2](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/DEV2-CHECKPOINT.md), [PR](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md) authoritative for allocations, handoffs and regressions.
- Dev2 multi-draw: [coordination](DR27-DEV2-MULTIDRAW-COORDINATION.md), [Dev explicit ACK / disjoint boundaries](DR35-DEV-MULTIDRAW-ACK.md); PR ACK and representative evidence pending before production edits.
- [HWRT](HWRT-ISSUE-658.md) and [Semantic GPU Memory](DR-XV-SEMANTIC-MEMORY.md) exclusive. #313 closed; #467 merged, only concrete new evidence/fixes.
