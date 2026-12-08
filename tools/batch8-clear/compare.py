import json,os,pathlib,re,statistics as st,subprocess,tempfile,shutil
root=pathlib.Path.cwd()
scratch=pathlib.Path(tempfile.mkdtemp(prefix='clear-independent-'))
env=dict(os.environ,VICTORY_D3D12_WARP='1',CARGO_TARGET_DIR=str(scratch/'target'))
head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
bins={};trees={}
for arm,pin in [('base','f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'),('candidate',head)]:
    tree=scratch/arm
    subprocess.run(['git','worktree','add','--detach',str(tree),pin],check=True)
    s=(root/'tools/batch8-clear/fixture.rs').read_text(encoding='utf-8')
    s=s.replace('ARM_FLAG','true' if arm=='candidate' else 'false')
    s=s.replace('ARM_CLEAR','assert!(list.twin_clear(depth, texture, Some(&view), 1, 1.0, 0));' if arm=='candidate' else 'assert!(list.twin_use(depth, false, true));')
    s=s.replace('ARM_FALLBACK','assert!(fallback.twin_clear(depth, texture, v, flags, z, rects));' if arm=='candidate' else 'assert!(fallback.twin_use(depth, false, true));')
    resource=tree/'crates/victory-gpu/src/resource.rs'
    code=resource.read_text(encoding='utf-8')
    anchor='    #[cfg(windows)]\n    #[test]\n    fn a_depth_texture_and_its_twin_copy_into_each_other()'
    assert code.count(anchor)==1
    resource.write_text(code.replace(anchor,s+anchor),encoding='utf-8')
    if arm=='base':
        host=tree/'crates/victory-gpu/src/host.rs'
        code=host.read_text(encoding='utf-8')
        anchor='    fn settle(&self, copy: &std::sync::Arc<crate::resource::HostTexture>, wanted: u32) {'
        assert code.count(anchor)==1
        code=code.replace(anchor,'    pub(crate)'+anchor[3:])
        code+='\n#[cfg(test)]\nimpl HostList {\n    pub(crate) fn test_twin_clear_state(&self) -> Vec<([bool; 2], [Option<bool>; 2])> {\n        self.twins.lock().unwrap_or_else(|e| e.into_inner()).values().map(|u| (u.needs,u.behind)).collect()\n    }\n}\n'
        host.write_text(code,encoding='utf-8')
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE,check=True)
    exe=next(a['executable'] for a in map(json.loads,(l for l in p.stdout.splitlines() if l.startswith('{'))) if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test') and a['target']['name']=='victory_gpu')
    bins[arm]=scratch/(arm+'.exe');shutil.copyfile(exe,bins[arm]);trees[arm]=tree
def run(arm):
    p=subprocess.run([str(bins[arm]),'batch8_clear_independent','--nocapture','--test-threads=1'],cwd=trees[arm],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    print(p.stdout,flush=True);p.check_returncode()
    rows={}
    for pair,c,read,prod,ns in re.findall(r'BATCH8_CLEAR pair=(\d+) candidate=(true|false) prior_read=(true|false) producer=(true|false) ns=(\d+) exact_texels=262144',p.stdout):
        assert c==('true' if arm=='candidate' else 'false')
        if int(pair)>0:rows.setdefault((read,prod),[]).append(int(ns))
    assert len(rows)==4 and all(len(v)==8 for v in rows.values())
    return {k:st.median(v) for k,v in rows.items()}
gates={};aa={}
for block in range(16):
    rows={}
    for arm in (['base','candidate','candidate','base'] if block%2==0 else ['candidate','base','base','candidate']):rows.setdefault(arm,[]).append(run(arm))
    for k in rows['base'][0]:
        a,b=[v[k] for v in rows['base']];c,d=[v[k] for v in rows['candidate']]
        delta=((c+d)/(a+b)-1)*100;gates.setdefault(k,[]).append(delta);aa.setdefault(k,[]).append(abs((b/a-1)*100))
        print('BATCH8_CLEAR_PAIR',block,k,delta,flush=True)
g={k:st.median(v) for k,v in gates.items()}
for k,v in g.items():print('BATCH8_CLEAR_GATE',k,v,'AA_ABS',st.median(aa[k]),flush=True)
print('BATCH8_CLEAR_VERDICT','PASS' if max(g.values())<=0 and min(g.values())<=-10 else 'REJECT',flush=True)
