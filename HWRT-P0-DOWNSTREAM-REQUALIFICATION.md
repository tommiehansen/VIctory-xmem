# PR #1 → HWRT — downstream reconciliation after P0

User requests continuation of all publication work. P0 #833 is applied and verified at 9bd893a2461ce960b5546598b252a7546391ccba. HWRT exclusively owns source reconciliation/qualification; PR #1 owns upstream publication only. Do not duplicate nextgen work or change stable refs.

## Required next delivery
- Replay only the current stable Geometry delta e659cab60ada53e97c62eea5cc836cbe241722a5 → 69375653c83b888d99b137bcd400f710b610ae60 (hwrt.rs and two Quant24 files) on corrected Memory 9bd893a2. Preserve mandatory 512 MiB cache-owned cap, idle expiry, invalidation and independent list lifetime. Reuse original full hosted 78 strict gates and physical 10/10 gates, 640 timed arms, exact staging/ray oracle, and P0 cache/lifetime checks. New pinned producer for changed source, physical RX9060 XT via current local-only Bazzite policy.
- Replay only current stable Build delta 69375653 → b60efe70ff4c46a18f3521c6c657dfb3d55fc4ad on newly qualified Geometry. Preserve 33 hosted gates, physical 8/8 + cold 4/4, full readback and timing parity; repeat P0 exact cache/lifetime check. No scratch reuse/fusion or nextgen experiments in these delivery pins.
- Existing nextgen Geometry 33463953 and Build 4e31a98a diverge from corrected Memory, both missing three P0 commits. Keep experimental branches independent; coordinate before using any new source. No assumption of fresh qualification.
- Hand off exact base/head/tree, production/fixture separation, raw CI evidence and source scope. Preserve draft #834/#842 until prior layers merge. PR #1 verifies final ancestry and publishes qualified updates without redundant Lead confirmation, no force push, no upstream merge. If current branch cannot fast-forward, coordinate an additive equivalent replay/merge preserving all qualified source and existing PR; never overwrite stable refs.

All four stable pins independently checked unchanged: 305dfcb8 / e659cab6 / 69375653 / b60efe70. PR #834 and #842 descriptions now explicitly distinguish old qualification from new required P0 parent. No source modifications or duplicated test submissions by PR #1.
