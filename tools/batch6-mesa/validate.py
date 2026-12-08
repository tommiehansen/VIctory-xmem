import re,statistics as st,collections
rows=collections.defaultdict(list)
for l in open('evidence/timing.txt'):
    m=re.fullmatch(r'MESA_NEW pr=(\d+) arm=(base|candidate) block=(\d+) n=(\d+) mode=(\d+) ns=(\d+) hash=([0-9a-f]+) exact\n?',l)
    if m:
        pr,a,b,n,mode,t,h=m.groups();rows[(int(n),int(mode),int(b),a)].append((int(t),h))
assert len(rows)==8*12*2 and all(len(v)==2 for v in rows.values()),len(rows)
gates=[]
for n in [256,1024]:
    for mode in range(4):
        pairs=[]
        for b in range(12):
            a,c=rows[(n,mode,b,'base')],rows[(n,mode,b,'candidate')]
            assert len({h for t,h in a+c})==1,(n,mode,b)
            pairs.append((st.median(t for t,h in a),st.median(t for t,h in c)))
        d=st.median((c/a-1)*100 for a,c in pairs)
        print('BATCH6_MESA_GATE',n,mode,st.median(a for a,c in pairs),st.median(c for a,c in pairs),d)
        gates.append(d)
print('BATCH6_MESA', 'PASS' if max(gates)<=0 and min(gates)<=-10 else 'REJECT')
