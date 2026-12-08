import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch17-scatter-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
for arm,pin,blob in [('A','386b1e72543ff8cf9d65e374b533c399878c37cb','4be820ba23e33f74b3a6ac72c4022380701b2c95'),('B','e001b13fa8741c52cdb8d33f055b194244e196b9','68a8eda780218a7df27c8e5b4af4c3a618c09066')]:
    env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/('target-'+arm)),VICTORY_D3D12_WARP='1',VICTORY_WARP='1',VICTORY_D3D12_DEBUG='1')
    tree=root/arm;tree.mkdir()
    def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
    def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
    git('init','-q');git('config','core.autocrlf','false')
    git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git('checkout','--detach','FETCH_HEAD')
    assert git('rev-parse','HEAD')==pin
    assert git('hash-object','crates/victory-gpu/src/host/send.rs')==blob
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--features','diagnostics','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe');shutil.copyfile(exes[0],dest)
    test='host::send::tests::batch17_scatter_eligibility_census'
    listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
    assert test+': test' in listed,listed
    p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
    print(p.stdout,flush=True);p.check_returncode()
    assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
    matches=re.findall(r'BATCH17_SCATTER_CENSUS destinations=(\d+) words=(\d+) variant=(\d+) sample=(\d+) pairs=(\d+) long_runs=(\d+) long_bytes=(\d+) dispatches=(\d+) overlap=(\d+) bytes=(\d+)',p.stdout)
    assert len(matches)==160 and {x[:4] for x in matches}=={(str(d),str(w),str(v),str(i)) for d in (1,8,32,128,256) for w in (1,4,16,64) for v in (0,1) for i in range(4)},matches
    for d,w,v,i,pairs,runs,longbytes,dispatches,overlap,nbytes in matches:
        d,w,v,i,pairs,runs,longbytes,dispatches,overlap,nbytes=map(int,(d,w,v,i,pairs,runs,longbytes,dispatches,overlap,nbytes))
        assert pairs==d*w and runs==d*v and longbytes==d*v*512 and dispatches==(d//16 if arm=='B' and d>=16 else d) and overlap==0 and nbytes==d*4096
    save(payload/(arm+'.warp.log'),p.stdout)
    save(payload/(arm+'.source.txt'),pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
