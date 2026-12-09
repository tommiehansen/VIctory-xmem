import os,pathlib,subprocess,json,hashlib,shutil
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'dev-pending-key-stream-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,VICTORY_WARP='1',VICTORY_D3D12_WARP='1',VICTORY_BVH_BUILDER='0',CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pin='f5b76f328c4b74953acc9eb5dd52cdab2c47768b'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
pins={'pipeline/host.rs':'4430b2e878236633b9f0b7bf9ff0ea5683978d62','pipeline/make.rs':'8b3447e13371f500828268a0a78849012976de9b'}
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
p=subprocess.run([str(dest),'pipeline::host::pending_key_stream_tests::exact_key_bytes','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
print(p.stdout,flush=True);p.check_returncode()
assert 'PENDING_KEY_EXACT count=384' in p.stdout
assert '0 failed;' in p.stdout
save(payload/'key.windows.log',p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+json.dumps(pins,sort_keys=True)+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
