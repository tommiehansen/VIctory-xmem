import hashlib
import itertools
import tempfile
import unittest
from pathlib import Path
from dr12_qualification import validate,FAMILIES,COUNTERS,TIMES,ISA,TARGETS

class Contract(unittest.TestCase):
	def setUp(self):
		self.tmp=tempfile.TemporaryDirectory()
		self.addCleanup(self.tmp.cleanup)
		self.root=Path(self.tmp.name)
		for name in ("oracle.bin","output.bin","isa.txt"):
			(self.root/name).write_bytes(b"synthetic contract fixture")
		self.sha=hashlib.sha256(b"synthetic contract fixture").hexdigest()
	def fixture(self,family="resource_abi"):
		m=dict(version=1,family=family,baseline="a"*40,candidate="b"*40,harness="c"*40,
			mesa="d"*40,vkd3d="e"*40,converter="f"*40,oracle_source="0"*40,
			oracle_origin="cpu_reference",production_entry="fixture::entry",runtime="warp",
			adapter_id="fixture",driver="fixture",mode="software",blocks=4)
		arms=tuple(range(8 if family=="combined" else 2))
		rows=[]
		for case,phase,b in itertools.product(FAMILIES[family],("cold","warm"),range(4)):
			order=arms+arms[::-1] if b%2==0 else arms[::-1]+arms
			for pos,arm in enumerate(order):
				counters=dict.fromkeys(COUNTERS,0)
				counters["activation_mask"]=arm if case!="fallback" else 0
				counters["fallback"]=int(case=="fallback")
				rows.append(dict(case=case,phase=phase,block=b,pos=pos,arm=arm,
					revision=m["candidate"] if arm else m["baseline"],adapter_id="fixture",production_entry=m["production_entry"],
					input_sha256="1"*64,config_sha256="2"*64,oracle="oracle.bin",output="output.bin",operations=1,
					expected_live_objects_end=0,counters=counters,timing=dict.fromkeys(TIMES,100-arm)))
		compiler=[dict(case=c,target=t,wave=w,arm=a,revision=m["candidate"] if a else m["baseline"],
			input_sha256="3"*64,isa_file="isa.txt",isa_sha256=self.sha,stats=dict.fromkeys(ISA,1))
			for c,t,w,a in itertools.product(FAMILIES[family],TARGETS,(32,64),arms)]
		return dict(manifest=m,samples=rows,compiler=compiler)
	def test_all_matrices(self):
		for family in FAMILIES:
			b=self.fixture(family)
			r=validate(b,self.root)
			self.assertEqual(r["status"],"evidence_complete_not_profitability_verdict")
			self.assertEqual(r["sample_count"],len(b["samples"]))
	def test_missing_duplicate_stale(self):
		for kind in ("missing","duplicate","stale"):
			b=self.fixture()
			if kind=="missing": b["samples"].pop()
			elif kind=="duplicate": b["samples"].append(b["samples"][0])
			else: b["samples"][0]["revision"]="f"*40
			with self.assertRaises(ValueError): validate(b,self.root)
	def test_activation_and_wrong_output(self):
		b=self.fixture()
		next(r for r in b["samples"] if r["arm"]==1 and r["case"]!="fallback")["counters"]["activation_mask"]=0
		with self.assertRaises(ValueError): validate(b,self.root)
		b=self.fixture()
		(self.root/"output.bin").write_bytes(b"incorrect")
		with self.assertRaises(ValueError): validate(b,self.root)
	def test_compiler_and_physical_gate(self):
		b=self.fixture()
		b["compiler"].pop()
		with self.assertRaises(ValueError): validate(b,self.root)
		b=self.fixture()
		b["manifest"].update(mode="physical_amd",vendor_id=0x1002,software_adapter=True)
		with self.assertRaises(ValueError): validate(b,self.root)
	def test_memory_failure(self):
		for key in ("oom","device_errors","live_objects_end"):
			b=self.fixture()
			b["samples"][0]["counters"][key]=1
			with self.assertRaises(ValueError): validate(b,self.root)
	def test_software_gpu_time_forbidden(self):
		b=self.fixture()
		b["samples"][0]["timing"]["gpu_ns"]=1
		with self.assertRaises(ValueError): validate(b,self.root)

if __name__=="__main__":
	unittest.main()
