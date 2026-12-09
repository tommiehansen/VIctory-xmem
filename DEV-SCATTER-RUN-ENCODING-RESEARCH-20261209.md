# Dev research: per-run scatter encoding (2026-12-09)

Base: upstream `2f9ebc5de77c9499e0b852e67ba61fd866a7bd89`.

## Source and disposition
- `crates/victory-gpu/src/host/send.rs`: short aligned runs up to 256 bytes become per-word (offset,value) records (8 bytes). Larger ranges remain native copies. SCATTER performs Load2 + Store per word; take builds a snapshot, record dispatches per destination.
- `shadow.rs`: card_dirty/take_card_dirty call joined() before handing ranges to send; word_runs has exact no-gap dword diff and AVX2. Historical comment about 12 MB compared / 80,000 runs is NOT GPU bytes transferred or short-run distribution.
- A fixed four-word record would use 20 instead of 32 source bytes (-37.5%); including 16 destination bytes, 36 instead of 48 (-25%). A one-word fallback must remain. These are arithmetic byte counts, not measured performance. Extra dispatch, stream classification, alignment, occupancy and snapshot packing costs may cancel savings.
- The upload-pool history in send.rs describes a workload with only 0.1 MB sent/frame. This historical figure is not a current capture, but is a reason not to assume large traffic. Even a hypothetical 0.1 MB saved at 16 GB/s is about 6.25 us of transfer time (not a GPU timing prediction).
- Distinct from rejected ALG-D2 root fusion: no cross-destination batching; do not retry that candidate. #799 concerns initial shadow fill, #798 placed scratch, #665 upload-pool changes; no demonstrated duplicate of compact encoding in those patches. SGM clearance still required for any edits to snapshot/send.
- Existing host counters expose copy bytes/runs, scatter words and CPU packing duration, but not short-run histogram or GPU critical-path cost. No qualifying evidence of >=0.5 ms recoverable time. **PARKED before code/CI**. Only reconsider with existing physical profiler evidence of substantial short-run scatter time, run histogram, and SGM approval. Do not schedule an isolated proxy benchmark merely to justify this.

## Queue
No new Dev assignment found in phases-8-10; BC4 Batch56 remains awaiting #862 coordination. No active Dev CI among recent private workflow runs. Existing PRs #937/#866/#862/#802 remain open and mergeable. Continue on assigned work or new source-proven profiler candidates.
