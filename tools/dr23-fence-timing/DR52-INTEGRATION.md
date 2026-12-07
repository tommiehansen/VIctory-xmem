# DR XLIV integrated lifetime candidate

Base b08af292989201c77fb712f3ebff1fbe34b74d14 (#761/#767 qualified). Exact public inputs #755 c19e06d4fa37338a199cada0111ff6e2ee88fccd, #760 1c080bd1f58cfbdb765fa3099db14a571363ad57, #762 4fea5b950892dcecced646684379eccf442b334c. Integration only; no public pins modified.

Reconciled overlapping host relay landing to retain QueuedFence ownership and signal using fence.this(); lane selection leaves owned Ask and Job variants and push_behind_lazy unchanged. Relay test fixtures use real stable per-index owned fences, not fake pointer values. Lane GPU fixture uses owned waits/signals. All original 18 relay, 9 lane, 2 sync, 3 barrier and 5 queued-fence timing gates remain; exact ordering, release-event, injected registration-failure and WARP execution tests retained. External baseline-pinned fence script unchanged. No timing claims before actual CI. No hardware prerequisite. Previously reported frame-tail regressions on adapted sources remain open.
