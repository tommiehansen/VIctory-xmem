import json, os, pathlib, re, statistics as st, subprocess, tempfile, shutil
root = pathlib.Path.cwd()
scratch = pathlib.Path(tempfile.mkdtemp(prefix='stencil-independent-'))
env = dict(os.environ, VICTORY_D3D12_WARP='1', CARGO_TARGET_DIR=str(scratch/'target'))
head = subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
bins = {}
trees = {}
for arm,pin in [('base','f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'),('candidate',head)]:
    tree = scratch/arm
    subprocess.run(['git','worktree','add','--detach',str(tree),pin],check=True)
    with (tree/'crates/victory-gpu/src/host.rs').open('a',encoding='utf-8') as f:
        f.write('\n'+(root/'tools/batch8-stencil/fixture.rs').read_text(encoding='utf-8'))
    if arm=='base':
        with (tree/'crates/victory-gpu/src/resource.rs').open('a',encoding='utf-8') as f:
            f.write('\n'+(root/'tools/batch8-stencil/helper.rs').read_text(encoding='utf-8'))
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE,check=True)
    exe=next(a['executable'] for a in map(json.loads,(l for l in p.stdout.splitlines() if l.startswith('{'))) if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test') and a['target']['name']=='victory_gpu')
    bins[arm]=scratch/(arm+'.exe');shutil.copyfile(exe,bins[arm]);trees[arm]=tree
def run(arm):
    p=subprocess.run([str(bins[arm]),'batch8_stencil_independent','--nocapture','--test-threads=1'],cwd=trees[arm],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    print(p.stdout,flush=True)
    p.check_returncode()
    rows={}
    for fmt,twin,block,wall,record in re.findall(r'BATCH8_STENCIL_ARM format=(\d+) twin=(true|false) block=(\d+) wall_ns=(\d+) record_ns=(\d+) exact',p.stdout):
        rows.setdefault((fmt,twin),[]).append((int(wall),int(record)))
    assert set(rows)=={('45','true'),('40','true'),('40','false')} and all(len(v)==8 for v in rows.values())
    return {k:[st.median(r[i] for r in v) for i in range(2)] for k,v in rows.items()}
gates={}
aa={}
for block in range(16):
    runs={}
    for arm in (['base','candidate','candidate','base'] if block%2==0 else ['candidate','base','base','candidate']):
        runs.setdefault(arm,[]).append(run(arm))
    for k in runs['base'][0]:
        for i,metric in enumerate(['wall','record']):
            a,b=[v[k][i] for v in runs['base']]
            c,d=[v[k][i] for v in runs['candidate']]
            if a+b==0:
                assert c+d==0
                continue
            delta=((c+d)/(a+b)-1)*100
            key=(k,metric)
            gates.setdefault(key,[]).append(delta)
            aa.setdefault(key,[]).append(abs((b/a-1)*100))
            print('BATCH8_STENCIL_PAIR',block,key,delta,flush=True)
result={k:st.median(v) for k,v in gates.items()}
for k,v in result.items():
    print('BATCH8_STENCIL_GATE',k,v,'AA_ABS',st.median(aa[k]),flush=True)
print('BATCH8_STENCIL_INDEPENDENT_VERDICT','PASS' if all(v<=0 for v in result.values()) and result[(('45','true'),'record')]<=-10 else 'REJECT',flush=True)
