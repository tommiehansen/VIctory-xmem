# PR #2 — P0 cutover checkpoint — 2026-12-08

100% migration, 0% new development. Follow DR-LI-UPSTREAM-CUTOVER-P0.md. PR1 in-flight work takes precedence (#732 retained by PR1). HWRT/semantic memory/Dev exclusive. No public promotion without qualification; no force pushes or duplicate PRs.

Live upstream observed b2c61bcc49fdd8c687300132c1274f8cd0d06b9e; one documentation/benchmark commit beyond 732f275c. Read AGENTS.md, session summary and corrections. Refresh main before every integration.

Historic register: 46 shader/descriptor-ABI entries (27 shader,19 descriptor), including #732 PR1. Actual live verified conflicts: #730,#660,#656,#763,#764,#765,#766,#769,#742,#744,#745. #769 remains Draft. PR metadata base a174cc14 is stale versus live main.

PR1 explicit handoff #730/#660/#656 (census job 147069152287). PR2 order: qualify these, then dependency chains #763→764→765→766→769 and #742→744→745, then rest of scoped census. No duplicate runner submissions.

## Active
- #730 original 298c956d05a9131f39e6b2625a2f52a145daae87, original branch prc/dr17-borrow-view. New isolated candidate pr2/cutover-730-b2c61bcc @ d164a6a44425beedef1dd198d8b0de3a009a40d0 directly on b2c61bcc. Seven source hunks migrated, compare confirms exactly one descriptor.rs file (+134/-17) matching original scope. Kept new main put_whole_record atomic publication and existing cpu_ask path, original lifecycle and timing fixture restored. Not compiled/tested. Check fixture's synthetic VA assumptions against upstream Wine behavior before running; preserve complete original lifecycle/ownership gates. No public head change. CI push runs observed: []. Private queue slot not reserved; no manual dispatch.
- #660 original e61fdabe4d2dde49e845274f71c8f39a7e28bb27; #656 original 5917d4af18b73e1954f88cbfebfe6bdb7bbe1348. Three-way review pending. No candidate or CI started in this session.

Next: coordinate runner capacity with PR1, verify test fixture and compile #730, run exact and paired performance gates, then reconcile existing PR with tested tree and non-force CAS only if qualified. No old-base timing claims. Record actual public status.
