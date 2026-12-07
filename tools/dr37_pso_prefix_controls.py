import json
import os
import re
import statistics
import subprocess

build=subprocess.run(["cargo","test","--locked","-p","victory-gpu","--release","--lib","--no-run","--message-format=json"],capture_output=True,text=True)
if build.returncode:
    print(build.stdout,build.stderr,flush=True)
    build.check_returncode()
exe=[]
for line in build.stdout.splitlines():
    try:
        row=json.loads(line)
    except ValueError:
        continue
    if row.get("reason")=="compiler-artifact" and row.get("executable") and row.get("profile",{}).get("test") and row.get("target",{}).get("name")=="victory_gpu":
        exe.append(row["executable"])
assert len(exe)==1,exe
pattern=re.compile(r"DR31_PSO_INDEPENDENT kind=(\w+) split=(true|false) legacy=(true|false) ns=(\d+) exact")
cases=["depth_mask_zero","depth_disabled","depth_write","stencil_disabled","stencil_mask_zero","stencil_keep","stencil_write"]
def run(case,split,arm,prefix):
    env=dict(os.environ,VICTORY_DR31_ARM=arm,VICTORY_DR37_PSO_TARGET=case,VICTORY_DR37_PSO_SPLIT=split,VICTORY_DR37_PSO_PREFIX=prefix)
    result=subprocess.run([exe[0],"dr31_pso_independent_arm","--nocapture","--test-threads=1"],env=env,capture_output=True,text=True)
    if result.returncode:
        print(result.stdout,result.stderr,flush=True)
        result.check_returncode()
    rows=pattern.findall(result.stdout)
    assert len(rows)==1, result.stdout
    k,s,l,ns=rows[0]
    assert (k,s,l)==(case,split,str(arm=="baseline").lower())
    return int(ns)
fail=[]
for case in cases:
    for split in ("false","true"):
        paired=[]
        aa=[]
        for pair in range(20):
            if pair%5==0:
                a,b=run(case,split,"baseline","none"),run(case,split,"baseline","none")
                target=aa
                label="AA"
            else:
                if pair%2:
                    b,a=run(case,split,"candidate","none"),run(case,split,"baseline","none")
                else:
                    a,b=run(case,split,"baseline","none"),run(case,split,"candidate","none")
                target=paired
                label="AB"
            pct=100*(b/a-1)
            target.append(pct)
            print(f"DR37_PSO_UNINSTRUMENTED_PAIR case={case} split={split} group={label} pair={pair} a_ns={a} b_ns={b} pct={pct:+.6f}",flush=True)
        assert len(paired)==16 and len(aa)==4
        med=statistics.median(paired)
        print(f"DR37_PSO_UNINSTRUMENTED_GATE case={case} split={split} pct={med:+.6f} aa={statistics.median(aa):+.6f}",flush=True)
        if med>0:
            fail.append((case,split,med))
# Factorial prefix experiment: same writable target path, different preceding
# readonly paths, then target-arm swap after an identical baseline prefix.
for split in ("false","true"):
    for pair in range(16):
        for label,arm_a,arm_b,prefix_a,prefix_b in [
            ("prefix_effect","baseline","baseline","baseline","candidate"),
            ("target_effect","baseline","candidate","baseline","baseline"),
        ]:
            if pair%2:
                b=run("stencil_write",split,arm_b,prefix_b)
                a=run("stencil_write",split,arm_a,prefix_a)
            else:
                a=run("stencil_write",split,arm_a,prefix_a)
                b=run("stencil_write",split,arm_b,prefix_b)
            print(f"DR37_PSO_FACTORIAL split={split} group={label} pair={pair} a_ns={a} b_ns={b} pct={100*(b/a-1):+.6f}",flush=True)
assert not fail,fail
