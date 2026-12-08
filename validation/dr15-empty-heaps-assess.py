import re,sys
from pathlib import Path
order=[0,1,1,0,1,0,0,1]
if int(sys.argv[1])==1:
	order.reverse()
scenarios=['clean','sparse','dense','burst']
def read_log(kind,i):
	log=Path(kind,f'replay-{i}.log').read_text(encoding='utf-8-sig')
	assert len(re.findall(r'DR15_REPLAY_EXACT mode=semantic frames=1024 warmup=16 bytes=1048576',log))==1
	control=re.findall(r'DR15_HEAP_ROUND_CONTROL mode=semantic enabled=(\d+) elided=(\d+) frames=1024 exact=1',log)
	assert len(control)==1
	enabled,elided=map(int,control[0])
	assert enabled==(order[i] if kind=='ab' else 0)
	assert (elided>0)==bool(enabled)
	samples=re.findall(r'DR15_SAMPLE mode=semantic scenario=(\d+) frame=(\d+) wall_ns=(\d+) announce_ns=(\d+) prep_us=(\d+) gpu_interval_us=(\d+)',log)
	assert len(samples)==1024
	rows={}
	for s,f,w,a,p,g in samples:
		s,f,w,a,p,g=map(int,(s,f,w,a,p,g))
		assert s==f%4
		assert f not in rows
		rows[f]=(s,w,p,g)
	assert sorted(rows)==list(range(16,1040))
	out={}
	for s in range(4):
		data=[v for v in rows.values() if v[0]==s]
		assert len(data)==256
		w=sorted(v[1] for v in data)
		out[s]={'wall_ns':sum(w)/256,'p50_ns':(w[127]+w[128])/2,'p95_ns':w[243], 'prep_us':sum(v[2] for v in data)/256,'completion_us':sum(v[3] for v in data)/256}
	return out
ok=True
for kind in ('ab','aa'):
	blocks=[read_log(kind,i) for i in range(8)]
	for s,name in enumerate(scenarios):
		for metric in ('wall_ns','p50_ns','p95_ns','prep_us','completion_us'):
			v=[x[s][metric] for x in blocks]
			b=sum(x for x,arm in zip(v,order) if arm==0)
			c=sum(x for x,arm in zip(v,order) if arm==1)
			passes=[]
			for block in (0,4):
				b0=sum(v[i] for i in range(block,block+4) if order[i]==0)
				c0=sum(v[i] for i in range(block,block+4) if order[i]==1)
				passes.append(c0<=b0)
			passed=all(passes) and c<=b
			if kind=='ab':ok &= passed
			delta=(c/b-1)*100 if b else 0
			print(f'EMPTY_HEAPS kind={kind} scenario={name} metric={metric} before={b/4:.3f} after={c/4:.3f} delta={delta:+.2f}% paired={"PASS" if passed else "FAIL"}')
print('EMPTY_HEAPS_CAUSAL='+('PASS' if ok else 'NOT_ESTABLISHED'))
sys.exit(0 if ok else 1)
