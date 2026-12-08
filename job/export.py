import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch15-apu-paired-sources'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
for arm,pin,blob in [('A','af015d201ae789040e5b6da61d77b2514efdc71b','6e3f9e3bcc57eb513bfaf33799e198b43a3c845b'),('B','013ce41be8682aa1cb7f439db110ae65d3d91a2e','75c213ceaccfedbe57cba0bd00861c35cf23e4cb')]:
    tree=root/arm;tree.mkdir()
    env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/('target-'+arm)))
    def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
    def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
    git('init','-q');git('config','core.autocrlf','false')
    git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git('checkout','--detach','FETCH_HEAD')
    assert git('rev-parse','HEAD')==pin
    assert git('hash-object','crates/victory-hle/src/modules/apu.rs')==blob
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-hle','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_hle' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe');shutil.copyfile(exes[0],dest)
    test='modules::apu::tests::batch15_apu_ordered_burst_profile'
    listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
    assert test+': test' in listed,listed
    if arm=='B': assert 'modules::apu::tests::batch15_apu_concurrent_producers_exact: test' in listed
    for workers in (0,1,3,8):
        runenv=dict(env,VICTORY_APU_THREADS=str(workers))
        p=subprocess.run([str(dest),'modules::apu::tests::','--nocapture','--test-threads=1'],cwd=tree,env=runenv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        print(p.stdout,flush=True);p.check_returncode()
        assert ('test result: ok. '+('2' if arm=='A' else '3')+' passed; 0 failed; 1 ignored;') in p.stdout,p.stdout
        if arm=='B': assert f'BATCH15_APU_CONCURRENT_EXACT workers={workers} rounds=8 packets=96' in p.stdout
        save(payload/f'{arm}-{workers}.unit.log',p.stdout)
        p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=runenv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        print(p.stdout,flush=True);p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
        matches=re.findall(r'BATCH15_APU_PROFILE workers=(\d+) streams=(\d+) grouped=(true|false) sample=(\d+) jobs=(\d+) yields=(\d+)',p.stdout)
        assert len(matches)==48 and {x[:4] for x in matches}=={(str(workers),str(n),g,str(i)) for n in (1,4,16) for g in ('true','false') for i in range(8)},matches
        assert all(int(x[4])==int(x[1])*12 for x in matches)
        if arm=='B': assert all(int(x[5])==0 for x in matches)
        save(payload/f'{arm}-{workers}.windows.log',p.stdout)
    save(payload/(arm+'.source.txt'),pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
