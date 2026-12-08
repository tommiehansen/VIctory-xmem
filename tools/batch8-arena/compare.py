import json, os, pathlib, re, statistics as st, subprocess, tempfile, shutil
root=pathlib.Path.cwd()
scratch=pathlib.Path(tempfile.mkdtemp(prefix='arena-independent-'))
env=dict(os.environ,VICTORY_D3D12_WARP='1',CARGO_TARGET_DIR=str(scratch/'target'))
head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
bins={};trees={}
for arm,pin in [('base','f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'),('candidate',head)]:
    tree=scratch/arm
    subprocess.run(['git','worktree','add','--detach',str(tree),pin],check=True)
    s=(root/'tools/batch8-arena/fixture.rs').read_text(encoding='utf-8')
    call='recording.upload(host,size).map(|(b,p)| {recording.defer_fill(p,sources[i].as_ptr(),size as usize); (b,0,p)})' if arm=='base' else 'recording.texture_upload_inner(host,size,Some(sources[i].as_ptr()))'
    s=s.replace('ARM_CALL',call).replace('ARM_ALLOCS','requests' if arm=='base' else 'requests.min(2)')
    with (tree/'crates/victory-gpu/src/host.rs').open('a',encoding='utf-8') as f:f.write(s)
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE,check=True)
    exe=next(a['executable'] for a in map(json.loads,(l for l in p.stdout.splitlines() if l.startswith('{'))) if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test') and a['target']['name']=='victory_gpu')
    bins[arm]=scratch/(arm+'.exe');shutil.copyfile(exe,bins[arm]);trees[arm]=tree
def run(arm):
    p=subprocess.run([str(bins[arm]),'batch8_arena_independent','--nocapture','--test-threads=1'],cwd=trees[arm],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    print(p.stdout,flush=True);p.check_returncode()
    rows={}
    for req,block,ns in re.findall(r'BATCH8_ARENA_ARM requests=(\d+) block=(\d+) ns=(\d+) exact',p.stdout):rows.setdefault(int(req),[]).append(int(ns))
    assert set(rows)=={1,2,32} and all(len(v)==8 for v in rows.values())
    return {k:st.median(v) for k,v in rows.items()}
gates={k:[] for k in (1,2,32)};aa={k:[] for k in gates}
for block in range(24):
    rows={}
    for arm in (['base','candidate','candidate','base'] if block%2==0 else ['candidate','base','base','candidate']):rows.setdefault(arm,[]).append(run(arm))
    for k in gates:
        a,b=[v[k] for v in rows['base']];c,d=[v[k] for v in rows['candidate']]
        delta=((c+d)/(a+b)-1)*100;gates[k].append(delta);aa[k].append(abs((b/a-1)*100))
        print('BATCH8_ARENA_PAIR',block,k,delta,flush=True)
g={k:st.median(v) for k,v in gates.items()}
for k,v in g.items():print('BATCH8_ARENA_GATE',k,v,'AA_ABS',st.median(aa[k]),flush=True)
print('BATCH8_ARENA_VERDICT','PASS' if max(g.values())<=0 and g[32]<=-10 else 'REJECT',flush=True)
