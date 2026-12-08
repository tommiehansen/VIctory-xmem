import json,os,pathlib,re,statistics as st,subprocess,tempfile,shutil
root=pathlib.Path.cwd()
scratch=pathlib.Path(tempfile.mkdtemp(prefix='twin-independent-'))
env=dict(os.environ,VICTORY_D3D12_WARP='1',CARGO_TARGET_DIR=str(scratch/'target'))
head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
bins={};trees={}
for arm,pin in [('base','f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'),('candidate',head)]:
    tree=scratch/arm
    subprocess.run(['git','worktree','add','--detach',str(tree),pin],check=True)
    resource=tree/'crates/victory-gpu/src/resource.rs'
    code=resource.read_text(encoding='utf-8')
    anchor='    #[cfg(windows)]\n    #[test]\n    fn a_depth_texture_and_its_twin_copy_into_each_other()'
    assert code.count(anchor)==1
    resource.write_text(code.replace(anchor,(root/'tools/batch8-twin/fixture.rs').read_text(encoding='utf-8')+anchor),encoding='utf-8')
    with (tree/'crates/victory-gpu/src/host.rs').open('a',encoding='utf-8') as f:f.write((root/'tools/batch8-twin/helper.rs').read_text(encoding='utf-8'))
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE,check=True)
    exe=next(a['executable'] for a in map(json.loads,(l for l in p.stdout.splitlines() if l.startswith('{'))) if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test') and a['target']['name']=='victory_gpu')
    bins[arm]=scratch/(arm+'.exe');shutil.copyfile(exe,bins[arm]);trees[arm]=tree
def run(arm):
    p=subprocess.run([str(bins[arm]),'batch8_twin_independent','--nocapture','--test-threads=1'],cwd=trees[arm],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    print(p.stdout,flush=True);p.check_returncode()
    rows={}
    for count,mode,block,ns in re.findall(r'BATCH8_TWIN_ARM count=(\d+) mode=(\d+) block=(\d+) ns=(\d+) exact',p.stdout):rows.setdefault((int(count),int(mode)),[]).append(int(ns))
    assert len(rows)==7 and all(len(v)==8 for v in rows.values())
    return {k:st.median(v) for k,v in rows.items()}
gates={};aa={}
for block in range(24):
    rows={}
    for arm in (['base','candidate','candidate','base'] if block%2==0 else ['candidate','base','base','candidate']):rows.setdefault(arm,[]).append(run(arm))
    for k in rows['base'][0]:
        a,b=[v[k] for v in rows['base']];c,d=[v[k] for v in rows['candidate']]
        delta=((c+d)/(a+b)-1)*100;gates.setdefault(k,[]).append(delta);aa.setdefault(k,[]).append(abs((b/a-1)*100))
        print('BATCH8_TWIN_PAIR',block,k,delta,flush=True)
g={k:st.median(v) for k,v in gates.items()}
for k,v in g.items():print('BATCH8_TWIN_GATE',k,v,'AA_ABS',st.median(aa[k]),flush=True)
print('BATCH8_TWIN_VERDICT','PASS' if max(g.values())<=0 and min(g.values())<=-10 else 'REJECT',flush=True)
