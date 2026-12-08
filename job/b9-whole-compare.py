import json, re, statistics, subprocess, sys
from pathlib import Path
root=Path(sys.argv[1])
metrics={}
aa={}
def run(arm):
 p=subprocess.run([str((root/(arm+'.exe')).resolve()),'--exact','pipeline::host::tests::b9_whole_mask_controls','--ignored','--nocapture','--test-threads=1'],capture_output=True,text=True,check=True)
 print(p.stdout,flush=True)
 rows={(int(a),int(b)):int(d)/int(c) for a,b,c,d in re.findall(r'B9_WHOLE_CONTROL samples=(\d+) mode=(\d+) n=(\d+) ns=(\d+) exact=1',p.stdout)}
 assert len(rows)==9 and set(rows)=={(s,m) for s in (1,4,8) for m in range(3)} and min(rows.values())>0
 assert '1 passed; 0 failed' in p.stdout
 return rows
for same in (False,True):
 for block in range(8):
  order=['base','candidate','candidate','base'] if block%2==0 else ['candidate','base','base','candidate']
  records=[run('base' if same else x) for x in order]
  for key in records[0]:
   a=statistics.mean(r[key] for r,x in zip(records,order) if x=='base')
   b=statistics.mean(r[key] for r,x in zip(records,order) if x=='candidate')
   (aa if same else metrics).setdefault(key,[]).append((a,b,100*(b/a-1)))
result={}
for key,rows in metrics.items():
 a,b,d=zip(*rows)
 n=[x[2] for x in aa[key]]
 result[str(key)]={'base_ns':statistics.median(a),'candidate_ns':statistics.median(b),'delta_percent':statistics.median(d),'wins':sum(x<=0 for x in d),'aa_percent':statistics.median(n)}
print('B9_WHOLE_RESULT '+json.dumps(result),flush=True)
(root/'result.json').write_text(json.dumps(result,indent=2))
# No noise subtraction: report raw signed results and A/A; positive timing requires investigation.
print('B9_WHOLE_STRICT_PASS',all(x['delta_percent']<=0 for x in result.values()),flush=True)

assert all(x['wins']==8 and x['delta_percent']<=0 for x in result.values()), 'not all paired blocks improved'
