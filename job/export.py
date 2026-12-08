import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch16-readback-arena-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
for arm,pin,blob in [('A','b551ea87abd3896294b92b7282bb931e4adfd49c','d2b6becd257c68ac46012867175d5b98e5f499cd'),('B','0980717abb81544c284c95c96858f9067c6049d5','7e74669a1d6a3bce5ac2317216cb3c6386fb33e1')]:
    env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/('target-'+arm)),VICTORY_D3D12_WARP='1',VICTORY_WARP='1',VICTORY_D3D12_DEBUG='1')
    tree=root/arm;tree.mkdir()
    def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
    def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
    git('init','-q');git('config','core.autocrlf','false')
    git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git('checkout','--detach','FETCH_HEAD')
    assert git('rev-parse','HEAD')==pin
    assert git('hash-object','crates/victory-gpu/src/host.rs')==blob
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--features','diagnostics','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_gpu' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe');shutil.copyfile(exes[0],dest)
    test='host::tests::batch16_readback_arena_exact'
    listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
    assert test+': test' in listed,listed
    p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
    print(p.stdout,flush=True);p.check_returncode()
    assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
    matches=re.findall(r'BATCH16_READBACK_ARENA variant=(\d+) kind=(\d+) regions=(\d+) sample=(\d+) buffers=(\d+) bytes=(\d+)',p.stdout)
    assert len(matches)==480 and {x[:4] for x in matches}=={(str(v),str(k),str(n),str(i)) for v in (0,1) for k in range(5) for n in (1,2,8,32,128,160) for i in range(8)},matches
    for v,k,n,i,b,bytes_ in matches:
        v,k,n,i,b,bytes_=map(int,(v,k,n,i,b,bytes_))
        size=(256,256,768,2560,8192)[k]
        fit=(65536-size)//((size+511)//512*512)+1
        assert bytes_==size*n and b==(3+max(0,n-129) if arm=='B' and size==256 and n>2 else n)
    save(payload/(arm+'.warp.log'),p.stdout)
    save(payload/(arm+'.source.txt'),pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
    assert git('hash-object','crates/victory-gpu/src/resource.rs')=='f23ac2ac2cd740f6ab5e3efe61a602a622bd241d'
    mixed='resource::tests::batch16_title_mixed_texture_readback_exact'
    assert mixed+': test' in listed,listed
    p=subprocess.run([str(dest),mixed,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
    print(p.stdout,flush=True);p.check_returncode()
    assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
    rows=re.findall(r'BATCH16_TITLE_MIXED_TEXTURE_EXACT variant=(\d+) mode=(\d+) regions=(\d+) bytes=(\d+)',p.stdout)
    assert len(rows)==36 and {x[:3] for x in rows}=={(str(v),str(m),str(n)) for v in (0,1) for m in (0,1,2) for n in (1,2,8,32,128,160)}
    assert all(int(x[3])==163840 for x in rows)
    save(payload/(arm+'.mixed.warp.log'),p.stdout)
