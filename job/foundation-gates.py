import re,statistics,sys
from pathlib import Path
med=statistics.median
failures=0
for name,count,pattern in [('natural',16,r'natural_loop,(\d+_(?:false|true)),(\d+),(false|true),(\d+),(\d+)'),('dominator',8,r'shader_dominator,(\d+,(?:false|true)),(\d+),(false|true),(\d+)')]:
    rows={}
    digests={}
    for line in (Path(sys.argv[1])/(name+'.log')).read_text(encoding='utf-8-sig',errors='replace').splitlines():
        match=re.search(pattern,line)
        if not match: continue
        shape,block,arm,ns,*digest=match.groups()
        if digest: assert digests.setdefault(shape,digest[0])==digest[0]
        rows.setdefault((shape,int(block),arm),[]).append(int(ns))
    shapes={k[0] for k in rows}
    assert len(shapes)==6
    for shape in sorted(shapes):
        deltas=[]
        for b in range(count):
            a=rows[shape,b,'false'];c=rows[shape,b,'true']
            assert len(a)==len(c)==2 and med(a)>0
            deltas.append(100*(med(c)/med(a)-1))
        d=med(deltas)
        print('FOUNDATION_GATE',name,shape,d,flush=True)
        failures+=d>0
assert failures==0, ('positive timing gates',failures)
