import unittest
from continuous_pr import coverage_audit, plan, route_key, job_identity, proof_identity, LEGACY_VERIFIED, FORK, UPSTREAM


def pr(n, head="a", base="b", title="perf(gpu): test"):
	return {"number":n,"title":title,"state":"open","user":{"login":"tommiehansen"},
		"head":{"sha":head*40,"repo":{"full_name":FORK}},
		"base":{"sha":base*40,"repo":{"full_name":UPSTREAM}}}


class Discovery(unittest.TestCase):
	def test_targeted_missing_coverage(self):
		rows,pending=plan([pr(352),pr(356),pr(381),pr(646),pr(408)],{},20)
		self.assertEqual(pending,4)
		self.assertEqual({(r["pr"],r["mode"]) for r in rows},{(352,"native"),(356,"native"),(381,"native"),(646,"native")})

	def test_bespoke_bc7_thin_and_mesh_handover(self):
		rows,pending=plan([pr(565),pr(599),pr(586),pr(606),pr(664)],{},20)
		self.assertEqual(pending,2)
		self.assertEqual({(r['pr'],r['mode']) for r in rows},{(565,'native'),(599,'native')})

	def test_completed_compiler_physical_only_gates(self):
		for head in ("a", "c"):
			rows, pending = plan([pr(664, head=head), pr(670, head=head), pr(672, head=head)], {}, 20)
			self.assertEqual((rows, pending), ([], 0))

	def test_explicit_non_generic_gates(self):
		rows,pending=plan([pr(408),pr(606),pr(617),pr(663,title="Diagnostics: mesh costs"),pr(601)],{},20)
		self.assertEqual(pending,3)
		self.assertEqual({r["pr"] for r in rows},{601,663})

	def test_licm_park_and_binder_native_route(self):
		rows, pending = plan([pr(598),pr(601)],{},20)
		self.assertEqual(pending,2)
		self.assertEqual({(r['pr'],r['mode']) for r in rows},{(601,'cpu'),(601,'native')})

	def test_new_handover_and_parked(self):
		rows, pending = plan([pr(650),pr(652),pr(655),pr(656),pr(653,title="feat: Vulkan")],{},20)
		self.assertEqual(pending,5)
		self.assertEqual({(r["pr"],r["mode"]) for r in rows},
			{(655,"cpu"),(655,"native"),(656,"software"),(656,"native"),(653,"native")})

	def test_changed_head_and_base_requeue(self):
		key = route_key(217,"a"*40,"b"*40,"cpu")
		history = {(217,"cpu",key):[(10,"success")]}
		self.assertEqual(plan([pr(217)],history,8)[1],0)
		self.assertEqual(plan([pr(217,head="c")],history,8)[1],1)
		self.assertEqual(plan([pr(217,base="d")],history,8)[1],1)

	def test_fairness_after_changed_revision(self):
		key = route_key(655,"a"*40,"b"*40,"cpu")
		history = {(655,"cpu",key):[(10,"failure")]}
		rows,_ = plan([pr(655,head="c"),pr(217)],history,2)
		self.assertEqual([(r["pr"],r["mode"]) for r in rows],[(655,"native"),(217,"cpu")])

	def test_identity(self):
		key=route_key(651,"a"*40,"b"*40,"native")
		self.assertEqual(job_identity(f"compare #651 native {key}"),(651,"native",key))
		self.assertEqual(job_identity(f"compare #651 {'a'*40} {'b'*40} native"),(651,"native",key))
		self.assertIsNone(job_identity("compare (truncated...)"))

	def test_latest_handovers(self):
		rows, pending = plan([pr(657),pr(659),pr(660)],{},20)
		self.assertEqual(pending,6)
		self.assertEqual({(r["pr"],r["mode"]) for r in rows},
			{(657,"cpu"),(657,"native"),(659,"cpu"),(659,"native"),(660,"software"),(660,"native")})

	def test_qualification_marker(self):
		key=route_key(217,"a"*40,"b"*40,"cpu")
		self.assertEqual(proof_identity(f"qualified-route-217-cpu-{key}"),(217,"cpu",key))
		self.assertIsNone(proof_identity(f"pr-217-{key}-cpu"))
		self.assertEqual(plan([pr(217)],{(217,"cpu",key):[(123,"success")]},8)[1],0)

	def test_migrated_success_is_exact(self):
		n, head, base, mode=LEGACY_VERIFIED[0]
		p=pr(n);p["head"]["sha"]=head;p["base"]["sha"]=base
		history={(n,mode,route_key(n,head,base,mode)):[(47590692671,"success")]}
		self.assertEqual(plan([p],history,8)[1],0)
		p["base"]["sha"]="c"*40
		self.assertEqual(plan([p],history,8)[1],1)

	def test_architecture_routes_not_generic(self):
		p=pr(777,title="perf(gpu): hardware-native resource ABI")
		self.assertEqual(plan([p],{},8)[1],0)
		self.assertEqual(coverage_audit([p],{})[0]["state"],"missing_targeted_dr12_route")

	def test_full_audit_separate_from_dedup(self):
		rows=coverage_audit([pr(402),pr(672),pr(217),pr(999,title="fix: a fix")],{})
		self.assertEqual(len(rows),4)
		self.assertEqual({r["pr"]:r["state"] for r in rows},{402:"parked",672:"targeted_gate_open",217:"route_evidence_only",999:"nonperformance_or_unclassified"})

	def test_foreign_pr_never_executes(self):
		p=pr(655);p["user"]["login"]="someone-else"
		self.assertEqual(plan([p],{},8)[1],0)


if __name__=="__main__":
	unittest.main()
