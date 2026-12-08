import json,os,pathlib,re,statistics as st,subprocess,tempfile,shutil
root=pathlib.Path.cwd()
scratch=pathlib.Path(tempfile.mkdtemp(prefix='fence-independent-'))
env=dict(os.environ,VICTORY_D3D12_WARP='1',CARGO_TARGET_DIR=str(scratch/'target'))
head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
bins={};trees={}
for arm,pin in [('base','f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'),('candidate',head)]:
    tree=scratch/arm
    subprocess.run(['git','worktree','add','--detach',str(tree),pin],check=True)
    file=tree/'crates/victory-gpu/src/host.rs'
    code=file.read_text(encoding='utf-8')
    if arm=='candidate':
        # Remove only test injection/toggle/observer from the benchmark build;
        # production configuration already has these compiled out.
        for old,new in [
            ('#[cfg(test)]\n            let injected = batch11_fence_oracle::inject();\n            #[cfg(not(test))]\n            let injected = false;', 'let injected = false;'),
            ('#[cfg(test)]\n        let legacy = batch11_fence_oracle::legacy_timing();\n        #[cfg(not(test))]\n        let legacy = false;', 'let legacy = false;'),
            ('#[cfg(test)]\n        batch11_fence_oracle::before_retirement(self, *submitted);',''),
            ('#[cfg(test)]\n            batch11_fence_oracle::release_test_gate();','')
        ]:
            assert code.count(old)==1,old
            code=code.replace(old,new)
    file.write_text(code+'\n'+(root/'tools/batch11-fence/fixture.rs').read_text(encoding='utf-8'),encoding='utf-8')
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE,check=True)
    exe=next(a['executable'] for a in map(json.loads,(l for l in p.stdout.splitlines() if l.startswith('{'))) if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test') and a['target']['name']=='victory_gpu')
    bins[arm]=scratch/(arm+'.exe');shutil.copyfile(exe,bins[arm]);trees[arm]=tree
keys={(k,s) for k in ['empty','clear'] for s in range(17)}
def run(arm):
    p=subprocess.run([str(bins[arm]),'batch11_fence_independent_timing','--nocapture','--test-threads=1'],cwd=trees[arm],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    print(p.stdout,flush=True);p.check_returncode()
    rows={}
    for k,s,ns in re.findall(r'BATCH11_FENCE_INDEPENDENT kind=(\w+) sample=(\d+) ns=(\d+) exact',p.stdout):
        key=(k,int(s));assert key not in rows;rows[key]=int(ns)
    assert set(rows)==keys
    return {k:st.median(rows[k,s] for s in range(1,17)) for k in ['empty','clear']}
def blocks(kind,n):
    gates={}
    for block in range(n):
        rows={'a':[],'b':[]}
        for a in ('abba' if block%2==0 else 'baab'):
            rows[a].append(run('candidate' if kind=='AB' and a=='b' else 'base'))
        for k in rows['a'][0]:
            a,b=[r[k] for r in rows['a']];c,d=[r[k] for r in rows['b']]
            delta=((c+d)/(a+b)-1)*100
            gates.setdefault(k,[]).append(delta)
            print('BATCH11_FENCE_PAIR',kind,block,k,(a+b)/2,(c+d)/2,delta,flush=True)
    return {k:st.median(v) for k,v in gates.items()}
aa=blocks('AA',4);ab=blocks('AB',8)
for k in sorted(ab):print('BATCH11_FENCE_INDEPENDENT_GATE',k,'AA',aa[k],'AB',ab[k],flush=True)
print('BATCH11_FENCE_INDEPENDENT_VERDICT','PASS' if max(ab.values())<=0 else 'REJECT',flush=True)
