import os,pathlib,subprocess,json,hashlib,shutil,re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'batch15-dstorage-source'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
for arm,pin,blob in [('A','f7e1c3a166c67b3c7c374f70eb615e6f17578387','0035ccb43cf8cdf0c4e8344262ca13902f7ede92'),('B','84319bfa58302b71adb2db1b29339a58ad748f83','85fc49feebcd030566dc536b6a5714e3ff64ed57')]:
    env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/('target-'+arm)))
    tree=root/arm;tree.mkdir()
    def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
    def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
    git('init','-q');git('config','core.autocrlf','false')
    git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git('checkout','--detach','FETCH_HEAD')
    assert git('rev-parse','HEAD')==pin
    path='crates/victory-hle/src/modules/dstorage.rs'
    assert git('hash-object',path)==blob
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-hle','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_hle' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe');shutil.copyfile(exes[0],dest)
    test='modules::dstorage::tests::batch15_dstorage_mixed_file_burst_profile'
    listed=subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
    assert test+': test' in listed,listed
    for workers in (1,4,8,16):
        runenv=dict(env,VICTORY_DSTORAGE_WORKERS=str(workers),VICTORY_DSTORAGE_ORDER='oldest',VICTORY_DSTORAGE_WAKE='one')
        p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=runenv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        print(p.stdout,flush=True);p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
        matches=re.findall(r'BATCH15_DSTORAGE_PROFILE workers=(\d+) lanes=(\d+) sample=(\d+) requests=(\d+)',p.stdout)
        assert len(matches)==32 and {x[:3] for x in matches}=={(str(workers),str(n),str(i)) for n in (1,4,16,32) for i in range(8)},matches
        assert all(int(x[3])==int(x[1])*12 for x in matches)
        save(payload/f'{arm}-workers-{workers}.windows.log',p.stdout)
    for name in ('batch15_single_scan_matches_legacy_order','raw_and_zlib_reads_from_a_file','statuses_complete_in_order_with_the_first_failure','staging_bounds_compressed_bytes_in_flight','submits_from_many_threads_all_complete'):
        if arm=='A' and name=='batch15_single_scan_matches_legacy_order': continue
        test='modules::dstorage::tests::'+name
        assert test+': test' in listed
        p=subprocess.run([str(dest),test,'--exact','--nocapture','--test-threads=1'],cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
        print(p.stdout,flush=True);p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
        save(payload/f'{arm}-{name}.windows.log',p.stdout)
    save(payload/(arm+'.source.txt'),pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
