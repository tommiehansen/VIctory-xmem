import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch12-747-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
env=dict(os.environ,VICTORY_WARP='1',VICTORY_D3D12_WARP='1',VICTORY_AMBIENT='constant:0.25',VICTORY_BVH_BUILDER='0',VICTORY_AMBIENT_RT='0',CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
pin='df89ec2e6872a684b0a4b0f7cdd2a4daf0b384ff'
tree=root/'candidate';tree.mkdir()
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q');git('config','core.autocrlf','false')
git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
git('checkout','--detach','FETCH_HEAD')
assert git('rev-parse','HEAD')==pin
pins={'ambient.rs':'e13d9197a44bf11afbed7f9c4e9b71c77103d816','descriptor/host.rs':'08a09906e59dada0057aa86eca023addbff30f06','draw.rs':'2ce1ae5455e6a639c8c7cd9dd5f28adb86df7fd3','pipeline.rs':'f44f162bffeb6afdb8d394e8dddeea907a721d3b','resource.rs':'b3142fc571e0dfc607b50b419b9a12053735f77d'}
for path,blob in pins.items():assert git('hash-object','crates/victory-gpu/src/'+path)==blob,path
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
tests=['ambient::tests::batch12_checkerboard_roles_exact','descriptor::host::dr19_checkerboard_descriptor_contract','draw::batch12_checkerboard_production_table_selection']
for i,test in enumerate(tests):
    p=subprocess.run([str(dest),test,'--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
    print(p.stdout,flush=True);p.check_returncode()
    assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout,test
    if i==2:
        assert len(re.findall(r'BATCH12_CHECKERBOARD_DISPATCH_EXACT name=',p.stdout))==4
        assert 'BATCH12_CHECKERBOARD_PRODUCTION exact 64 target texels, 64 sentinel texels and 4 rejection cases' in p.stdout
    save(payload/(str(i)+'.warp.log'),p.stdout)
save(payload/'candidate.source.txt',pin+'\n'+json.dumps(pins,sort_keys=True)+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
