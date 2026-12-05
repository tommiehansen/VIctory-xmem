"""Bind the rejected-fixture semantic proof to every original Standard arm.

This is a scoped audit, not a bypass of the generic benchmark identity gate.
The original comparison remains unchanged. No corpus-wide or hardware claim.
"""
import argparse
import hashlib
import json
from pathlib import Path

REV = "013d6a3cb133ded9996f8c6011aff3349dbfa26e"
REPORT = "a77d27ed82230799c25120dac5a7aa3cde48f7f5ab439cb795d09ef91afc713a"
NAME = "shaders/guest_load_clusters"
CASES = {
    "rejected_overlap_dst": ("f9ec31067f84664623e0ef3e1b23d42b98fb7f09fc7e3ce992a37484eaff76bf", 19),
    "rejected_out_of_order": ("d97b6387297a63a33b09bd5756fb72a0c3a91c57a42aab5486da55f231e23be6", 26),
}

def require(ok, message):
    if not ok:
        raise ValueError(message)

def read(path):
    return json.loads(path.read_text())

def case_hashes(report):
    require(report["fingerprints"]["production_revision"] == REV, "wrong production revision")
    require(report["profile"] == "standard", "wrong profile")
    require(report["environment"]["cpu_only_flag"] and not report["environment"]["git_dirty"], "unexpected build")
    found = [b for b in report["benchmarks"] if b["name"] == NAME]
    require(len(found) == 1, "missing or repeated benchmark")
    b = found[0]
    require(b["status"] == "passed" and b["correctness_ok"] and b["extra"]["structural_valid"] == "true", "failed per-arm validation")
    hashes = {k.split("/", 1)[1]: v for k,v in b["extra"].items() if k.startswith("rejected_case/")}
    require(len(hashes) == int(b["extra"]["rejected_cases"]) == 4, "incomplete rejected set")
    return hashes

def verify(benchmark_dir, exact_dir):
    report_path = benchmark_dir / "results.json"
    require(hashlib.sha256(report_path.read_bytes()).hexdigest() == REPORT, "wrong historical report bytes")
    report = read(report_path)
    require(report["compatible"] and report["interleaved"] and report["rounds"] == 16, "incomplete comparison")
    require(report["schedule"] == list("ABBA") * 8, "wrong schedule")
    require(set(report["baseline_env"]) == {"VICTORY_REUSE_GUEST_PAGES=0","VICTORY_CLUSTER_GUEST_LOADS=0"}, "wrong baseline flags")
    require(set(report["candidate_env"]) == {"VICTORY_REUSE_GUEST_PAGES=1","VICTORY_CLUSTER_GUEST_LOADS=0"}, "wrong candidate flags")
    base, cand = [case_hashes(report[k]) for k in ("baseline","candidate")]
    require(base.keys() == cand.keys(), "different case sets")
    changed = {k for k in base if base[k] != cand[k]}
    require(changed == CASES.keys(), "unexpected rejected-case divergence")
    failures = [d for d in report["deltas"] if d["classification"] == "Failed correctness validation"]
    require(len(failures) == 1 and failures[0]["name"] == NAME and failures[0]["equivalence"] == "diverged", "unrelated correctness failure")
    arms = list((benchmark_dir/"checkpoints").glob("*/*.json"))
    require(len(arms) == 32, "missing raw Standard arms")
    for block in range(8):
        for pos, arm in enumerate("ABBA"):
            paths = [p for p in arms if p.name == f"b{block}_s{pos}_{arm}.json"]
            require(len(paths) == 1, "missing or duplicate arm")
            require(case_hashes(read(paths[0])) == (base if arm == "A" else cand), "raw case digest mismatch")

    exact = read(exact_dir/"validation.json")
    require(exact["status"] == "passed" and exact["revision"] == REV, "exact audit failed")
    require(exact["fixture_source"] == "b07a5a6bf35fae41b55209bcfd55d6ffeb0e568b", "wrong fixture source")
    require(exact["switches"] == {"base":"0","candidate":"1","cluster":"0"}, "wrong exact switches")
    require(exact["cases"].keys() == CASES.keys(), "incomplete oracle cases")
    for name, (guest, expected) in CASES.items():
        proof = exact["cases"][name]
        require(proof["guest_sha256"] == guest and proof["oracle_value"] == expected, "wrong fixture input or oracle")
        require(proof["status"] == "passed" and proof["verified_raw_arms"] == 4 and proof["execution"] == "software_execution", "incomplete oracle")
        require(proof["hashes"]["base"]["dxil_blake3"] == base[name] and proof["hashes"]["candidate"]["dxil_blake3"] == cand[name], "different DXIL from Standard")
        raw = read(exact_dir/name/"execution/results.json")
        identity = raw["identity"]
        require(identity["base_revision"] == identity["candidate_revision"] == REV, "wrong execution revision")
        require(identity["fixture_sha256"] == proof["manifest_sha256"] and identity["data_sha256"] == proof["oracle_data_sha256"], "fixture mismatch")
        require(raw["evidence"] == "software_execution" and raw["correctness"] == "exact_bytes_against_manifest_oracle" and raw["completed_blocks"] == 1 and raw["schedule"] == ["ABBA"], "incomplete execution")
        require(len(raw["blocks"]) == 1 and len(raw["blocks"][0]) == 4, "incomplete raw oracle arms")
        outputs = {k[:-9]: v for k,v in proof["oracle_data_sha256"].items() if k.endswith("/expected")}
        require(bool(outputs), "empty output oracle")
        for arm, result in zip(("base","candidate","candidate","base"), raw["blocks"][0]):
            require(result["correctness"] == "exact_bytes" and result["output_sha256"] == outputs, "oracle output mismatch")
            require(result["shader_sha256"] == proof["hashes"][arm]["spirv_sha256"], "executed different binary")
            require(result["device_info"]["software"], "wrong backend scope")
    return {"status":"passed","scope":"rejected_fixture_semantic_gate_only","revision":REV,
            "original_benchmark_run":47517950486,"original_artifact":15932053095,
            "raw_standard_arms":32,"exact_raw_arms":8,"changed":sorted(changed),
            "unchanged":sorted(base.keys()-changed),"generic_gate_unchanged":True,
            "cpu_translation_change_pct":failures[0]["change_pct"],"hardware_performance":None}

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--benchmark", type=Path, required=True)
    p.add_argument("--exact", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    a = p.parse_args()
    verdict = verify(a.benchmark, a.exact)
    a.out.write_text(json.dumps(verdict, indent=2)+"\n")
    print(json.dumps(verdict, indent=2))

if __name__ == "__main__":
    main()
