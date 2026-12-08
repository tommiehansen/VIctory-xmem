import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch16-readback-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'),VICTORY_D3D12_WARP='1',VICTORY_D3D12_DEBUG='1')
pin='cde7d6c673e0d565fa01fe516c4b8dad70d920ea'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
path='crates/victory-gpu/src/host.rs'
blob='0c5bfb9046252614718d0403c125fb0acdd9ac1e'
assert git('hash-object',path)==blob
p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--features','diagnostics','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
for row in rows:
    if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
        print(row['message']['rendered'],flush=True)
p.check_returncode()
exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
assert len(exes)==1,exes
dest=payload/'candidate.exe';shutil.copyfile(exes[0],dest)
test='host::tests::batch16_readback_feedback_profile'
listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
assert test+': test' in listed,listed
p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
print(p.stdout,flush=True);p.check_returncode()
assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
matches=re.findall(r'BATCH16_READBACK_PROFILE group=(\d+) sample=(\d+) regions=(\d+) bytes=(\d+) submits=(\d+) feedback_epochs=(\d+) seed=([0-9a-f]+)',p.stdout)
assert len(matches)==24 and {x[:2] for x in matches}=={(str(g),str(i)) for g in (1,2,128) for i in range(8)},matches
assert all(int(x[2])==512 and int(x[3])==1310720 and int(x[4])==512//int(x[0]) and int(x[5])==4 for x in matches)
assert len({x[6] for x in matches})==1
save(payload/'candidate.warp.log',p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
