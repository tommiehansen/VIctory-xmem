import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch16-readback-arena-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
for arm,pin,blob in [('A','f0e71590bf19688f0a4ffbd6355eaf9187b0d843','0441342db2ad486142019396a2feb48030d6be3b'),('B','b0a6c74a428e5607bb8526d0b07a56f50f21782c','20ea4b6bfe3454ecfda08ae767024d42a62f25c4')]:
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
    assert len(matches)==400 and {x[:4] for x in matches}=={(str(v),str(k),str(n),str(i)) for v in (0,1) for k in range(5) for n in (1,2,8,32,128) for i in range(8)},matches
    for v,k,n,i,b,bytes_ in matches:
        v,k,n,i,b,bytes_=map(int,(v,k,n,i,b,bytes_))
        size=(256,256,768,2560,8192)[k]
        fit=(65536-size)//((size+511)//512*512)+1
        assert bytes_==size*n and b==(3+max(0,n-129) if arm=='B' and size==256 and n>2 else n)
    save(payload/(arm+'.warp.log'),p.stdout)
    save(payload/(arm+'.source.txt'),pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
    if arm=='B':
        assert git('hash-object','crates/victory-gpu/src/resource.rs')=='fde7113665789658255b0973930772570a63ed65'
        small='resource::tests::batch16_title_small_texture_readback_exact'
        assert small+': test' in listed,listed
        p=subprocess.run([str(dest),small,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
        print(p.stdout,flush=True);p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
        rows=re.findall(r'BATCH16_TITLE_SMALL_TEXTURE_EXACT variant=(\d+) regions=(\d+) bytes=(\d+)',p.stdout)
        assert len(rows)==12 and {x[:2] for x in rows}=={(str(v),str(n)) for v in (0,1) for n in (1,2,8,32,128,160)}
        assert all(int(x[2])==163840 for x in rows)
        save(payload/'B.small.warp.log',p.stdout)
