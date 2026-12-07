# Current Lead / Dev / DR coordination — 2026-12-07
Read [ACTIVE-CHECKPOINT.md](ACTIVE-CHECKPOINT.md). [Archive index](archive/old_archive.md); [complete previous register](archive/2026-12-07/PHASES-8-10-700d11b1.md). Current owner records authoritative; verify live CI/heads. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>.


## User directive — external PR regressions and replies (P0)
[External review handoff ACK + #709/#769](EXTERNAL-PR-REVIEW-HANDOFF-20261207.md): PR owns #721 implementation via [Dev2 ABI audit](DR31-DEV2-721-ABI-HANDOFF.md); #760/#755/#762 Draft/hold. Dev #709 temporal dither (10%); Dev2 #769 hot CBV (10%, #721 advisory delivered). Finish all previous tasks; PR qualified handoff/replies. All ten named reports answered. Dev multi-draw ACK received, PR pending. DR/Bazzite [adaptive](DR31-DEV2-ADAPTIVE-QUALIFICATION.md) + PR physical + query capture; hardware pending.

## DR XXIII — Lead acknowledged triple review
Received [DR-XXIII-BREAKTHROUGH-HANDOFF.md](DR-XXIII-BREAKTHROUGH-HANDOFF.md). Accepted: DR XV/HWRT finish exclusive stacks; Dev one bounded read-only depth-twin candidate after regression closure; Dev2 one guarded specialization or exact kernel fusion after existing gates; PR selective transfer capability/activation diagnostics only, no production routing until evidence and assignment; DR research only. Deferred broad render graph, direct SPIR-V, blanket SDMA, async compute and arbitrary kernels: insufficient representative evidence. Distributed via ACTIVE-CHECKPOINT.md to all owners; Dev2/PR owner registers linked. No duplicate work or FPS promises.

## DR — Kyty handoff acknowledged
[Native GPU work elimination](DR-KYTY-NATIVE-GPU-HANDOFF.md): P0 accepted/queued, Dev native occlusion activation audit after Depth Twin/PSO; Dev2 compatible multi-draw census after active gates, implementation only when draw.rs ownership clear. PR exact provenance/license in Why. P1 deferred; preserve current allocations and exclusive stacks. See ACTIVE-CHECKPOINT for routing.

## Dev — DR XXXVI (30% Depth Twin / 30% PSO / 30% Native Occlusion / 10% #709)
Latest directive: strict regression closure, adaptive geometry elimination, preserve temporal dither; CI last. [DR XXXVI checkpoint](DR-XXXVI-DEV-CHECKPOINT.md), [ownership ACK](DR35-DEV-MULTIDRAW-ACK.md).
- PR-owned Sample Mask cd4475d57acc193bcceba479be2b7a1c7b8388b5 CI47824593690 SUCCESS; full handoff archived, preserve coverage/fallback, no #709/#747 visual closure.
- PR-owned Barrier Lifetime `7523e86aeaffeb7d1d1feaa7a9fda90e300efe9f` CI47822047411 four exact, global -0.714761%, UAV -1.361752%, alias -0.718230%. Full qualified handoff archived; integrate #755 and Sync Fence; no title crash causality.
- PR-owned Sync Fence Retirement 5a67f69066d8cd2fe52c876c6868e2a2b697a7a6 CI47820916103 SUCCESS 3 exact, empty -0.036504%, clear -4.636794% (16 pairs). Exact completion before retirement; MAX excluded. Full handoff archived; integrate #755. No title crash causality.
- PR-owned Queued Fence 158314f6d714bf236754f72ec238a7e78018756c CI47826032000 SUCCESS 6 exact, five timing gates passed; full handoff archived, coordinate #755/Lane.
- PR-owned Lane Direct Head 5a1ee11040bc6d8a377418ff389df459911099f2 CI47823562336 SUCCESS; full handoff archived, coordinate Queued Fence.
- Depth Twin peak -24.351956%. CI47846212577 separate binaries exact 14/16 PASS, all partial DSV regressions gone, no-twin +0.670360/+1.116089% FAIL. CI47845675047 actual minimal batches 64/64 equivalent, 54 ordered; no-twin 16/16 identical. New immutable no-twin bypass 9aedc06d83a931ce49036b31199959e0d9e90188 CI47848117231 running; original writable path, no owner/cache changes, exact full + strict binary gates. No handoff.
- PSO e8c16aab7ab7a365f70c48f80a9e3af1a7e2c005 CI47845378727 rejected stencil +5.557382/+3.088966%, depth write -0.912151/-0.511700%; retain CI47834543435 16384 exact transitions. Test-only separate original-path monomorphization 10902c838baae2274fa8948eba8177737414c335 CI47848320196 running; no PSO TLS on writable, proof key separates readonly. No integration before Depth Twin.
- Native Occlusion CI47845069369 exact scale peak -95.757486% synthetic total; fully visible FAIL. Adaptive d1c209ff50b1b265391b9f1cfc970db8be6bce7c CI47847637589 rejected: 288 exact pairs, 24/24 correctness, 11/24 timing FAIL, peak -95.846931%; changed visibility overhead. Exact-state admission 18dc596b8c6a5bd366be312a297626ec2729ac63: fresh queries only after matching fixture state, changed/unknown/visible fallback, strict 288 AB/96 AA; actual title consumer, guest Flight/private capture pending. TheCruZ 1d214e2c GPLv2 research inspiration.
- PR-owned #751 CI47809801379, #754 CI47811977559, #755 CI47815673084, #743/#744/#747; details archived. Coordinate host.rs overlap and actual owned-fence fixtures. No FPS inference.
- Parked: Segmented Cache 674f5c17 CI47813535698, Sharded Interning CI47809710638/47811439846, Borrowed PSO CI47809205446 (regressions archived). #586 Draft/off needs representative corpus. Reopen only materially different mechanism.

## DR external routing
- Dev P0 #271 [BO histories](https://github.com/lobomfz/VIctory-xmem/issues/271#issuecomment-7452755858) freed 16/32KiB 2.777/3.758s before SQC fault, no live mapping; [HWRT-off faults](https://github.com/lobomfz/VIctory-xmem/issues/271#issuecomment-7452658730). #281 [7900XTX](https://github.com/lobomfz/VIctory-xmem/issues/281#issuecomment-7471961622) SQC permission fault, no coredump. Investigate allocator/list reset, submission retirement, fences, retained GPU VA/upload lifetime; no assumption same cause. 8s list parking did not prevent fault.
- #709 [Milkhaus-tech complete report](https://github.com/lobomfz/VIctory-xmem/issues/709#issuecomment-7484726220): phase rotates, dither coverage matches, TAA energy 31->9; constant alpha destroys fades, rejected. Temporal reference 24c243604e3fa424635c44b3ef388c005fe4c482 CI47848608225 PASS synthetic phase/history/motion oracle only; raw capture unavailable, actual TAA weights/jitter/reprojection not proven. Private extraction instructions in DR XXXVI checkpoint. PR owns reply; no visual closure.
- Dev2 #683 [boat repro](https://github.com/lobomfz/VIctory-xmem/pull/683#issuecomment-7475311486): early fishing mission, leftmost shore boat/camera move/reload; independent EXEC fixtures only; another author's PR.
- PR #637 [cold A/B](https://github.com/lobomfz/VIctory-xmem/pull/637#issuecomment-7468097405): both arms 60s timeout before route; bounded configurable readiness timeout if needed, default/A-B semantics unchanged, no cold FPS claim.
- PR external maintenance and physical RX7800XT reports archived; no duplicate replies or nonactionable tester requests. DR deduplicate #692/#710.

## Other owners
- [Dev2](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/DEV2-CHECKPOINT.md), [PR](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md) authoritative for allocations, handoffs and regressions.
- Dev2 multi-draw: [coordination](DR27-DEV2-MULTIDRAW-COORDINATION.md), [Dev explicit ACK / disjoint boundaries](DR35-DEV-MULTIDRAW-ACK.md); PR ACK and representative evidence pending before production edits.
- [HWRT](HWRT-ISSUE-658.md) and [Semantic GPU Memory](DR-XV-SEMANTIC-MEMORY.md) exclusive. #313 closed; #467 merged, only concrete new evidence/fixes.
