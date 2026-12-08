import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch14-admission-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
job=pathlib.Path(__file__).parent
root.mkdir()
env=dict(os.environ,VICTORY_D3D12_WARP='1',CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pins={'base':'f31bd1a5dbca386a3a3bb755f040b56abc4d49ac','candidate':'6b3115e6360fbf4452c2b55824bd369800551f35'}
def git(tree,*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
for arm,pin in pins.items():
    tree=root/arm;tree.mkdir()
    git(tree,'init','-q');git(tree,'config','core.autocrlf','false')
    git(tree,'fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git(tree,'checkout','--detach','FETCH_HEAD')
    assert git(tree,'rev-parse','HEAD')==pin
    path='crates/victory-gpu/src/host.rs'
    blob=git(tree,'hash-object',path)
    if arm=='candidate':assert blob=='74431ae31185f953aeb3c3b0da6038f056c373d6'
    p=tree/path
    save(p,p.read_text(encoding='utf-8')+(job/'probe.rs').read_text(encoding='utf-8'))
    save(payload/(arm+'.patch'),git(tree,'diff','--')+'\n')
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--features','diagnostics','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe');shutil.copyfile(exes[0],dest)
    tests=['host::batch14_joinable_production_probe']
    if arm=='candidate':tests.append('host::batch14_admission_tests::exact_submission_admission')
    for i,test in enumerate(tests):
        p=subprocess.run([str(dest),test,'--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        print(p.stdout,flush=True);p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout,test
        if i==0:assert len(re.findall(r'BATCH14_JOINABLE case=',p.stdout))==170
        save(payload/(arm+'-'+str(i)+'.warp.log'),p.stdout)
    save(payload/(arm+'.source.txt'),f'{pin}\n{blob}\n{hashlib.sha256(dest.read_bytes()).hexdigest()}\n')
