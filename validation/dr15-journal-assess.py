"""Conservative journal capture: unchanged strict paired timing assessor."""
import argparse
import importlib.util
import pathlib
import re
import sys
spec=importlib.util.spec_from_file_location('replay',pathlib.Path(__file__).with_name('dr15-replay-assess.py'))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
p=argparse.ArgumentParser()
p.add_argument('--logs',type=pathlib.Path,required=True)
p.add_argument('--watched',type=int,choices=(0,1),required=True)
p.add_argument('--output',type=pathlib.Path,required=True)
args=p.parse_args()
groups=[]
N=12<<20
for i,mode in enumerate(m.ORDER):
    enabled=int(mode=='semantic')
    rows={}
    marker=None
    log=args.logs/f'dr15-journal-{i}.log'
    text=log.read_text(encoding='utf-8-sig',errors='replace')
    for line in text.splitlines():
        if 'DR15_JOURNAL_WORKLOAD_EXACT scenario=' in line:
            f=dict(re.findall(r'(\w+)=([\w.]+)',line))
            assert f['enabled']==str(enabled) and f['frames']=='16'
            kind=f['scenario'];assert kind in ('sparse','dense','recovery') and kind not in rows
            row={k:int(f[k]) for k in ('announced','uploaded','announce_ns','wall_ns','producer_wall_ns')}
            assert row['announced']==16*N and 0<row['announce_ns']<=row['wall_ns']<=row['producer_wall_ns']
            if not enabled or not args.watched:assert row['uploaded']==16*N
            elif kind=='dense':assert row['uploaded']==16*N
            elif kind=='sparse':assert row['uploaded']==147456
            else:assert row['uploaded']==N+15*3*4096
            rows[kind]=[row]
        if 'DR15_JOURNAL_GPU_EXACT enabled=' in line:
            assert marker is None
            marker=dict(re.findall(r'(\w+)=([\w.]+)',line))
    assert set(rows)=={'sparse','dense','recovery'} and marker is not None
    assert marker['enabled']==str(enabled) and marker['watched']==str(args.watched)
    if enabled and args.watched:
        assert marker['dense_asks']=='0' and marker['dense_declines']=='3' and marker['dense_probes']=='18' and marker['recovered']=='15' and marker['sparse_bytes']=='147456'
    else:
        assert marker['dense_asks']=='0' and marker['dense_declines']=='0' and marker['dense_probes']=='0' and marker['recovered']=='0' and marker['sparse_bytes']=='0'
    assert text.count(f'DR15_JOURNAL_ADMISSION_EXACT effective={2 if enabled and args.watched else 0}')==1
    assert text.count(f'DR15_JOURNAL_FAST_FALLBACK_EXACT count={45 if enabled and args.watched else 0}')==1
    assert text.count(f'DR15_JOURNAL_SUSTAINED_EXACT fallbacks={30 if enabled and args.watched else 0} rearmed=1')==1
    assert text.count('DR15_JOURNAL_PROBE_MISS_EXACT frames=20')==1
    assert 'test result: ok. 1 passed; 0 failed;' in text
    groups.append(rows)
lines=['## Journal-only conservative dirty-page capture','', '| Workload | Metric | Baseline | Candidate | Change | Assessment |','|---|---|---:|---:|---:|---|']
states=[]
for kind in ('sparse','dense','recovery'):
    rows=[g[kind] for g in groups]
    for metric in ('announce_ns','wall_ns','producer_wall_ns','uploaded'):
        b,c,status=m.assess(rows,metric);states.append(status)
        change=(c/b-1)*100 if b else 0
        lines.append(f'| {kind} | {metric} | {b:.1f} | {c:.1f} | {change:+.2f}% | {status} |')
verdict='regression' if 'regression' in states else 'inconclusive' if 'inconclusive' in states else 'non-regressed'
lines.append(f'\n**Journal-only assessment: {verdict}.**')
report='\n'.join(lines)+'\n'
args.output.write_text(report,encoding='utf-8');print(report)
sys.exit(0 if verdict=='non-regressed' else 1)
