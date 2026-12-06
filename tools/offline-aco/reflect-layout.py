#!/usr/bin/env python3
"""Strict compile-only SPIR-V descriptor reflection, no GPU execution."""
import re, sys
from pathlib import Path
from collections import defaultdict

def reflect(path, stage):
    defs, deco, members = {}, defaultdict(dict), defaultdict(dict)
    for line in Path(path).read_text().splitlines():
        p = line.split()
        if not p or p[0].startswith(';'):
            continue
        if p[0] == 'OpDecorate':
            deco[p[1]][p[2]] = p[3:]
        elif p[0] == 'OpMemberDecorate':
            members[p[1]][int(p[2]), p[3]] = p[4:]
        elif len(p)>2 and p[1]=='=':
            defs[p[0]]=p[2:]
    def size(t):
        op,*a=defs[t]
        if op in ('OpTypeInt','OpTypeFloat'): return int(a[0])//8
        if op=='OpTypeVector': return size(a[0])*int(a[1])
        if op=='OpTypeArray':
            return int(deco[t]['ArrayStride'][0])*int(defs[a[1]][2])
        if op=='OpTypeStruct':
            return max((int(members[t][i,'Offset'][0])+size(v) for i,v in enumerate(a)),default=0)
        raise ValueError(('unsupported push constant type',t,op))
    found, push, remap = {},0,{}
    for v,d in defs.items():
        if d[0]!='OpVariable': continue
        ptr, storage = d[1:3]
        t=defs[ptr][2]
        if storage=='PushConstant':
            push=max(push,size(t))
            continue
        if 'DescriptorSet' not in deco[v] and 'Binding' not in deco[v]: continue
        key=(int(deco[v]['DescriptorSet'][0]),int(deco[v]['Binding'][0]))
        count=1
        while defs[t][0] in ('OpTypeArray','OpTypeRuntimeArray'):
            op,*args=defs[t]
            count*=16 if op=='OpTypeRuntimeArray' else int(defs[args[1]][2])
            t=args[0]
        op,*args=defs[t]
        if op=='OpTypeSampler': kind=0
        elif op=='OpTypeSampledImage': kind=1
        elif op=='OpTypeImage':
            dim,sampled=args[1],args[5]
            assert sampled in ('1','2'), (v,defs[t])
            kind= (4 if sampled=='1' else 5) if dim=='Buffer' else (2 if sampled=='1' else 3)
        elif op=='OpTypeStruct':
            if storage=='StorageBuffer' or 'BufferBlock' in deco[t]: kind=7
            elif storage=='Uniform' and 'Block' in deco[t]: kind=6
            else: raise ValueError((v,storage,defs[t],deco[t]))
        else: raise ValueError((v,defs[t]))
        # The standalone DXIL CLI puts the global heap and ordinary CBV
        # at (0,0). Vulkan requires distinct bindings for unlike types.
        # Apply the same deterministic mapping to every arm and stage.
        key=(key[0],key[1]*16+kind)
        remap[v]=key[1]
        assert key not in found or found[key][:2]==(kind,count), (key,found[key],kind,count)
        found[key]=(kind,count,stage)
    lines=Path(path).read_text().splitlines()
    for i,line in enumerate(lines):
        p=line.split()
        if len(p)==4 and p[0]=='OpDecorate' and p[2]=='Binding' and p[1] in remap:
            lines[i]=f'OpDecorate {p[1]} Binding {remap[p[1]]}'
    Path(str(path)+'.mapped').write_text('\n'.join(lines)+'\n')
    return found,push

def main():
    combined={}
    push=0
    for path,stage in [(sys.argv[1],128),(sys.argv[2],16)]:
        found,p=reflect(path,stage); push=max(push,p)
        for k,(kind,count,flags) in found.items():
            if k in combined:
                prev=combined[k]; assert prev[0]==kind,(k,prev,kind)
                combined[k]=(kind,max(prev[1],count),prev[2]|flags)
            else: combined[k]=(kind,count,flags)
    Path(sys.argv[3]).write_text(''.join(f'{s} {b} {t} {n} {f}\n' for (s,b),(t,n,f) in sorted(combined.items())))
    print((push+3)//4*4)

if __name__=='__main__': main()
