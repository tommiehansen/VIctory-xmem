import os, pathlib, subprocess, json, hashlib, shutil, re
root = pathlib.Path(os.environ['RUNNER_TEMP']) / 'alg-d2-fixed-four'
root.mkdir()
tree = root / 'source'
tree.mkdir()
payload = pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
env = dict(os.environ, CARGO_INCREMENTAL='0', CARGO_TARGET_DIR=str(root/'target'), VICTORY_D3D12_WARP='1', VICTORY_WARP='1', VICTORY_D3D12_DEBUG='1')
pin = '0fa0616f4b83686d8c2394a60658dc60cc19652c'
blob = '9e937bc243467074b3faf7010c4219fa62df8ab6'
def git(*args):
    return subprocess.check_output(['git', '-C', str(tree), *args], text=True).strip()
def save(p, s):
    p.write_text(s, encoding='utf-8', newline='\n')
git('init', '-q')
git('config', 'core.autocrlf', 'false')
git('fetch', '--no-tags', '--depth=1', 'https://github.com/tommiehansen/VIctory-xmem.git', pin)
git('checkout', '--detach', 'FETCH_HEAD')
assert git('rev-parse', 'HEAD') == pin
assert git('hash-object', 'crates/victory-gpu/src/host/send.rs') == blob
p = subprocess.run(['cargo','test','--locked','--release','-p','victory-gpu','--features','diagnostics','--lib','--no-run','--message-format=json'], cwd=tree, env=env, text=True, stdout=subprocess.PIPE)
rows = [json.loads(l) for l in p.stdout.splitlines() if l.startswith('{')]
for row in rows:
    if row.get('reason') == 'compiler-message' and row.get('message', {}).get('rendered'):
        print(row['message']['rendered'], flush=True)
p.check_returncode()
exes = [a['executable'] for a in rows if a.get('reason') == 'compiler-artifact' and a.get('profile', {}).get('test') and a.get('target', {}).get('name') == 'victory_gpu' and a.get('executable')]
assert len(exes) == 1, exes
dest = payload / 'pilot.exe'
shutil.copyfile(exes[0], dest)
test = 'host::send::tests::batch17_scatter_fixed_four_pilot'
assert test + ': test' in subprocess.check_output([str(dest), '--list'], cwd=tree, env=env, text=True)
# one instrumented executable; toggle only the experimental dispatch path
for arm, enabled in [('A','0'),('B','1')]:
    p = subprocess.run([str(dest), test, '--ignored','--exact','--nocapture','--test-threads=1'], cwd=tree, env=dict(env, BATCH17_FIXED_FOUR=enabled), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)
    print(p.stdout, flush=True)
    p.check_returncode()
    assert 'test result: ok. 1 passed; 0 failed; 0 ignored;' in p.stdout
    matches = re.findall(r'BATCH17_FIXED_FOUR fused=(true|false) destinations=(\d+) words=(\d+) variant=(\d+) sample=(\d+) pairs=(\d+) long_runs=(\d+) long_bytes=(\d+) dispatches=(\d+) overlap=(\d+) bytes=(\d+)', p.stdout)
    assert len(matches) == 32
    assert {x[1:5] for x in matches} == {(str(d),str(w),str(v),str(i)) for d in (1,8,32,256) for w in (1,64) for v in (0,1) for i in range(2)}
    for active,d,w,v,i,pairs,runs,longbytes,dispatches,overlap,nbytes in matches:
        assert active == ('true' if enabled == '1' else 'false')
        d,w,v,i,pairs,runs,longbytes,dispatches,overlap,nbytes = map(int,(d,w,v,i,pairs,runs,longbytes,dispatches,overlap,nbytes))
        assert pairs == d*w and runs == d*v and longbytes == d*v*512 and dispatches == (d//4 if enabled == '1' and d >= 4 else d) and overlap == 0 and nbytes == d*4096
    save(payload / (arm+'.warp.log'), p.stdout)
save(payload / 'source.txt', pin+'\n'+blob+'\n'+hashlib.sha256(dest.read_bytes()).hexdigest()+'\n')
print('PILOT ONLY: 64 exact readbacks, one shared diagnostic binary, no performance claim')
