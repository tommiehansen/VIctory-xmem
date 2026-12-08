#!/usr/bin/env python3
"""Offline placebo audit of fixed A/A data. Never qualify A/B from placebo labels."""
import argparse
import importlib.util
import itertools
import json
import pathlib
import sys
import unittest

METRICS = ("wall_ns","p50","p95","prep_us","announce_ns","pack_us","gpu_interval_us")
REQUIRED = ("wall_ns","p50","p95","prep_us")


def load_assessor(path):
	spec = importlib.util.spec_from_file_location("legacy",path)
	m = importlib.util.module_from_spec(spec)
	spec.loader.exec_module(m)
	return m


def audit(m, controls):
	# Each original four-process block stays intact. Enumerate all balanced
	# placebo assignments within each block; no cross-run mixing or selection.
	# This is a finite sensitivity audit, not an independence or p-value claim.
	counts = {"regression":0,"inconclusive":0,"non-regressed":0}
	per_metric = {f"{kind}/{name}": {k:0 for k in counts} for kind in m.SCENARIOS for name in METRICS}
	choices = list(itertools.combinations(range(4),2))
	for left,right in itertools.product(choices,repeat=2):
		ordered=[]
		for offset,picked in ((0,left),(4,right)):
			a=iter([controls[offset+i] for i in range(4) if i not in picked])
			b=iter([controls[offset+i] for i in picked])
			ordered.extend(next(a) if mode=="baseline" else next(b) for mode in m.ORDER[offset:offset+4])
		_,decision=m.report(ordered)
		counts[decision]+=1
		for kind in m.SCENARIOS:
			for name in METRICS:
				_,_,verdict=m.assess([x[kind] for x in ordered],name)
				per_metric[f"{kind}/{name}"][verdict]+=1
	assert sum(counts.values())==36
	return counts,per_metric


def main():
	p=argparse.ArgumentParser()
	p.add_argument("--assessor",type=pathlib.Path,required=True)
	p.add_argument("--logs",type=pathlib.Path,required=True)
	p.add_argument("--output",type=pathlib.Path,required=True)
	a=p.parse_args()
	m=load_assessor(a.assessor)
	controls=[m.load_block(a.logs/f"dr15-control-{i}.log","baseline") for i in range(8)]
	ab=[m.load_block(a.logs/f"dr15-replay-{i}.log",mode) for i,mode in enumerate(m.ORDER)]
	_,original=m.report(ab)
	assert original=="regression", "immutable original verdict mismatch"
	counts,metrics=audit(m,controls)
	_,aa=m.report(controls)
	result={"original_ab":original,"original_aa_as_gate":aa,"placebo_assignments":36,"decisions":counts,"per_metric":metrics,
	        "release_qualified":False,"interpretation":"All placebo arms use the identical baseline executable. Counts are sensitivity of this observed finite sample to balanced labels, not a population false-positive rate."}
	a.output.write_text(json.dumps(result,indent=2)+"\n")
	print(json.dumps(result,indent=2))
	return 0


if __name__=="__main__":
	sys.exit(main())
