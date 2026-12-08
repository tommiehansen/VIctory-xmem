import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch15-shape-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pin='34f7771914efb951b7da8784d007a7f8e53f4169'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
path='crates/victory-gpu/src/descriptor.rs'
blob='237dc28998a7dea2ff14f04241f90bc01e527b73'
assert git('hash-object',path)==blob
p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
for row in rows:
    if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
        print(row['message']['rendered'],flush=True)
p.check_returncode()
exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
assert len(exes)==1,exes
dest=payload/'candidate.exe';shutil.copyfile(exes[0],dest)
test='descriptor::tests::batch15_shape_cardinality_profile'
listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
assert test+': test' in listed,listed
p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
print(p.stdout,flush=True);p.check_returncode()
assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
matches=re.findall(r'BATCH15_SHAPE_PROFILE case=(\w+) sample=(\d+) requests=(\d+) unique=(\d+)',p.stdout)
cases=('address','normalized_padding','format','dimension','resource_live','view_live','tail12','tail13','tail14','tail15','unordered','unknown')
assert len(matches)==96 and {x[:2] for x in matches}=={(c,str(i)) for c in cases for i in range(8)},matches
assert all(int(x[2])==20000 and 0<int(x[3])<=20000 for x in matches)
save(payload/'candidate.windows.log',p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
