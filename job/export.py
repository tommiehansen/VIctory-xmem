import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch13-bitcode-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
job=pathlib.Path(__file__).parent
root.mkdir()
env=dict(os.environ,VICTORY_WARP='1',VICTORY_D3D12_WARP='1',CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pins={'base':('12b7860fdc93180db8d6e084815f3744bb2b7e57','80cbd5cb13f5786491cf3d6dd893901a33eda72e'),'candidate':('ae93a31428c6aacb70779faf721eee24aa31a742','5c56704efc7386572d292e3ae8e279daedc2d57d')}
tests=[
'emit::batch13_warp_device_proof',
'emit::valu_tests::a_branch_to_fallthrough_keeps_both_values_at_a_join',
'emit::valu_tests::bfe_signed_and_unsigned_match_rdna2',
'emit::valu_tests::scalar_64_bit_operations_match_the_rdna2_definitions',
'emit::valu_tests::scalar_quad_masks_pack_nibbles_and_set_scc',
'emit::raw_load_tests::global_subdword_loads_read_all_bytes_and_extend_the_sign',
]
def git(tree,*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
suite_results={}
for arm,(pin,blob) in pins.items():
    tree=root/arm;tree.mkdir()
    git(tree,'init','-q');git(tree,'config','core.autocrlf','false')
    git(tree,'fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git(tree,'checkout','--detach','FETCH_HEAD')
    assert git(tree,'rev-parse','HEAD')==pin
    opt='crates/victory-shader/src/emit/bitcode/opt.rs'
    assert git(tree,'hash-object',opt)==blob
    path=tree/'crates/victory-shader/src/emit/mod.rs'
    save(path,path.read_text(encoding='utf-8')+(job/'probe.rs').read_text(encoding='utf-8'))
    save(payload/(arm+'.patch'),git(tree,'diff','--')+'\n')
    full=subprocess.run(['cargo','test','--locked','-p','victory-shader','--lib','--','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=420)
    print(full.stdout,flush=True)
    save(payload/(arm+'.debug.log'),full.stdout)
    result=re.search(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',full.stdout)
    assert result is not None, 'missing full-suite test result (compile or infrastructure failure)'
    failed=set(re.findall(r'^test (\S+) \.\.\. FAILED\s*
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-shader','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_shader' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe');shutil.copyfile(exes[0],dest)
    for i,test in enumerate(tests):
        p=subprocess.run([str(dest),test,'--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        print(p.stdout,flush=True);p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout,test
        assert 'no SM 6.6' not in p.stdout and 'compute_pipeline skipped' not in p.stdout and 'hardware-only case not run' not in p.stdout,test
        if i==0:assert 'BATCH13_WARP_DEVICE' in p.stdout
        save(payload/(arm+'-'+str(i)+'.warp.log'),p.stdout)
    save(payload/(arm+'.source.txt'),f'{pin}\n{blob}\n{hashlib.sha256(dest.read_bytes()).hexdigest()}\n')
,full.stdout,re.M))
    assert len(failed)==int(result[3]) and (full.returncode==0)==(not failed), (arm,failed,result.groups())
    suite_results[arm]={'failed':sorted(failed),'passed':int(result[2]),'ignored':int(result[4])}
    print('FULL_SUITE',arm,json.dumps(suite_results[arm]),flush=True)
    if arm=='candidate':
        baseline=set(suite_results['base']['failed'])
        assert not failed-baseline, ('candidate-only failure',failed-baseline)
        assert failed==baseline, ('baseline failure difference requires review',baseline,failed)
        save(payload/'full-suite-comparison.json',json.dumps(suite_results,indent=2)+'\n')
        print('FULL_SUITE_BASELINE_FAILURES_RETAINED',len(baseline),flush=True)
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-shader','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_shader' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe');shutil.copyfile(exes[0],dest)
    for i,test in enumerate(tests):
        p=subprocess.run([str(dest),test,'--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        print(p.stdout,flush=True);p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout,test
        assert 'no SM 6.6' not in p.stdout and 'compute_pipeline skipped' not in p.stdout and 'hardware-only case not run' not in p.stdout,test
        if i==0:assert 'BATCH13_WARP_DEVICE' in p.stdout
        save(payload/(arm+'-'+str(i)+'.warp.log'),p.stdout)
    save(payload/(arm+'.source.txt'),f'{pin}\n{blob}\n{hashlib.sha256(dest.read_bytes()).hexdigest()}\n')
