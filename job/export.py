import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'stencil-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
job=pathlib.Path(__file__).parent
root.mkdir()
env=dict(os.environ,VICTORY_D3D12_WARP='1',CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'),STENCIL_PHYSICAL='0')
pins={'base':('f31bd1a5dbca386a3a3bb755f040b56abc4d49ac','efd0ceb8d1e52d6d95c10d224d1eb998134718fa','9f937bb8998b8866f2dc10a43589d30abe59c6f9'),'candidate':('48ab05acb178af41b184746da66d155dc430e799','f2ceeb3a533eac77d5820460c0e395c8970aa212','ce6c9ffeb665dc50ac12772e817ad9b55280a32f')}
def git(tree,*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def replace(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
for arm,(pin,host_blob,resource_blob) in pins.items():
    tree=root/arm;tree.mkdir()
    git(tree,'init','-q');git(tree,'config','core.autocrlf','false')
    git(tree,'fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git(tree,'checkout','--detach','FETCH_HEAD')
    assert git(tree,'rev-parse','HEAD')==pin
    host='crates/victory-gpu/src/host.rs';resource='crates/victory-gpu/src/resource.rs';stamps='crates/victory-gpu/src/host/stamps.rs'
    for path,blob in [(host,host_blob),(resource,resource_blob),(stamps,'81b378b23493e31bb6ec384f82373d7dc02ec3b3')]:assert git(tree,'hash-object',path)==blob,path
    for features in [[],['--features','diagnostics']]:
        subprocess.run(['cargo','check','--locked','-p','victory-gpu','--all-targets',*features],cwd=tree,env=env,check=True)
    s=(tree/host).read_text(encoding='utf-8')
    if arm=='base':s+='\n#[cfg(test)]\npub(crate) static STENCIL_DIRECT_CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);\n'
    s=replace(s,'pub(crate) use stamps::{timeline_ready, timeline_restart, timeline_stamps};','pub(crate) use stamps::{timeline_ready, timeline_restart, timeline_stamps};\n#[cfg(all(test, feature = "diagnostics"))]\npub(crate) use stamps::{ci_gpu_begin, ci_gpu_finish};')
    save(tree/host,s)
    s=(tree/stamps).read_text(encoding='utf-8')
    s=replace(s,'if !crate::timeline::on() || STAMPS.get()?.is_none() {','let recording = crate::timeline::on();\n    #[cfg(test)]\n    let recording = recording || CI_ACTIVE.load(Ordering::Acquire);\n    if !recording || STAMPS.get()?.is_none() {')
    save(tree/stamps,s+(job/'timestamps.rs').read_text(encoding='utf-8'))
    s=(tree/resource).read_text(encoding='utf-8')
    marker='    #[cfg(windows)]\n    #[test]\n    fn a_stencil_planes_twin_reaches_the_plane() {'
    save(tree/resource,replace(s,marker,(job/'fixture.rs').read_text(encoding='utf-8')+'\n'+marker))
    assert set(git(tree,'diff','--name-only').splitlines())=={host,resource,stamps}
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
    env['STENCIL_CANDIDATE']='1' if arm=='candidate' else '0'
    p=subprocess.run([str(dest),'resource::tests::batch12_stencil_prelude_exact','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
    print(p.stdout,flush=True);p.check_returncode()
    assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
    assert len(re.findall(r'STENCIL_PRELUDE_EXACT size=',p.stdout))==10
    save(payload/(arm+'.warp.log'),p.stdout)
    save(payload/(arm+'.source.txt'),f'{pin}\n{host_blob}\n{resource_blob}\n{hashlib.sha256(dest.read_bytes()).hexdigest()}\n')
