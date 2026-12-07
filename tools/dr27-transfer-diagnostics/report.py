import json
import statistics
import sys
from pathlib import Path

rows = [json.loads(line) for line in Path(sys.argv[1]).read_text(encoding="utf-8-sig").splitlines() if line.startswith("{")]
meta, *samples = rows
assert "vendor" in meta and all(row["exact"] for row in samples)
assert len(samples) == 136
for direction in ("upload", "readback"):
    for size in (4096, 4194304):
        pairs = {}
        for row in samples:
            if row["direction"] != direction or row["bytes"] != size or row["pair"] < 0:
                continue
            assert row["route"] in ("direct", "copy") and row["jobs"] == 1
            key = row["pair"], row["route"]
            assert key not in pairs
            pairs[key] = row
        assert set(pairs) == {(i, route) for i in range(16) for route in ("direct","copy")}
        result = dict(direction=direction, bytes=size, pairs=16)
        for field in ("copy_gpu_ns", "dependency_interval_ns", "consumer_gpu_ns", "submit_ns", "cpu_fence_wait_ns", "total_ns"):
            a = [pairs[i,"direct"][field] for i in range(16)]
            b = [pairs[i,"copy"][field] for i in range(16)]
            if None in a or None in b:
                result[field] = None
                continue
            result[field] = dict(direct_median=statistics.median(a), copy_median=statistics.median(b),
                                 paired_delta_ns=statistics.median(y-x for x,y in zip(a,b)))
        print(json.dumps(result))
