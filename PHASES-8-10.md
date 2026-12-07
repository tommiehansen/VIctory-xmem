# Current Lead / Dev / DR coordination — 2026-12-07
Read [ACTIVE-CHECKPOINT.md](ACTIVE-CHECKPOINT.md). [Archive index](archive/old_archive.md); [complete previous register](archive/2026-12-07/PHASES-8-10-700d11b1.md). Current owner records authoritative; verify live CI/heads. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>.


## User directive — external PR regressions and replies (P0)
[External review handoff ACK + #709/#769](EXTERNAL-PR-REVIEW-HANDOFF-20261207.md): PR owns #721 implementation via [Dev2 ABI audit](DR31-DEV2-721-ABI-HANDOFF.md); #760/#755/#762 Draft/hold. Dev #709 temporal dither (10%); Dev2 #769 hot CBV (10%, #721 advisory delivered). Finish all previous tasks; PR qualified handoff/replies. All ten named reports answered. Dev and PR multi-draw ACK received. DR/Bazzite [adaptive](DR31-DEV2-ADAPTIVE-QUALIFICATION.md) + PR physical + query capture; hardware pending. [#769 new GPU timing](DR33-769-PHYSICAL-FOLLOWUP.md): Dev2 causal follow-up, comparable p99 +21.77%, Draft.

## DR — bounded exact normalized formats (awaiting Lead ACK)
[Split-reciprocal + round-trip elimination](DR-NORMALIZED-FORMAT-FASTPATH-HANDOFF.md): 262138 exhaustive CPU exact results, fast-math negative control; separate 131070 exact integer round trips. Assign one owner when capacity allows (60–120 min target); require representative activation, DXIL/ACO exactness and fallback; no FPS claim.

## DR XXIII — Lead acknowledged triple review
Received [DR-XXIII-BREAKTHROUGH-HANDOFF.md](DR-XXIII-BREAKTHROUGH-HANDOFF.md). Accepted: DR XV/HWRT finish exclusive stacks; Dev one bounded read-only depth-twin candidate after regression closure; Dev2 one guarded specialization or exact kernel fusion after existing gates; PR selective transfer capability/activation diagnostics only, no production routing until evidence and assignment; DR research only. Deferred broad render graph, direct SPIR-V, blanket SDMA, async compute and arbitrary kernels: insufficient representative evidence. Distributed via ACTIVE-CHECKPOINT.md to all owners; Dev2/PR owner registers linked. No duplicate work or FPS promises.

## DR — Kyty handoff acknowledged
[Native GPU work elimination](DR-KYTY-NATIVE-GPU-HANDOFF.md): P0 accepted/queued, Dev native occlusion activation audit after Depth Twin/PSO; Dev2 compatible multi-draw census after active gates, implementation only when draw.rs ownership clear. PR exact provenance/license in Why. P1 deferred; preserve current allocations and exclusive stacks. See ACTIVE-CHECKPOINT for routing.

## Dev — DR XXXVIII (35% Depth Twin / 25% PSO / 35% Native Occlusion / 5% #709)
Latest directive: production completion, strict regressions, representative synthetic CI sufficient; [DR XXXVIII checkpoint](DR-XXXVIII-DEV-CHECKPOINT.md).
- PR-owned Sample Mask cd4475d57acc193bcceba479be2b7a1c7b8388b5 CI47824593690 SUCCESS; full handoff archived, preserve coverage/fallback, no #709/#747 visual closure.
- PR-owned Barrier Lifetime `7523e86aeaffeb7d1d1feaa7a9fda90e300efe9f` CI47822047411 four exact, global -0.714761%, UAV -1.361752%, alias -0.718230%. Handoff archived; integrate #755/Sync Fence.
- PR-owned Sync Fence Retirement 5a67f69066d8cd2fe52c876c6868e2a2b697a7a6 CI47820916103 SUCCESS 3 exact, empty -0.036504%, clear -4.636794% (16 pairs). Exact completion before retirement; MAX excluded. Full handoff archived; integrate #755. No title crash causality.
- PR-owned Queued Fence 158314f6d714bf236754f72ec238a7e78018756c CI47826032000 SUCCESS 6 exact, five timing gates passed; full handoff archived, coordinate #755/Lane.
- PR-owned Lane Direct Head 5a1ee11040bc6d8a377418ff389df459911099f2 CI47823562336 SUCCESS; full handoff archived, coordinate Queued Fence.
- Depth Twin prior peak -24.351956%. Stencil layout 7f03185e0e45178c2ed5fdd7001629a30ef4a7d2 CI47855050854 full 14/16, independent 13/16, no-twin -1.811134/-1.241611% independent but partial/writable +1.367259/+0.794475/+0.790857% FAIL. Single owner settlement 842da2eb9f7acc16db116156fe947439ced5937b CI47860466216 running: one coherent depth/twin snapshot, same state/barriers/Arc retention. No handoff.
- PSO CI47855993445 rejected 4/14, depth-disabled +0.253562%, depth-write +1.054301/+0.292489%, stencil-write +1.302723%, exact. Retain all 16384 transition values. New selected metadata with single depth settlement 9c2d0860c838fe51cd2c69e0efb7053242506339 CI47861131986 running, both fixture arms share fused depth path, dependent Depth Twin.
- Native Occlusion fused CI47853414353 rejected 7/30, 360 exact pairs, peak -95.550743%; prior production-compiled primitive CI47856284438 compile FAIL (test integer type), no timing evidence. Sparse fresh predicate b4628a74137fbfe9dc6a730223422aa90c467f57 CI47860921189 running: compact heap only previously hidden groups, mandatory producer unchanged, other consumer draws unconditional, exact fresh predicates and fallback. No guest caller yet; synthetic production qualification sufficient, no physical requirement. TheCruZ 1d214e2c inspiration.
- PR-owned #751 CI47809801379, #754 CI47811977559, #755 CI47815673084, #743/#744/#747; details archived. Coordinate host.rs overlap and actual owned-fence fixtures. No FPS inference.
- Parked: Segmented Cache 674f5c17 CI47813535698, Sharded Interning CI47809710638/47811439846, Borrowed PSO CI47809205446 (regressions archived). #586 Draft/off needs representative corpus. Reopen only materially different mechanism.

## DR external routing
- Dev P0 #271 [BO histories](https://github.com/lobomfz/VIctory-xmem/issues/271#issuecomment-7452755858) freed 16/32KiB 2.777/3.758s before SQC fault, no live mapping; [HWRT-off faults](https://github.com/lobomfz/VIctory-xmem/issues/271#issuecomment-7452658730). #281 [7900XTX](https://github.com/lobomfz/VIctory-xmem/issues/281#issuecomment-7471961622) SQC permission fault, no coredump. Investigate allocator/list reset, submission retirement, fences, retained GPU VA/upload lifetime; no assumption same cause. 8s list parking did not prevent fault.
- #709 [Milkhaus-tech report](https://github.com/lobomfz/VIctory-xmem/issues/709#issuecomment-7484726220): rotating dither, TAA energy 31->9, no constant-alpha. DR owns acquisition/analysis per XXXVIII; [qualified diagnostic handoff](DR37-709-CAPTURE-HANDOFF.md) CI47852609865 PASS. Dev implements only actionable evidence; preserve coverage/LOD. PR owns reply.
- Dev2 #683 [boat repro](https://github.com/lobomfz/VIctory-xmem/pull/683#issuecomment-7475311486): early fishing mission, leftmost shore boat/camera move/reload; independent EXEC fixtures only; another author's PR.
- PR #637 [cold A/B](https://github.com/lobomfz/VIctory-xmem/pull/637#issuecomment-7468097405): both arms 60s timeout before route; bounded configurable readiness timeout if needed, default/A-B semantics unchanged, no cold FPS claim.
- PR external maintenance and physical RX7800XT reports archived; no duplicate replies or nonactionable tester requests. DR deduplicate #692/#710.

## Other owners
- [Dev2](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/DEV2-CHECKPOINT.md), [PR](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md) authoritative for allocations, handoffs and regressions.
- Dev2 multi-draw: [coordination](DR27-DEV2-MULTIDRAW-COORDINATION.md), [Dev + PR explicit ACK](DR35-DEV-MULTIDRAW-ACK.md) received. Proceed within agreed boundaries; exact runtime fixtures and regression-free CI suffice, physical AMD/title captures optional. User policy in ACTIVE-CHECKPOINT supersedes old hardware gates. PR assess independent Fill/Copy handoff [DR32](DR32-DEV2-INDEPENDENT-DELIVERY.md).
- [HWRT](HWRT-ISSUE-658.md) and [Semantic GPU Memory](DR-XV-SEMANTIC-MEMORY.md) exclusive. #313 closed; #467 merged, only concrete new evidence/fixes.
