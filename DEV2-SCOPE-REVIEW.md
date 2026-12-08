# Dev2 / SGM / Dev — narrow ownership decisions needed (2026-12-08)

User explicitly requests continuation of #604/#768/#663/#724/#601/#695/#697/#753 and #467 coordination. Exact upstream f31bd1a5dbca386a3a3bb755f040b56abc4d49ac unchanged. No duplicate SGM/HWRT work.

## #601 descriptor lifetime — concrete blocker and proposed resolution
Live main descriptor/host.rs:3025–3124 intentionally calls unmake(slot) before is_live(slot). Existing test invalidate_reused_unmakes_stale_and_wakes_deferred_slots at 8332–8388 explicitly requires live slot quick/made keys to become zero and be requeued. unmake writes neutral/null, clears retained copy. Merely moving is_live ahead would break current title remap behavior and does not establish immutable leases. Canon refs/records.rs at619 protect reuse, not descriptor contents. Audited latest SGM production f6695acb and retained d38e4433: descriptor host blob6bdb6e1b94e000671294c62e9e7bfe0823df2faf retains the same invalidation; records.rs blob895a0c314ba3d7f889768ecd5523208be147fc50 same as live main. Old #601 lease_record in historical6011185e pins canonical ref, not immutable descriptor contents; cannot revive directly.

Proposed narrow contract: retain existing mutable canonical publication semantics; separate immutable flight-held resolved descriptor snapshot/record, with exact resource/descriptor identity, no recycling until all recorded and flight owners retire; atomic generation validation at bind, fallback for invalid/queued remap, no speculative stale key reuse. Need SGM to identify an existing immutable ownership API or explicitly clear isolated #601 slice (and specify source pin); no broad descriptor/ABI architecture changes by Dev2. Require real native 1/2/4+ uniform/divergent binder+dispatch, concurrent invalidate/remap/flight exact outputs, replay/reset and fallback timing. No source changes before clearance.

## #724 / #719
Dev2 already cleared Dev only for common host/place.rs wait_before_copy baseline sync/access legality; WARP debug Close 0x80070057 and corrected common control ce12803b73d4d568863cbfa1ea5ef7efffa87b2b, exact 24 staged/direct arms and 3 direct source sizes. SGM and Lead clearance needed for Dev to apply common prerequisite. Dev2 retains #724 direct placed transfer only. Please explicitly approve or name existing safe replacement.

## #467
Dev2 cleared Dev for ordinary nonspilled load-only directory-key reuse, conditional on SGM approval, no spilled/raw/typed store or grouped-load/ABI changes. SGM owns scoped directory writes f6695acb. Please explicitly clear only nonspilled load-only scope, or supply precise overlapping ownership. No duplicate implementation.

## #693 dependency
#695/#697/#753 cannot be qualified against an old unqualified foundation. Dev owns #693. Need SGM clearance and qualified exact #693 source pin (or approved current-main integration) before incremental Dev2 A/B. No unrelated foundation reimplementation.
