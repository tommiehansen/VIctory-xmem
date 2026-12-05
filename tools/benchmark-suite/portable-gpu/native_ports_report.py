#!/usr/bin/env python3
"""Summarize paired native microbenchmarks without implying gameplay FPS."""
import argparse
import json
import re
import statistics
from pathlib import Path

def paired(log, marker, counts, unit):
    pattern = rf'{marker} [a-z_]+=(\d+) -> (\d+) base_ns=(\[[^\n]*?\]) candidate_ns=(\[[^\n]*?\])'
    matches = re.findall(pattern, log)
    if len(matches) != 1:
        raise ValueError(f'{marker}: missing or duplicate timing evidence')
    old, new, a, b = matches[0]
    a, b = json.loads(a), json.loads(b)
    if (int(old), int(new)) != counts or len(a) != 16 or len(b) != 16:
        raise ValueError(f'{marker}: unexpected counts or sample size')
    if not all(type(v) is int and v > 0 for v in a + b):
        raise ValueError(f'{marker}: invalid samples')
    ratios = [100 * ((b[i] + b[i + 1]) / (a[i] + a[i + 1]) - 1) for i in range(0, 16, 2)]
    return dict(status='passed', count_before=int(old), count_after=int(new),
                scope=unit, base_ns=a, candidate_ns=b,
                median_base_ns=statistics.median(a), median_candidate_ns=statistics.median(b),
                paired_median_change_pct=statistics.median(ratios), blocks=8,
                gameplay_fps=None, physical_gpu_performance=None)

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--pr', type=int, required=True, choices=[579,580,581,582])
    p.add_argument('--log', type=Path, required=True)
    p.add_argument('--out', type=Path, required=True)
    args = p.parse_args()
    log = args.log.read_text(encoding='utf-8', errors='replace')
    if args.pr == 579:
        m = re.findall(r'IDLE_RECLAIM_BENCH retained_slots=128 -> 0 sweep_ns=(\[[^\n]*?\])', log)
        if 'IDLE_RECLAIM_UNSUPPORTED' in log and not m:
            result = dict(status='unsupported', reason='No D3D12 device or descriptor heap')
        else:
            if len(m) != 1:
                raise ValueError('missing or duplicate actual descriptor reclamation evidence')
            samples = json.loads(m[0])
            if len(samples) != 16 or not all(type(v) is int and v > 0 for v in samples):
                raise ValueError('invalid sweep samples')
            result = dict(status='passed', retained_slots_before=128, retained_slots_after=0,
                          sweep_ns=samples, median_sweep_ns=statistics.median(samples),
                          scope='native D3D12 descriptor sweep CPU overhead; retirement deferred; not freed VRAM bytes')
    elif args.pr == 580:
        result = paired(log, 'PLACEHOLDER_REGION_BENCH', (512, 1),
                        'native Windows placeholder classification, 512 blocks per sample')
    elif args.pr == 582:
        result = paired(log, 'BIND_GROUP_BENCH', (4096, 0),
                        'native CPU empty remap grouping, 32 iterations per sample; no driver mapping')
    else:
        result = dict(status='passed',
                      synthetic=paired(log, 'WRITE_WATCH_HINT_BENCH', (7, 4), 'synthetic planner, 2000 iterations per sample'),
                      native=paired(log, 'WRITE_WATCH_NATIVE_BENCH', (3, 2), 'native Windows GetWriteWatch, 32 iterations per sample'))
    result.update(pr=args.pr, gameplay_fps=None, physical_gpu_performance=None)
    args.out.write_text(json.dumps(result, indent=2)+'\n', encoding='utf-8')
    print(json.dumps(result, indent=2))
    return 5 if result['status']=='unsupported' else 0

if __name__ == '__main__':
    raise SystemExit(main())
