import json,os,pathlib,re,statistics as st,subprocess,tempfile,shutil
root=pathlib.Path.cwd()
scratch=pathlib.Path(tempfile.mkdtemp(prefix='batch7-texture-'))
env=dict(os.environ,VICTORY_D3D12_WARP='1',VICTORY_KEEP_GPU_WRITTEN='1',CARGO_TARGET_DIR=str(scratch/'target'))
bins={};trees={}
base='f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'
head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
for arm,pin in [('base',base),('candidate',head)]:
    tree=scratch/arm
    subprocess.run(['git','worktree','add','--detach',str(tree),pin],check=True)
    for name in ['host','resource','texture']:
        with (tree/f'crates/victory-gpu/src/{name}.rs').open('a',encoding='utf-8') as f:
            f.write((root/f'tools/batch7-texture/{name}.rs').read_text(encoding='utf-8'))
    result=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE,check=True)
    exe=next(a['executable'] for a in map(json.loads,(l for l in result.stdout.splitlines() if l.startswith('{'))) if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test') and a['target']['name']=='victory_gpu')
    bins[arm]=scratch/(arm+'.exe');shutil.copyfile(exe,bins[arm]);trees[arm]=tree
def run(arm):
    p=subprocess.run([str(bins[arm]),'batch7_gpu_written_staging','--ignored','--nocapture','--test-threads=1'],cwd=trees[arm],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=240)
    print(p.stdout,flush=True)
    p.check_returncode()
    rows={}
    for m,b,n,s in re.findall(r'BATCH7_TEXTURE mode=(\d+) block=(\d+) total_ns=(\d+) staged=(\d+) exact',p.stdout):
        rows.setdefault(int(m),[]).append((int(n),int(s)))
    assert set(rows)==set(range(5)) and all(len(v)==4 for v in rows.values())
    for m,v in rows.items():
        assert all(s==(0 if arm=='candidate' and m<2 else 4) for n,s in v),(arm,m,v)
    return {m:st.median(n for n,s in v) for m,v in rows.items()}
gates={m:[] for m in range(5)}
aa={m:[] for m in gates}
for b in range(24):
    rows={}
    for arm in (['base','candidate','candidate','base'] if b%2==0 else ['candidate','base','base','candidate']):
        rows.setdefault(arm,[]).append(run(arm))
    for m in gates:
        x,z=[v[m] for v in rows['base']]
        y,w=[v[m] for v in rows['candidate']]
        d=((y+w)/(x+z)-1)*100
        gates[m].append(d)
        aa[m].append(abs((z/x-1)*100))
        print(f'BATCH7_TEXTURE_PAIR mode={m} pair={b} base_ns={x},{z} candidate_ns={y},{w} delta={d}',flush=True)
g=[st.median(v) for v in gates.values()]
print('BATCH7_TEXTURE_AA_ABS',[st.median(v) for v in aa.values()],flush=True)
print('BATCH7_TEXTURE_GATES',g,'PASS' if max(g)<=0 and min(g)<=-10 else 'REJECT',flush=True)
