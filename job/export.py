import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch16-texture-readback-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'),VICTORY_D3D12_WARP='1',VICTORY_WARP='1',VICTORY_D3D12_DEBUG='1')
pin='0f231fe73ba3aabf76b8fcdb155243e88e552c4c'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
blob='c99bf2a4df58606b9d03b5e8b160306f826a1c49'
assert git('hash-object','crates/victory-gpu/src/resource.rs')==blob
p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--features','diagnostics','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
for row in rows:
    if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
        print(row['message']['rendered'],flush=True)
p.check_returncode()
exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
assert len(exes)==1,exes
dest=payload/'candidate.exe';shutil.copyfile(exes[0],dest)
test='resource::tests::batch16_title_texture_readback_exact'
listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
assert test+': test' in listed,listed
p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
print(p.stdout,flush=True);p.check_returncode()
assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
matches=re.findall(r'BATCH16_TITLE_TEXTURE_EXACT variant=(\d+) regions=(\d+) bytes=(\d+)',p.stdout)
assert len(matches)==12 and {x[:2] for x in matches}=={(str(v),str(n)) for v in (0,1) for n in (1,2,8,32,128,160)},matches
assert all(int(x[2])==163840 for x in matches),matches
save(payload/'candidate.warp.log',p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
