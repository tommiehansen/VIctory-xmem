#!/usr/bin/env python3
"""Check exact diagnostic sample identities and raw timestamp envelope."""
import argparse
import collections
import pathlib
import re

def verify(text, physical):
    expected = {(p,a,c, ((False,True,True,False) if (p//2)%2==0 else (True,False,False,True))[a])
                for p in range(8) for a in range(4) for c in range(8)}
    expected_prior = {k for k in expected if k[2] in (3,5)}
    exact, prior, gpu = {}, {}, {}
    raw = collections.defaultdict(dict)
    for line in text.splitlines():
        m = re.search(r'ARRAY_SAME_(EXACT|PRIOR|GPU|RAW) pair=(\d+) arm=(\d+) case=(\d+) candidate=(true|false)(.*)$', line)
        if not m:
            assert not re.search(r'ARRAY_SAME_(EXACT|PRIOR|GPU|RAW) pair=', line), line
            continue
        kind,p,a,c,candidate,tail = m.groups()
        key = (int(p),int(a),int(c),candidate=="true")
        assert key in expected, key
        fields = dict((k,int(v)) for k,v in re.findall(r'([a-z_]+)=(\d+)',tail))
        if kind == "RAW":
            assert set(fields)=={"submission","start","end","freq"}, fields
            sub=fields["submission"]
            assert sub not in raw[key], (key,sub)
            raw[key][sub]=fields
        else:
            target={"EXACT":exact,"PRIOR":prior,"GPU":gpu}[kind]
            assert key not in target, (kind,key)
            target[key]=fields
    assert set(exact)==expected
    assert set(prior)==expected_prior
    sizes=[512*512*2*4,2048*2048*4*4,512*512*2*4,512*512*2*4,512*512*2*4,512*512*2*4,512*512*2,512*512*2]
    for key, fields in exact.items():
        assert set(fields)=={"ns","bytes"} and fields["ns"]>0 and fields["bytes"]==sizes[key[2]], (key,fields)
    for key, fields in prior.items():
        assert fields=={"bytes":sizes[key[2]]}, (key,fields)
    if not physical:
        assert not gpu and not raw
        return len(exact),len(prior),0
    assert set(gpu)==expected and set(raw)==expected
    frequencies=set()
    nraw=0
    for key,g in gpu.items():
        assert set(g)=={"ns","freq","submissions","enclosing_ns"}, (key,g)
        freq,count,wall=g["freq"],g["submissions"],g["enclosing_ns"]
        assert freq>0 and 1<=count<=1024 and g["ns"]>0 and 0<exact[key]["ns"]<=wall, (key,g)
        assert set(raw[key])==set(range(count)), (key,count)
        previous,ticks=0,0
        frequencies.add(freq)
        for i in range(count):
            row=raw[key][i]
            start,end=row["start"],row["end"]
            assert row["freq"]==freq and 0<start<end and start>=previous, (key,i,row)
            ticks+=end-start
            previous=end
        assert ticks*1_000_000_000//freq==g["ns"], (key,ticks,g)
        assert ticks*1_000_000_000<=wall*freq, (key,ticks,g)
        nraw+=count
    assert len(frequencies)==1, frequencies
    return len(exact),len(prior),nraw

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("log",type=pathlib.Path)
    parser.add_argument("--physical",action="store_true")
    args=parser.parse_args()
    text=args.log.read_text(encoding="utf-8",errors="strict")
    marker=f"physical={str(args.physical).lower()}"
    assert len([line for line in text.splitlines() if "ARRAY_ADAPTER " in line and marker in line])==1
    print("ARRAY_RAW_VERIFIED",*verify(text,args.physical))
