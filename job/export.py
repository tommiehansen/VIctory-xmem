import os, pathlib, subprocess, json, hashlib, shutil, re
root=pathlib.Path(os.environ['RUNNER_TEMP'])/'apu-production-paired'
payload=pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
tree=root/'source'
tree.mkdir()
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target'))
def git(*args):return subprocess.check_output(['git','-C',str(tree),*args],text=True).strip()
def save(p,s):p.write_text(s,encoding='utf-8',newline='\n')
git('init','-q')
git('config','core.autocrlf','false')
for arm,pin,blob in [('A','b456380ab0b96ae59da0ebe5399ccafd6077a9eb','3ffa606accdfcb98399ad3f355b1f05eabd8e9a1'),('B','df80a55877acd76f3e1fa861c132e96ff1f11970','e8418418d5d4c50eb306db2f2e118b4461ce331a')]:
    git('fetch','--no-tags','--depth=1','https://github.com/tommiehansen/VIctory-xmem.git',pin)
    git('checkout','--detach','--force','FETCH_HEAD')
    assert git('rev-parse','HEAD')==pin
    assert git('hash-object','crates/victory-hle/src/modules/apu.rs')==blob
    # preserve target directory and source path across both arms
    p=subprocess.run(['cargo','test','--locked','--release','-p','victory-hle','--lib','--no-run','--message-format=json'],cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    rows=[json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
    for row in rows:
        if row.get('reason')=='compiler-message' and row.get('message',{}).get('rendered'):
            print(row['message']['rendered'],flush=True)
    p.check_returncode()
    exes=[a['executable'] for a in rows if a.get('reason')=='compiler-artifact' and a.get('profile',{}).get('test') and a.get('target',{}).get('name')=='victory_hle' and a.get('executable')]
    assert len(exes)==1,exes
    dest=payload/(arm+'.exe')
    shutil.copyfile(exes[0],dest)
    test='modules::apu::tests::selective_wake_qualification'
    assert test+': test' in subprocess.check_output([str(dest),'--list'],cwd=tree,env=env,text=True)
    for workers in (0,1,3,8):
        runenv=dict(env,VICTORY_APU_THREADS=str(workers))
        p=subprocess.run([str(dest),'modules::apu::tests::','--nocapture','--test-threads=1'],cwd=tree,env=runenv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=60)
        print(p.stdout,flush=True)
        p.check_returncode()
        assert ('test result: ok. '+('2' if arm=='A' else '3')+' passed; 0 failed; 1 ignored;') in p.stdout,p.stdout
        if arm=='B': assert f'BATCH15_APU_CONCURRENT_EXACT workers={workers} rounds=8 packets=96' in p.stdout
        save(payload/f'{arm}-{workers}.unit.log',p.stdout)
        p=subprocess.run([str(dest),test,'--ignored','--exact','--nocapture','--test-threads=1'],cwd=tree,env=runenv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=60)
        print(p.stdout,flush=True)
        p.check_returncode()
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
        matches=re.findall(r'APU_SELECTIVE_QUAL workers=(\d+) streams=(\d+) declared=(\d+) grouped=(true|false) seed=(\d+) sample=(\d+) jobs=(\d+)',p.stdout)
        shapes=((1,1),(4,4),(16,16),(1,16),(1,256),(4,256),(16,256))
        assert len(matches)==224 and {x[:6] for x in matches}=={(str(workers),str(n),str(d),g,str(seed),str(i)) for n,d in shapes for g in ('true','false') for seed in (17,91) for i in range(8)},matches
        assert all(int(x[6])==int(x[1])*12 for x in matches)
        save(payload/f'{arm}-{workers}.windows.log',p.stdout)
    save(payload/(arm+'.source.txt'),pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
print('1792 exact Windows burst cases, 384 candidate concurrent packets; uninstrumented production comparison, no hosted timing claim')
