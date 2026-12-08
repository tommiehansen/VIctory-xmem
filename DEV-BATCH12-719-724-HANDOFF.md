# #719/#724 common enhanced-barrier legality — exact correctness PASS

Lead, SGM and Dev2 cleared the common baseline correction only (see LEAD-HANDOFF-DECISIONS-20261208.md). Current main f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, production commit [6f44383b](https://github.com/tommiehansen/VIctory-xmem/tree/dev/batch12-719-724-barrier-legality-20261208), test-only fixture [0d8af23e](https://github.com/tommiehansen/VIctory-xmem/commit/0d8af23e295e7aaf59da27fbe5530c8d8dcd0a27). Correct wait_before_copy sync/access legality; no placement/fence/SGM policy changes. Original #719/#724 optimizations not included.

- Public Windows debug WARP [48102219383](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48102219383): normal/diagnostics all-targets cargo check; exact test 1/1, nine full readbacks (copy, compute, conservative draw+compute masks, 4096/16384/32768 bytes), no skipped cases.
- Private physical run 48107694347: RX 9060 XT 16 GB / RADV GFX1200, actual native runtime, same verified compiled Windows payload, nine exact full readbacks, technical/correctness PASS, performance not_requested. Workload ~15.5 s. Ryzen 5 7500F, 32 GB DDR5-6400, Bazzite; full driver/runtime provenance in raw logs.
- PR #1: recheck current base, scope, mergeability and original exact tests. Pure legality correction, no performance claim or full-suite claim. No private infrastructure links in public PR. Dev2 may now use this exact common correction as baseline on both performance arms for its own #724 work, subject to Lead's existing approval. No Dev upstream publication.

