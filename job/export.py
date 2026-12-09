import os,pathlib,subprocess,json,hashlib,shutil
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'dev-coverage-cache-fd3-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,VICTORY_WARP='1',VICTORY_D3D12_WARP='1',VICTORY_BVH_BUILDER='0',CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pin='26d59d1790b1a7dceba91f549584981b3770b6fe'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
pins={'pipeline.rs':'6692bc73fb0029ce8fe66ed078c70c618974c340','shader_cache.rs':'b5d6b72184a854e8c1a4a451478c18d1f91fa3e2'}
for path,blob in pins.items():assert git('hash-object','crates/victory-gpu/src/'+path)==blob,path
p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
for row in rows:
    if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
        print(row['message']['rendered'],flush=True)
p.check_returncode()
exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
assert len(exes)==1,exes
dest=payload/'candidate.exe';shutil.copyfile(exes[0],dest)
p=subprocess.run([str(dest),'shader_cache::tests::','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
print(p.stdout,flush=True);p.check_returncode()
assert 'COVERAGE_CACHE_EXACT variants=4 ordinary_isolated=4 damaged_rebuilt=1 invalid_refused=1' in p.stdout
assert '0 failed;' in p.stdout
save(payload/'cache.windows.log',p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+json.dumps(pins,sort_keys=True)+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
