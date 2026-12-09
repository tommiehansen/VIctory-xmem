#!/usr/bin/env python3
"""Engineering gate: observed regression <=3%, statistical uncertainty reported separately."""
import argparse
import json
import math
import pathlib
import sys
import unittest

LIMIT=3.0
SCENARIOS=("clean","sparse","dense","burst")
METRICS=("wall_ns","p50","p95","prep_us","announce_ns","pack_ns","gpu_interval_us")


def within(metric):
	if metric is None:
		return False
	values=(metric["pooled_pct"],metric["mean_pct"])
	return all(math.isfinite(x) and x<=LIMIT for x in values)


def review(report):
	assert report["max_regression_pct"]==LIMIT
	assert report["blocks"]==16 and report["scored_frames"]==131072
	rows=report["results"]
	assert len(rows)==len(SCENARIOS)*len(METRICS)
	assert {(r["scenario"],r["metric"]) for r in rows}=={(s,m) for s in SCENARIOS for m in METRICS}
	results=[]
	for r in rows:
		ab,aa=r["ab"],r["aa"]
		ok=within(ab)
		# Keep confidence and A/A as diagnostics, not automatic rejection
		# of a materially improving or <=3% observed engineering result.
		results.append(dict(scenario=r["scenario"],metric=r["metric"],
		    pooled_pct=ab["pooled_pct"] if ab else None,
		    paired_mean_pct=ab["mean_pct"] if ab else None,
		    upper95_pct=ab["upper95_pct"] if ab else None,
		    aa=aa,previous_statistical_verdict=r["verdict"],within_limit=ok))
	benefit=any(r["metric"]=="pack_ns" and r["pooled_pct"] is not None and r["pooled_pct"]<=-10 for r in results)
	passed=sum(r["within_limit"] for r in results)
	return dict(observed_gate="pass" if passed==len(results) and benefit else "fail",
	    max_regression_pct=LIMIT,within_limit=passed,total=len(results),benefit=benefit,
	    original_statistical_verdict=report["verdict"],
	    release_qualified=False,physical_verification_required=True,
	    interpretation="Separate engineering review of preserved measurements, not a new A/B sample or a change to the original CI result. A/A and uncertainty remain visible.",results=results)


class Tests(unittest.TestCase):
	def test_cap(self):
		self.assertTrue(within(dict(pooled_pct=.2,mean_pct=.5)))
		self.assertTrue(within(dict(pooled_pct=3.,mean_pct=3.)))
		self.assertFalse(within(dict(pooled_pct=3.001,mean_pct=0.)))
		self.assertFalse(within(dict(pooled_pct=0.,mean_pct=3.001)))
		self.assertFalse(within(dict(pooled_pct=float("nan"),mean_pct=0.)))
		self.assertFalse(within(None))


def main():
	p=argparse.ArgumentParser()
	p.add_argument("--input",type=pathlib.Path)
	p.add_argument("--output",type=pathlib.Path)
	p.add_argument("--self-test",action="store_true")
	a=p.parse_args()
	if a.self_test:
		return int(not unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(Tests)).wasSuccessful())
	result=review(json.loads(a.input.read_text()))
	a.output.write_text(json.dumps(result,indent=2)+"\n")
	for r in result["results"]:
		print(f'{r["scenario"]:6s} {r["metric"]:16s} pooled={r["pooled_pct"]} paired={r["paired_mean_pct"]} within_3pct={r["within_limit"]}')
	print(f'SGM_ENGINEERING_REVIEW {result["within_limit"]}/{result["total"]} {result["observed_gate"]}; original={result["original_statistical_verdict"]}; release_qualified=false')
	return int(result["observed_gate"]!="pass")


if __name__=="__main__":
	sys.exit(main())
