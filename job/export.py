import os, pathlib, subprocess, re, json

root = pathlib.Path(os.environ['RUNNER_TEMP']) / 'pr1-787-control-context'
payload = pathlib.Path(os.environ['CI_ARTIFACT_DIR'])
root.mkdir()
pin = 'a6fba498ccbf4992b7df5ed366a35fd57f947335'
def run(args, name):
    p = subprocess.run(args, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace')
    print(p.stdout, flush=True)
    (payload / (name + '.log')).write_text(p.stdout, encoding='utf-8')
    p.check_returncode()
    return p.stdout

def git(*args):
    return subprocess.check_output(['git', '-C', str(root), *args], text=True).strip()

git('init', '-q')
git('config', 'core.autocrlf', 'false')
git('fetch', '--depth=1', '--no-tags', 'https://github.com/tommiehansen/VIctory-xmem.git', pin)
git('checkout', '--detach', 'FETCH_HEAD')
assert git('rev-parse', 'HEAD') == pin
expected = {
    'crates/victory-loader/src/bench_route.rs': '7d136ca2ed21f2f4140299686fed00a9174a954c',
    'crates/victory-loader/src/keyboard_events.rs': 'd999d5a93bf60aeee5c515d965fb69f712e813c9',
}
for path, sha in expected.items():
    assert git('hash-object', path) == sha
(payload / 'source.json').write_text(json.dumps({'commit': pin, 'blobs': expected}, indent=2), encoding='utf-8')
run(['rustc', '-Vv'], 'rustc')
run(['cargo','check','--locked','-p','victory-loader','--all-targets'], 'check')
run(['cargo','check','--locked','-p','victory-loader','--all-targets','--features','diagnostics'], 'diagnostics')
for crate, prefix, minimum, name in [
    ('victory-loader', 'bench_route::tests', 12, 'route'),
    ('victory-loader', 'keyboard_events::tests', 1, 'keyboard'),
    ('victory-core', 'bench::tests', 1, 'core'),
]:
    out = run(['cargo','test','--locked','-p',crate,'--lib',prefix,'--','--nocapture','--test-threads=1'], name)
    matches = re.findall(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored;', out)
    assert len(matches) == 1 and int(matches[0]) >= minimum, (name, matches)
    if name == 'route':
        for test in ['cutscene_and_menu_actions_do_not_admit_routes', 'route_waits_for_continuous_control_of_same_player']:
            assert re.search(r'test bench_route::tests::' + test + r' \.\.\. ok', out), test
    print('PR1_787_EXACT', name, matches[0], flush=True)
assert git('rev-parse', 'HEAD') == pin
print('PR1_787_SOURCE_AND_TESTS_PASS', flush=True)
