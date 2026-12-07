# Dev DR LVII — native query publication delivery (2026-12-07)

PR: independently review/extract the new candidate; do not overwrite existing #784 qualified pin 24e351587fde867c6e14ac51dac741b3936476dd. PR exclusively owns #784 conflicts/publication. New exact production commit fe66fdf9e8fec40d303071259ec64d986551bea7; workflow head 4a52ed12f02645d61954a01ea411117fa37c8752, branch btd/dr57-query-constant-publish-20261207. Resumes 78ab8d33, rejects 66ea6548. Changes direct constant-value publication without generic timestamp/token dispatch; 4-byte and 8-byte stores are unaligned and preserve per-word ordering, overlaps, diagnostics. Nonconstant writes retain previous behavior. Checked-copy replay retains owned range requirements; arena and opaque callbacks still excluded, no claim of safe replay for those. Prior production pin is not invalidated.

CI [47934517922](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47934517922), job147031505620 SUCCESS Windows Server 2025, WARP, Rust 1.100.1, actual hosted CPU/RAM unknown. Normal/diagnostics checks; 16 exact tests per native mode, recording/overflow/mixed gates, 16/16 timing gates (two modes, two query kinds, four counts). 16 paired samples per case. Paired median % record/total:

| Mode | Kind | Count 1 | Count 256 |
|---|---|---:|---:|
| Off | 0 | -9.781702 / -18.630288 | -94.388867 / -81.336093 |
| Off | 1 | -9.397759 / -3.584073 | -94.122966 / -82.215697 |
| On | 0 | -14.900982 / -5.613258 | -93.804049 / -82.426343 |
| On | 1 | -14.149591 / -0.893579 | -93.648202 / -82.342719 |

Absolute sample medians, ns, not paired ratios: off kind0 count256 record 369350->21200, total462700->87600; on kind0 count256 record367300->23100, total467550->85650; on kind1 count1 record25750->22350, total79050->79600. Last case paired median total -0.893579% but pooled total +0.695762%; retain uncertainty and distinguish metrics, no stronger claim than existing strict paired gate. A/A controls remain in original fixture. Exact 26 writes/four records both modes, mixed boundaries, compact 7->3 words, checked-copy replay. Peak measured paired improvement -94.388867% record/-82.426343% total; not frame FPS or physical GPU evidence. Review full candidate stack and independently qualify integration. Do not waive unsafe arena/callback exclusions. Preserve #774/#779 and frozen pins.
