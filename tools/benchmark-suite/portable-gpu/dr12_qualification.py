"""Independent DR XII evidence validation. Never executes supplied code."""
import argparse
import hashlib
import itertools
import json
import re
import statistics
from pathlib import Path

FAMILIES = {
	"resource_abi": ("static", "dynamic", "descriptor_rewrite", "alias_lifetime", "dirty_update", "fallback"),
	"gpu_memory_architecture": ("streaming", "alias_lifetime", "dirty_update", "eviction", "rt_pressure", "fallback"),
	"render_graph": ("compute", "mesh", "depth", "rt", "intervening_hazard", "fallback"),
	"combined": ("streaming_rt", "descriptor_churn", "memory_pressure", "fallback"),
}
TIMES = ("prepare_ns", "record_ns", "submit_wait_ns", "retire_ns", "total_ns")
COUNTERS = ("activation_mask", "fallback", "read_bytes", "write_bytes", "copy_bytes",
	"barriers", "submissions", "descriptor_updates", "resident_peak_bytes",
	"resident_end_bytes", "budget_bytes", "gtt_peak_bytes", "evictions",
	"faults", "live_objects_end", "device_errors", "oom")
ISA = ("instructions", "code_bytes", "sgprs", "vgprs", "sgpr_spills",
	"vgpr_spills", "lds_bytes", "scratch_bytes", "subgroups_per_simd")
TARGETS = ("navi31", "gfx1200", "gfx1201")
SHA = re.compile(r"[0-9a-f]{40}")
DIGEST = re.compile(r"[0-9a-f]{64}")

def require(ok, message):
	if not ok:
		raise ValueError(message)

def uint(x, name):
	require(type(x) is int and x >= 0, f"invalid {name}")
	return x

def artifact(root, name):
	path = (root / name).resolve()
	require(path.is_relative_to(root) and path.is_file(), f"missing/invalid evidence: {name}")
	return hashlib.sha256(path.read_bytes()).hexdigest()

def validate(bundle, root):
	root = Path(root).resolve()
	m = bundle["manifest"]
	require(m["version"] == 1, "unsupported contract")
	family = m["family"]
	require(family in FAMILIES, "unknown family")
	for key in ("baseline", "candidate", "harness", "mesa", "vkd3d", "converter", "oracle_source"):
		require(isinstance(m[key], str) and SHA.fullmatch(m[key]), f"invalid {key}")
	require(m["baseline"] != m["candidate"] and m["oracle_source"] != m["candidate"], "distinct revisions and oracle required")
	require(m["oracle_origin"] in ("cpu_reference", "original_capture"), "independent oracle required")
	for key in ("production_entry", "runtime", "adapter_id", "driver"):
		require(isinstance(m[key], str) and m[key], f"missing {key}")
	mode = m["mode"]
	require(mode in ("cpu", "software", "physical_amd"), "unknown mode")
	if mode == "physical_amd":
		require(m["vendor_id"] == 0x1002 and not m["software_adapter"], "physical AMD required")
		require(m["runtime"] in ("linux_radv_vkd3d", "native_windows_amd_um", "native_vulkan_radv"), "explicit runtime required")
		require(m["adapter_id"] == m["paired_adapter_id"], "adapter identity mismatch")
	blocks = m["blocks"]
	require(blocks in (4,8), "need 4 or 8 blocks")
	arms = tuple(range(8 if family == "combined" else 2))
	cases = set(itertools.product(FAMILIES[family], ("cold","warm")))
	rows, workload = {}, {}
	for row in bundle["samples"]:
		case = (row["case"], row["phase"])
		block,pos,arm = (uint(row[k],k) for k in ("block","pos","arm"))
		order = arms + arms[::-1] if block%2==0 else arms[::-1]+arms
		key = (*case,block,pos)
		require(case in cases and block<blocks and pos<len(order) and order[pos]==arm and key not in rows, f"unmatched/duplicate sample {key}")
		require(row["revision"] == (m["baseline"] if arm==0 else m["candidate"]), "stale sample")
		require(row["adapter_id"]==m["adapter_id"] and row["production_entry"]==m["production_entry"], "runtime/production entry mismatch")
		require(DIGEST.fullmatch(row["input_sha256"]) and DIGEST.fullmatch(row["config_sha256"]), "input/config identity missing")
		require(row["oracle"]!=row["output"], "oracle aliases output")
		oracle=artifact(root,row["oracle"])
		require(artifact(root,row["output"])==oracle, f"wrong output {key}")
		require(uint(row["operations"],"operations")>0,"empty workload")
		invariant=(row["input_sha256"],row["config_sha256"],oracle,row["operations"])
		require(workload.setdefault(case,invariant)==invariant,"unmatched workload")
		c=row["counters"]
		for k in COUNTERS: uint(c[k],k)
		require(c["oom"]==c["device_errors"]==0,"OOM/device error")
		require(c["live_objects_end"]==row["expected_live_objects_end"],"retirement mismatch")
		require(c["activation_mask"]==(0 if row["case"]=="fallback" else arm),"missing/unexpected feature activation")
		if row["case"]=="fallback": require(c["fallback"]>0,"missing fallback")
		require(c["resident_peak_bytes"]>=c["resident_end_bytes"],"invalid residency accounting")
		t=row["timing"]
		for k in TIMES: uint(t[k],k)
		require(t["total_ns"]>0 and t["total_ns"]>=max(t[k] for k in TIMES[:-1]),"invalid total lifecycle time")
		if mode=="physical_amd": require(uint(t["gpu_ns"],"gpu_ns")>0,"missing GPU timestamp")
		else: require("gpu_ns" not in t,"software cannot claim physical GPU time")
		rows[key]=row
	require(set(rows)=={(*case,b,p) for case in cases for b in range(blocks) for p in range(len(arms)*2)},"incomplete workload matrix")
	compiler={}
	for row in bundle["compiler"]:
		k=(row["case"],row["target"],row["wave"],row["arm"])
		require(k[0] in FAMILIES[family] and k[1] in TARGETS and k[2] in (32,64) and k[3] in arms and k not in compiler,"invalid compiler identity")
		require(row["revision"]==(m["baseline"] if k[3]==0 else m["candidate"]),"stale compiler revision")
		require(DIGEST.fullmatch(row["input_sha256"]) and artifact(root,row["isa_file"])==row["isa_sha256"],"missing final ISA")
		for stat in ISA: uint(row["stats"][stat],stat)
		require(row["stats"]["instructions"]>0 and row["stats"]["code_bytes"]>0,"empty ISA")
		compiler[k]=row
	require(set(compiler)==set(itertools.product(FAMILIES[family],TARGETS,(32,64),arms)),"incomplete AMD compiler matrix")
	for c,t,w in itertools.product(FAMILIES[family],TARGETS,(32,64)):
		require(len({compiler[c,t,w,a]["input_sha256"] for a in arms})==1,"compiler input differs")
	report=[]
	for case,phase in sorted(cases):
		for metric in TIMES+COUNTERS+(("gpu_ns",) if mode=="physical_amd" else ()):
			values={a:[] for a in arms}
			for b in range(blocks):
				for arm in arms:
					selected=[r for (c,p,block,pos),r in rows.items() if (c,p,block)==(case,phase,b) and r["arm"]==arm]
					require(len(selected)==2,"invalid paired block")
					values[arm].append(statistics.median(r["timing"].get(metric,r["counters"].get(metric)) for r in selected))
			for arm in arms[1:]:
				x,y=values[0],values[arm]
				d=[100*(v/u-1) for u,v in zip(x,y) if u>0]
				report.append(dict(case=case,phase=phase,metric=metric,arm=arm,
					baseline_median=statistics.median(x),candidate_median=statistics.median(y),
					paired_delta_pct=statistics.median(d) if len(d)==blocks else None,
					paired_range_pct=[min(d),max(d)] if len(d)==blocks else None,
					wins=sum(v<u for u,v in zip(x,y))))
	return dict(manifest=m,sample_count=len(rows),compiler_count=len(compiler),
		status="evidence_complete_not_profitability_verdict",comparisons=report,
		compiler=[dict(case=c,target=t,wave=w,arm=a,baseline=compiler[c,t,w,0]["stats"],candidate=compiler[c,t,w,a]["stats"]) for c,t,w,a in sorted(compiler) if a])

def main():
	p=argparse.ArgumentParser()
	p.add_argument("bundle",type=Path)
	p.add_argument("--out",type=Path,required=True)
	args=p.parse_args()
	report=validate(json.loads(args.bundle.read_text()),args.bundle.resolve().parent)
	args.out.write_text(json.dumps(report,indent=2)+"\n")
	print(f"DR12_EVIDENCE family={report['manifest']['family']} samples={report['sample_count']} compiler={report['compiler_count']} status={report['status']}")

if __name__=="__main__":
	main()
