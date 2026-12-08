import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch15-apu-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pin='af015d201ae789040e5b6da61d77b2514efdc71b'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
path='crates/victory-hle/src/modules/apu.rs'
blob='6e3f9e3bcc57eb513bfaf33799e198b43a3c845b'
assert git('hash-object',path)==blob
p=subprocess.run(['cargo','test','--locked','--release','-p','victory-hle','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
for row in rows:
    if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
        print(row['message']['rendered'],flush=True)
p.check_returncode()
exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_hle' and a.get('executable')]
assert len(exes)==1,exes
dest=payload/'candidate.exe';shutil.copyfile(exes[0],dest)
test='modules::apu::tests::batch15_apu_ordered_burst_profile'
listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
assert test+': test' in listed,listed
for workers in (0,1,3,8):
    runenv=dict(env,VICTORY_APU_THREADS=str(workers))
    p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=runenv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
    print(p.stdout,flush=True);p.check_returncode()
    assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
    matches=re.findall(r'BATCH15_APU_PROFILE workers=(\d+) streams=(\d+) grouped=(true|false) sample=(\d+)',p.stdout)
    assert len(matches)==48 and set(matches)=={(str(workers),str(n),g,str(i)) for n in (1,4,16) for g in ('true','false') for i in range(8)},matches
    save(payload/f'workers-{workers}.windows.log',p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
