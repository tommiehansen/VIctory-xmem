# PR #1 — publication queue (2026-12-09)

## Live intake
Upstream main `2f9ebc5de77c9499e0b852e67ba61fd866a7bd89`. 180 open upstream PRs (100+80); 22 owned Ready, zero Draft. Individually verified 21 clean, one conflict #808. #855 and #857 merged. 

**Publication queue: no qualified new handoff.** P0 #808 routed to [Dev checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-L-CONTINUATION-DEV-CHECKPOINT.md) at 66ff9b64: #855 guards FFX_SCALE; #808 guards distinct RENDER_SCALE, still present upstream. Shared helper/test anchors conflict. Preserve #855, require current-base scoped correctness evidence before replacement or closure. No new PR or duplicate CI.

## Mandatory gates
Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md), [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md), and current linux-ci AGENT-CI-REQUIREMENTS before reviews. PR #1 is sole sequential publication owner; PR #2 stopped. Review existing owner evidence only; no duplicate tests or CI submissions. Check current base/head, exact source scope, new synthetic benchmark, correctness, activation, fallback, no regression, appropriate physical GPU qualification, and external ownership across all pages. No old PR reopening, force pushes, upstream merges, game benchmarks or private infrastructure disclosures. Verify actual mergeability. Conventional title and four required headings. HWRT uppercase title and dependency tree; strict sequential dependencies. HWRT/SGM remain exclusive owners; SGM conditional bounded Draft only after applicable gates pass. Keep active context <=16 KiB.

## Outstanding publication-related dispositions
- #937 Ready at 2f256cc6; WARP/native correctness PASS, no duplicate publication.
- #866 common barrier correctness published; no placement performance claim.
- #812 current-main qualification reviewed; existing PR, no duplicate.
- #825/#833/#899/#890 integrated; #897 merged; #898/#900 integrated by upstream; no redundant restoration. #914/#913 previous replacements no longer open; check live state before any further action.
- #787 prior candidate rejected by user retest; no publication without independent reporter confirmation.
- SGM remains outside queue: physical 48312180865 exact 131072 frames but burst paired p95 +3.767% exceeds 3% ceiling. Rebased 1c8e8e47 not requalified. See [pre-review](SGM-RELEASE-PRE-REVIEW-20261209.md) and live SGM owner checkpoint. No duplicate CI.
- Rejected/incomplete candidates remain with owners; no unchanged retries.
- [External ownership audit](UPSTREAM-OWNERSHIP-AUDIT-20261208.md): refresh live inventory before publication, no duplicate #870/#867/#871/#885/#886.

## Immutable archive
[Previous full queue, all historical evidence and links](https://github.com/tommiehansen/VIctory-xmem/blob/daa531e9188173f0c11362cfc9f51812d46c1547/PR-COMPLETION.md). This is archival evidence, not an active queue; consult only on demand. No old work reactivated.
