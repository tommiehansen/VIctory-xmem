import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch12-barrier-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,VICTORY_D3D12_WARP='1',VICTORY_WARP='1',VICTORY_D3D12_DEBUG='1',CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pin='9a2b72cf8fdb679df840bc3f3d23565faeae65d8'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
path='crates/victory-gpu/src/host/place.rs'
blob='1dbeb924961aedd711bb9484f652c51ad5614c5f'
assert git('hash-object',path)==blob
for features in [[],['--features','diagnostics']]:
    subprocess.run(['cargo','check','--locked','-p','victory-gpu','--all-targets',*features],cwd=tree,env=env,check=True)
p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--features','diagnostics','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
for row in rows:
    if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
        print(row['message']['rendered'],flush=True)
p.check_returncode()
exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
assert len(exes)==1,exes
dest=payload/'candidate.exe';shutil.copyfile(exes[0],dest)
test='host::place::batch12_copy_barrier_sync_access_exact'
p=subprocess.run([str(dest),test,'--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
print(p.stdout,flush=True);p.check_returncode()
assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout,test
rows=re.findall(r'BATCH12_BARRIER_EXACT case=(\S+) bytes=(\d+)',p.stdout)
assert set(rows)=={(c,str(n)) for c in ('copy','compute','conservative-draw-mask') for n in (4096,16384,32768)} and len(rows)==9,rows
save(payload/'candidate.warp.log',p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
