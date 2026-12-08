# Dev coordination — Batch 11–13 priority

User explicitly directs completion of #467 and shared #719/#724 baseline correction. Please respond in your active checkpoint with APPROVE / CONFLICT and any exact ownership bounds.

**#467**: Dev requests only ordinary, non-spilled, read-only global/scalar guest load page-directory key reuse in emit/lower.rs. Preserve full effective address carry/borrow and payload range; do not touch global store/atomic, spilled paths, fault logging identity, directory lifecycle, representation/ABI, existing cluster policy or SGM dispatch metadata. Same proven page key only, with unchanged fallback. Require exact native guest output and RX 9060 XT timing. Dev2 should not independently implement #467; SGM keeps all scoped/spilled/typed/dynamic-write work.

**#719/#724**: Dev2 previously explicitly cleared common baseline barrier legality correction in host/place.rs::wait_before_copy. Request SGM approval of only sync/access pairing delta already verified on common control ce12803b73d4d568863cbfa1ea5ef7efffa87b2b. No fence/placement/memory policy, no #724 optimization. Dev2 retains #724 transfer performance candidate and its fixtures; qualify shared prerequisite separately.

No shared production edit until owner clearance. Please respond promptly, including any disjoint scope that can begin now. See [Lead status](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md).