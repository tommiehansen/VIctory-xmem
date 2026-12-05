"""Exact switch-only #467 production compute diagnostic; no FPS or PR-wide verdict."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import time
from types import SimpleNamespace

PACKAGE = Path(__file__).resolve().parents[1] / 'benchmark-suite' / 'portable-gpu'
sys.path.insert(0, str(PACKAGE))
sys.path.insert(0, str(PACKAGE/'nextgen'))
import bench
from production_pair import verify_blake3
from setup_tools import cache_session, CONVERTER_REV

REVISION = '013d6a3cb133ded9996f8c6011aff3349dbfa26e'
FIXTURE_SOURCE = 'b07a5a6bf35fae41b55209bcfd55d6ffeb0e568b'
CASES = {'rejected_overlap_dst': 19, 'rejected_out_of_order': 26}
PAGE = 65536
FIRST_PAGE = 4 << 16


def run(argv, cwd, env, timeout=1200, capture=False):
    return subprocess.run([str(x) for x in argv], cwd=cwd, env=env, check=True,
                          timeout=timeout, text=True, stdout=subprocess.PIPE if capture else None).stdout


def read_abi(path):
    words, srvs, uavs = {}, set(), set()
    for line in path.read_text().splitlines():
        kind, *fields = line.split('\t')
        if kind in ('table', 'memory_base'):
            index, slot, dword = map(int, fields)
            if slot != 0 or dword != 0 or not 0 <= index < 32 or kind in words:
                raise ValueError('unexpected root data ABI')
            words[kind] = index
        elif kind == 'srv':
            srvs.add(int(fields[0]))
        elif kind == 'uav':
            uavs.add(int(fields[0]))
        else:
            raise ValueError('unsupported ABI')
    if set(words) != {'table','memory_base'} or len(set(words.values())) != 2:
        raise ValueError('unexpected root data layout')
    if srvs not in ({254}, {254,255}) or uavs != {253}:
        raise ValueError('unexpected root descriptors')
    return words, srvs, uavs


def oracle(folder, guest_sha, abi, expected):
    words, srvs, _ = abi
    folder.mkdir()
    # The table parameter points at raw UAV heap element 2 (32-byte descriptor).
    # Guest copy zero is the null view; copy one is the read-only payload here.
    count = ((max(words.values())+4)//4)*4
    user = [0]*count
    user[words['table']] = 2*32
    user[words['memory_base']] = 0
    payload = bytearray(b'\xA5'*PAGE)
    struct.pack_into('<II',payload,0,7,19)
    directory = bytearray((FIRST_PAGE+1)*8)
    struct.pack_into('<II',directory,FIRST_PAGE*8,1,0)
    # Each lane writes its own output dword. Overlapping destination keeps the
    # last value (19); out-of-order loads add the two values (19+7).
    before = struct.pack('<40I', *([0xA6A7A8A9]*40))
    after = struct.pack('<40I', *([expected]*32+[0xA6A7A8A9]*8))
    buffers = {'null.bin':bytes(PAGE), 'payload.bin':payload, 'uav-in.bin':before,
               'uav-expected.bin':after, 'user.bin':struct.pack(f'<{count}I',*user),
               'directory.bin':directory,'faults.bin':bytes(4096*4)}
    bindings = [
        {'set':0,'binding':0,'element':0,'type':'storage','input':'null.bin','expected':'null.bin'},
        {'set':0,'binding':0,'element':1,'type':'storage','input':'payload.bin','expected':'payload.bin'},
        {'set':0,'binding':0,'element':2,'type':'storage','input':'uav-in.bin','expected':'uav-expected.bin'},
        {'set':0,'binding':1,'type':'uniform','input':'user.bin','expected':'user.bin'},
        {'set':1,'binding':253,'type':'storage','input':'faults.bin','expected':'faults.bin'},
        {'set':1,'binding':254,'type':'storage','input':'directory.bin','expected':'directory.bin'},
    ]
    if 255 in srvs:
        buffers['strides.bin'] = struct.pack('<3I',0,4,4)
        bindings.append({'set':1,'binding':255,'type':'storage','input':'strides.bin','expected':'strides.bin'})
    for name,data in buffers.items():
        (folder/name).write_bytes(data)
    manifest = {'protocol':bench.PROTOCOL,'entry':'main','local_size':[32,1,1],
                'groups_x':1,'guest_sha256':guest_sha,'bindings':bindings,
                'oracle_description':'Exact cluster rejection fixture; every output and unchanged buffer checked.'}
    bench.atomic_json(folder/'manifest.json',manifest)
    return folder/'manifest.json', count


def compare_case(name, out, tools, env, exports, deadline):
    case=out/name;case.mkdir()
    base,cand=(exports[arm]/name for arm in ('base','candidate'))
    if (base/'guest.bin').read_bytes() != (cand/'guest.bin').read_bytes():
        raise ValueError('guest input differs between switches')
    guest_sha=bench.digest(base/'guest.bin')
    abi=read_abi(base/'abi.tsv')
    if abi!=read_abi(cand/'abi.tsv'):
        raise ValueError('host ABI differs between switches')
    manifest,count=oracle(case/'oracle',guest_sha,abi,CASES[name])
    manifest_hash=bench.digest(manifest)
    _,data_hashes=bench.validate_manifest(manifest)
    pair=case/'pair';pair.mkdir()
    hashes={}
    for arm,source in (('base',base),('candidate',cand)):
        dxil=source/'shader.dxil';shader=pair/(arm+'.spv')
        verify_blake3(dxil,(source/'dxil.blake3').read_text().strip(),deadline)
        cmd=[str(tools['converter']),'{input}','--output','{output}','--validate',
             '--ssbo-uav','--ssbo-srv','--no-bda','--root-constant','0','0','0',str(count),
             '--root-constant-inline-ubo','0','1']
        bench.convert(SimpleNamespace(dxil=dxil,out=shader,command=cmd,budget=bench.remaining(deadline,90)))
        hashes[arm]={'dxil_sha256':bench.digest(dxil),
                     'dxil_blake3':(source/'dxil.blake3').read_text().strip(),
                     'spirv_sha256':bench.digest(shader)}
    if hashes['base']['dxil_sha256']==hashes['candidate']['dxil_sha256']:
        raise ValueError('exact reported DXIL divergence did not reproduce')
    args=SimpleNamespace(runner=str(tools['runner']),mode='software',device=None,
        base=pair/'base.spv',candidate=pair/'candidate.spv',manifest=manifest,
        base_revision=REVISION,candidate_revision=REVISION,out=case/'execution',
        profile='quick',blocks=1,samples=5,warmup=2,budget=120,deadline=deadline,
        arm_timeout=30,resume=False,expected_inputs={'manifest_sha256':manifest_hash,
        'data_sha256':data_hashes,'base_sha256':hashes['base']['spirv_sha256'],
        'candidate_sha256':hashes['candidate']['spirv_sha256']})
    bench.compare(args)
    raw=json.loads((args.out/'results.json').read_text())
    if (raw.get('evidence')!='software_execution' or raw.get('correctness')!='exact_bytes_against_manifest_oracle'
            or raw.get('completed_blocks')!=1 or len(raw.get('blocks',[]))!=1 or len(raw['blocks'][0])!=4):
        raise ValueError('missing complete software execution evidence')
    # Re-read every raw arm and compare all files with independent fixture bytes.
    expected={bench.manifest_binding_key(b):data_hashes[f'{bench.manifest_binding_key(b)}/expected']
              for b in bench.validate_manifest(manifest)[0]['bindings']}
    for arm in raw['blocks'][0]:
        if arm.get('correctness')!='exact_bytes' or arm.get('output_sha256')!=expected:
            raise ValueError('raw arm differs from oracle')
        for key,digest in expected.items():
            if bench.digest(args.out/arm['artifact_dir']/(key+'.bin'))!=digest:
                raise ValueError('raw output differs from oracle')
    return {'status':'passed','guest_sha256':guest_sha,'manifest_sha256':manifest_hash,'oracle_data_sha256':data_hashes,'hashes':hashes,'verified_raw_arms':4,
            'oracle_value':CASES[name],'execution':'software_execution',
            'identical_spirv':raw['identical_spirv'],'performance_claim':None}


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,required=True)
    parser.add_argument('--tools',type=Path,required=True)
    parser.add_argument('--out',type=Path,required=True)
    args=parser.parse_args()
    repo=args.repo.resolve(strict=True);out=args.out.resolve()
    if out.is_relative_to(repo):
        raise ValueError('keep output outside source checkout')
    out.mkdir(parents=True,exist_ok=False)
    state={'status':'running','revision':REVISION,'fixture_source':FIXTURE_SOURCE,
           'switches':{'base':'0','candidate':'1','cluster':'0'},'cases':{},'performance_claim':None}
    bench.atomic_json(out/'validation.json',state)
    checkout=out/'source'
    env={k:v for k,v in os.environ.items() if not k.startswith(('BENCH_','VICTORY_'))}
    try:
        run(['git','fetch','--no-tags','origin',REVISION],repo,env)
        run(['git','worktree','add','--detach',checkout,REVISION],repo,env)
        if run(['git','rev-parse','HEAD'],checkout,env,capture=True).strip()!=REVISION:
            raise ValueError('wrong production revision')
        example=checkout/'crates/victory-shader/examples/audit_exact_467.rs'
        if example.exists():
            raise ValueError('audit example path already exists')
        example.write_bytes(Path(__file__).with_name('audit_exact_467.rs').read_bytes())
        run(['git','diff','--exit-code','HEAD','--','crates/victory-shader/src'],checkout,env)
        target=out/'target'
        build_env=dict(env,CARGO_TARGET_DIR=str(target))
        run(['cargo','build','--locked','--release','-p','victory-shader','--example','audit_exact_467'],checkout,build_env)
        binary=target/'release/examples/audit_exact_467'
        exports={}
        for arm,flag in (('base','0'),('candidate','1')):
            exports[arm]=out/arm
            run([binary,exports[arm]],checkout,dict(env,VICTORY_REUSE_GUEST_PAGES=flag,
                VICTORY_CLUSTER_GUEST_LOADS='0'),timeout=120)
        run(['git','diff','--exit-code','HEAD','--','crates/victory-shader/src'],checkout,env)
        with cache_session(args.tools,repo) as (tools,tool_env):
            old_path=os.environ.get('PATH')
            os.environ['PATH']=tool_env['PATH']
            try:
                state['converter_revision']=CONVERTER_REV
                state['converter_sha256']=bench.digest(tools['converter'])
                state['runner_sha256']=bench.digest(tools['runner'])
                for name in CASES:
                    state['cases'][name]=compare_case(name,out,tools,tool_env,exports,time.monotonic()+240)
                    bench.atomic_json(out/'validation.json',state)
            finally:
                if old_path is None:os.environ.pop('PATH',None)
                else:os.environ['PATH']=old_path
        state['status']='passed'
    except BaseException as exc:
        state.update(status='failed',reason=str(exc))
        raise
    finally:
        bench.atomic_json(out/'validation.json',state)
        print(json.dumps(state,indent=2))
        if checkout.exists():
            subprocess.run(['git','worktree','remove','--force',str(checkout)],cwd=repo,env=env,check=False)


if __name__=='__main__':
    main()
