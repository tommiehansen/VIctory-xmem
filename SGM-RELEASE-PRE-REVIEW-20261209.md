# SGM publication pre-review — 2026-12-09

**Not yet qualified; not a publication-queue entry.** User requires release urgently. PR #1 sole publication owner; do not start duplicate benchmarks or submit upstream until the new source passes both gates. SGM has prepared a bounded, independently reviewable source; PR may review scope and title in advance.

## Why
The existing canonical dirty ranges are already finalized at submission. Avoid generic scatter/job construction for a single contiguous dirty interval, and reduce offset traffic for homogeneous aligned 64-byte runs. No new memory registry, no unproved write-watch or residency/ABI changes.

## What changes
- Current upstream base `5588a21ee7d8d7c554b0d54ee71bce08df99ce61`.
- Independent comparator `54514c2963ef2e49239240030640c1fea81d45e5`.
- Candidate [e4febb22](https://github.com/tommiehansen/VIctory-xmem/commit/e4febb220b0a31f00daf44d095d46603ba13192f), production delta in host/send.rs; host.rs/shadow.rs/assessor are test instrumentation.
- One tagged immutable plan (Legacy/Direct/Encoded), bounded singleton and homogeneous 64B run encoding, exact default-off and fallback. Existing shadow refresh, canonical GPU ownership, submission fence and lifetime contract preserved. `VICTORY_SGM_RUN_STAGING=1` opt-in.
- Proposed title: `perf(gpu): compact immutable dirty-range upload plans`.

## Synthetic Benchmarks
Previous inline source (not transferable) [48292266156](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48292266156): exact 131072 frames; sparse and burst pack time -62.10/-62.81%; 25/28 observed gate; clean/sparse/burst paired p95 +4.812/+3.818/+3.845%, rejected. No prior failure waived.

New source [exact export and screen](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48295509579) in progress. Both fixed WARP and physical gates prepared; same 131072 scored frames, 16 paired ABBA/BAAB and matched AA, exact output, maximum +3% pooled and paired for every metric, >=10% pack benefit, strict diagnostics retained. Windows and physical timing run independently from the same successful producer, no duplicate compilation. Actual physical GPU/hardware and measured results pending. Host completion is not a GPU timestamp.

## Why this should be merged
Conditional on both new-source gates and PR #1's final ownership/ancestry review: removes redundant allocation and copy-plan setup with original ownership/fallback intact. Not a claim of broad semantic-memory release or game FPS. No upstream submission yet.

[SGM checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dr15-semantic-memory/DR15-ACTIVE-CHECKPOINT.md). Keep this pre-review out of Ready queue until SGM supplies exact successful evidence.
