"""Pinned synthetic library-test corpus replay for the #547 heap-state regression."""
import argparse
import hashlib
import itertools
import json
import os
from pathlib import Path
import re
import statistics
import struct
import subprocess
import sys

REVISIONS = {
    'base': 'b581f7e0a8086158953a64068ba29305d5450d68',
    'old': '22ffc9974358305a9670b2ccc3c93e428fa09033',
    'fixed': '54395407391a6f49ff8d666bfbd9e8e8c6f44c72',
}
SOURCE = Path('crates/victory-shader/src/ir.rs')
TEST = 'ir::audit_mixed_corpus::replay'
HOOK = '''
    #[cfg(test)]
    if let Some(root) = std::env::var_os("AUDIT_COLLECT_CORPUS") {
        assert!(code.len() <= 4 * 1024 * 1024);
        let mut data = Vec::with_capacity(code.len() + 3);
        data.push(u8::from(wave64));
        data.extend(vgprs.to_le_bytes());
        data.extend(code);
        let id = blake3::hash(&data).to_hex();
        let path = std::path::Path::new(&root).join(format!("{id}.bin"));
        if !path.exists() {
            std::fs::write(path, &data).expect("write synthetic test input");
        }
    }
'''
ANCHOR = 'pub(crate) fn build(code: &[u8], wave64: bool, vgprs: u16) -> Result<Program, ShaderError> {'


def run(argv, cwd, env, capture=False, timeout=1200):
    args = [str(x) for x in argv]
    result = subprocess.run(args, cwd=cwd, env=env, text=True, encoding='utf-8',
                            errors='replace', stdout=subprocess.PIPE if capture else None,
                            timeout=timeout, check=True)
    return result.stdout.strip() if capture else None


def diamond(reverse):
    layers = 4096
    def branch(offset):
        return 0xBF820000 | (offset & 0xFFFF)
    words = [0xBE810381, 0xBE820382, branch((layers - 1) * 4 if reverse else 0)]
    for k in range(layers):
        words.extend([0xBF060201, 0xBF850001, 0xBF800000,
                      branch((layers * 4 - 4 if k == 0 else -8) if reverse else 0)])
    words.extend([0x80000201, 0xBF810000])
    return struct.pack('<BH', 0, 256) + struct.pack(f'<{len(words)}I', *words)


def build_test(checkout, env):
    stdout = run(['cargo', 'test', '--locked', '--release', '-p', 'victory-shader',
                  '--lib', '--no-run', '--message-format=json'], checkout, env, capture=True)
    artifacts = []
    for line in stdout.splitlines():
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if (row.get('reason') == 'compiler-artifact' and row.get('executable')
                and row.get('profile', {}).get('test') is True
                and row.get('target', {}).get('name') == 'victory_shader'):
            artifacts.append(Path(row['executable']).resolve(strict=True))
    if len(set(artifacts)) != 1:
        raise RuntimeError(f'expected one shader library test executable, got {artifacts}')
    return artifacts[0]


def replay(binary, checkout, env, corpus, large, mode):
    child = dict(env, AUDIT_CORPUS=str(corpus), AUDIT_LARGE_IDS=','.join(large), AUDIT_MODE=mode)
    stdout = run([binary, '--ignored', '--exact', TEST, '--nocapture', '--test-threads=1'],
                 checkout, child, capture=True, timeout=240)
    matches = re.findall(r'AUDIT_RESULT\t([0-9a-f]{64})\t([0-9]+)\t([0-9a-f]{64})', stdout)
    result = {}
    for case, ns, digest in matches:
        if case in result or int(ns) <= 0:
            raise ValueError('duplicate or invalid replay sample')
        result[case] = {'ns': int(ns), 'digest': digest}
    expected = set(large) if mode == 'large_only' else {p.stem for p in corpus.glob('*.bin')}
    if set(result) != expected:
        raise ValueError(f'{mode}: missing or extra replay samples')
    return result


def summarize(rounds, large):
    output = {}
    for mode, samples in rounds.items():
        by_arm = {}
        for arm in REVISIONS:
            rows = [r[arm] for r in samples]
            reference = rows[0]
            for row in rows:
                if {k:v['digest'] for k,v in row.items()} != {k:v['digest'] for k,v in reference.items()}:
                    raise ValueError(f'nondeterministic output in {mode}/{arm}')
            by_arm[arm] = {
                'small_total_ms': [sum(v['ns'] for k,v in row.items() if k not in large)/1e6 for row in rows],
                'large_ms': {k:[row[k]['ns']/1e6 for row in rows] for k in large},
            }
        for r in samples:
            base = {k:v['digest'] for k,v in r['base'].items()}
            for arm in ('old', 'fixed'):
                if {k:v['digest'] for k,v in r[arm].items()} != base:
                    raise ValueError(f'IR output mismatch in {mode}/{arm}')
        comparisons = {}
        for arm in ('old', 'fixed'):
            a, b = by_arm[arm], by_arm['base']
            ratio = lambda left, right: statistics.median(x/y for x,y in zip(left,right))
            comparisons[arm] = {
                'small_total_ratio': ratio(a['small_total_ms'], b['small_total_ms']) if mode == 'mixed' else None,
                'large_ratios': {k:ratio(a['large_ms'][k], b['large_ms'][k]) for k in large},
            }
        output[mode] = {'samples':by_arm, 'paired_median_ratios':comparisons}
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    repo = args.repo.resolve(strict=True)
    out = args.out.resolve()
    if out.is_relative_to(repo):
        raise ValueError('keep synthetic inputs and output outside source checkout')
    out.mkdir(parents=True, exist_ok=False)
    corpus = out/'corpus'
    corpus.mkdir()
    env = {k:v for k,v in os.environ.items() if not k.startswith(('AUDIT_', 'VICTORY_', 'BENCH_'))}
    env['CARGO_TERM_COLOR'] = 'never'
    replay_code = Path(__file__).with_name('ir_mixed_replay.rs').read_text(encoding='utf-8')
    worktrees, binaries = {}, {}
    try:
        for arm, revision in REVISIONS.items():
            run(['git','fetch','--no-tags','origin',revision], repo, env)
            worktrees[arm] = checkout = out/arm
            run(['git','worktree','add','--detach',checkout,revision], repo, env)
            if run(['git','rev-parse','HEAD'], checkout, env, capture=True) != revision:
                raise RuntimeError('checkout revision mismatch')
            source = checkout/SOURCE
            original = source.read_text(encoding='utf-8')
            arm_env = dict(env, CARGO_TARGET_DIR=str(out/('target-'+arm)))
            if arm == 'base':
                if original.count(ANCHOR) != 1:
                    raise ValueError('unexpected build signature')
                source.write_text(original.replace(ANCHOR, ANCHOR+HOOK), encoding='utf-8')
                # Only the existing library tests generate inputs. No title files are supplied.
                # This known device-dependent test failed on main in the original review.
                run(['cargo','test','--locked','--release','-p','victory-shader','--lib',
                     '--','--test-threads=1','--skip','a_reused_descriptor_register_read_only_behind_its_flag'],
                    checkout, dict(arm_env, AUDIT_COLLECT_CORPUS=str(corpus)))
            source.write_text(original+'\n'+replay_code, encoding='utf-8')
            binaries[arm] = build_test(checkout, arm_env)
        paths = sorted(corpus.glob('*.bin'))
        if not 100 < len(paths) <= 20000 or sum(p.stat().st_size for p in paths) > 256*1024*1024:
            raise ValueError('unexpected corpus size')
        large = []
        for reverse in (True, False):
            matches = [p.stem for p in paths if p.read_bytes() == diamond(reverse)]
            if len(matches) != 1:
                raise ValueError('missing exact 4096-layer diamond fixture')
            large.append(matches[0])
        rounds = {'mixed': [], 'large_only': []}
        # Six permutations balance process order across all three revisions.
        for index, order in enumerate(itertools.permutations(REVISIONS)):
            for mode in ('mixed','large_only') if index % 2 == 0 else ('large_only','mixed'):
                row = {}
                for arm in order:
                    row[arm] = replay(binaries[arm], worktrees[arm], env, corpus, large, mode)
                rounds[mode].append(row)
        summary = summarize(rounds, large)
        report = {'status':'complete', 'scope':'synthetic CPU IR build, not gameplay',
                  'revisions':REVISIONS, 'corpus_count':len(paths),
                  'corpus_sha256':hashlib.sha256(''.join(p.stem for p in paths).encode()).hexdigest(),
                  'large_ids':large, 'rounds':6, 'ir_output_parity':True,
                  'results':summary}
        (out/'report.json').write_text(json.dumps(report,indent=2,allow_nan=False)+'\n',encoding='utf-8')
        print(json.dumps(report,indent=2,allow_nan=False))
    finally:
        for checkout in worktrees.values():
            if checkout.exists():
                subprocess.run(['git','worktree','remove','--force',str(checkout)],cwd=repo,env=env,check=False)


if __name__ == '__main__':
    main()
