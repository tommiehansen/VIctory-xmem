# P0 — Selective porting to new upstream main (#792), 2026-12-08

**LATEST USER DIRECTIVE: Do not integrate old main with new main. Port only the best individual PRs.** This supersedes all previous blanket conflict-resolution and migration instructions, including any previous two-parent reconciliation procedure. Fork PR #15 is closed without merge and must not be reopened or recreated as a broad integration.

## Non-negotiable branch rules

- The live lobomfz/VIctory-xmem main is the sole source of truth. Start every port on a fresh branch at its exact current SHA. Never merge old-main, old fork main, or entire old feature stacks into the new codebase. No ancestry-restoring or two-parent reconciliation merges, even on the fork. Do not modify upstream or fork main to integrate old work.
- Extract only the reviewed, beneficial feature delta of a selected PR, using cherry-pick or scoped reimplementation. Audit all dependencies against current upstream; do not silently bring old infrastructure, tests or unrelated features into a port.
- Use small, independent PRs with a clean, reviewable diff against new main. If an old PR cannot be updated cleanly without importing historical ancestry or force pushing, create a clean replacement only after qualification and close the superseded PR with a link. Do not reopen #15 or #773. No force pushes, upstream merges, or changes to other authors' branches.

## Selection and qualification

- PR-1 and PR-2 rank existing author-owned PRs by measured benefit, relevance to new main, regression risk and integration cost. Prioritize material physical GPU/frame-work savings and robust CPU/ISA improvements. Do not port every old PR merely to eliminate the conflict count.
- Check whether current main already contains equivalent or superior functionality. Archive obsolete, redundant, low-value or rejected work; retain evidence and record disposition. Do not mass-close unrelated PRs without review.
- Preserve original qualified pins and negative evidence. Requalify each selected port against the new main baseline, including exact rendering, activation, ownership and relevant performance gates. Physical CPU/GPU first where applicable; Windows/WARP for Windows-specific qualification. No unmeasured FPS claims or weakened gates.
- Existing old-base CI may finish for archival evidence only. No obsolete-base publication or new tests unrelated to selected ports.

## Development freeze and ownership

100% selective migration and recovery; 0% new feature development until explicit release. Applies to all agents and scheduled tasks. PR-1 owns native-transfer-query, queue-lifetime, pipeline, texture-memory and other; PR-2 owns shader and descriptor-ABI, including #763→#764→#765→#766→#769 and #742→#744→#745. Existing in-flight ownership takes precedence; coordinate overlaps explicitly. HWRT Stack and Semantic GPU Memory remain exclusive owners; Dev #574 remains Dev-owned. HWRT/DRXV must select and independently port only worthwhile scoped changes, not restore whole old stacks. Dev/Dev2 support selected migrations; DR evaluates evidence and the new upstream benchmark suite; CI Bazzite supports selected qualification.

Separate integration branches and checkpoints for each worker. Record selection rationale, original PR/SHA, exact upstream base, new head, diff scope, CI, owner and disposition. Refresh common census SHA before writes. Deduplicate work and coordinate private CI capacity. Report which valuable ports are actually qualified and mergeable, and what remains or is archived. The objective is a small, high-value backlog, not preservation of every historical change. Lead/user explicitly release the freeze.

## Historical references (not migration instructions)

[Issue #792](https://github.com/lobomfz/VIctory-xmem/issues/792) records intentional upstream cutover; old-main 05f0961bc3ed0096441fb01f4dac0217242f298d is archive only. Prior observed upstream 732f275cd49c9050313eb57a9622a4fa906c0879; compare old-main...main was 551 ahead/600 behind, common ancestor 37bb30f96a376d146e3dc5e4cc5c0d8e4c2eee4e. Old fork base 8c4e6633098326b94873f86140974306824b0cce archived at archive/main-before-rdna-cutover-20261208. Prior fork synchronization and obsolete procedures are retained at immutable policy blob 90ae846870c04845690eec32e1a89c14da4e5456, not authorized for further use. Existing census PR-COMPLETION.md and DR51-MERGE-REGISTER-{1,2}.md on tracking/pr-completion are inventories only; select by measured value.
