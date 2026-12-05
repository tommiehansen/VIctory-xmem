"""Release-gate tests: bad evidence must never produce a confirmed win."""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
import auto_pr
import bench
import control_fixture
from test_v4 import raw,row

class ReleaseGate(unittest.TestCase):
	def test_incomplete_schedule(self):
		r=raw([row()]);r['schedule'].pop()
		s=auto_pr.compact(r)
		self.assertEqual(s['verdict']['status'],'inconclusive')
		self.assertIn('schedule',s['rows'][0]['review_gate'])

	def test_false_timing_claim(self):
		r=raw([row()]);r['candidate']['benchmarks'][0].update(run_medians_ms=[1]*8,samples_ms=[1]*8)
		s=auto_pr.compact(r)
		self.assertEqual(s['verdict']['status'],'inconclusive')
		self.assertIn('paired change',s['rows'][0]['review_gate'])

	def test_wrong_run_median(self):
		r=raw([row()]);r['candidate']['benchmarks'][0]['samples_ms'][0]=2
		s=auto_pr.compact(r)
		self.assertIn('run medians',s['rows'][0]['review_gate'])
		self.assertEqual(s['verdict']['status'],'inconclusive')

	def test_missing_raw_correctness(self):
		r=raw([row()]);del r['candidate']['benchmarks'][0]['correctness_ok']
		self.assertEqual(auto_pr.compact(r)['verdict']['status'],'inconclusive')

	def test_mismatched_gpu_scope(self):
		r=raw([row()]);r['candidate']['benchmarks'][0]['is_gpu']=True
		self.assertEqual(auto_pr.compact(r)['verdict']['status'],'inconclusive')

	def test_inconsistent_ci_replication(self):
		r=raw([row()]);r['deltas'][0]['confidence']['blocks']=16
		self.assertEqual(auto_pr.compact(r)['verdict']['status'],'inconclusive')

	def test_false_narrow_ci(self):
		r=raw([row(delta=-10,ci=(-10.1,-9.9))]);v=[.5,.5,1.62,1.62,.5,.5,1.62,1.62]
		r['candidate']['benchmarks'][0].update(run_medians_ms=v,samples_ms=v)
		s=auto_pr.compact(r);self.assertEqual(s['verdict']['status'],'inconclusive')
		self.assertGreater(s['rows'][0]['review_ci95_pct'][1],0)

	def test_missing_delta_cannot_hide_regression(self):
		r=raw([row(),row('b','Regression',delta=10,ci=(5,15))]);r['deltas'].pop()
		self.assertEqual(auto_pr.compact(r)['verdict']['status'],'invalid')

	def test_duplicate_delta(self):
		r=raw([row()]);r['deltas'].append(r['deltas'][0])
		with self.assertRaisesRegex(ValueError,'duplicate'):auto_pr.compact(r)

	def test_one_unstable_block_is_not_hidden_by_median(self):
		b=[{'timestamp_ms':[v]} for v in (100,70,70,100)]
		bad=[{'timestamp_ms':[v]} for v in (100,70,70,140)]
		r=bench.paired_summary([b,b,b,bad],'timestamp_ms')
		self.assertEqual(r['classification'],'inconclusive_drift')

	def test_odd_alternating_schedule_is_descriptive(self):
		blocks=[[{'timestamp_ms':[v]} for v in (100,70,70,100)] if i%2==0 else [{'timestamp_ms':[v]} for v in (70,100,100,70)] for i in range(5)]
		self.assertEqual(bench.paired_summary(blocks,'timestamp_ms',balanced=True)['classification'],'inconclusive_unbalanced')

	def test_staged_inputs_modified_during_execution(self):
		with tempfile.TemporaryDirectory() as d:
			p=Path(d);(p/'i').write_bytes(b'1234');(p/'o').write_bytes(b'4321')
			m={'groups_x':1,'bindings':[{'binding':0,'type':'storage','input':str(p/'i'),'input_sha256':bench.digest(p/'i'),'expected':str(p/'o')}]}
			a=SimpleNamespace(samples=1,warmup=0,arm_timeout=1)
			def fake(*args,**kwargs):
				(p/'i').write_bytes(b'xxxx');return '{}'
			with patch.object(bench,'execute',fake):
				with self.assertRaisesRegex(ValueError,'changed during execution'):bench.run_arm('fake','s',m,{'index':0},a,p/'arm',float('inf'))

	def test_false_identical_output_claim(self):
		r=raw([row()]);r['candidate']['benchmarks'][0]['correctness_digest']='different'
		self.assertEqual(auto_pr.compact(r)['verdict']['status'],'inconclusive')

	def test_hidden_raw_correctness_error(self):
		r=raw([row(),row('b')]);r['candidate']['benchmarks'][1]['status']='failed_correctness'
		self.assertEqual(auto_pr.compact(r)['verdict']['status'],'failed')

	def test_wrong_profile_or_pr_is_rejected(self):
		with tempfile.TemporaryDirectory() as d:
			p=Path(d);binary=p/'fake';binary.write_bytes(b'fake');out=p/'out';out.mkdir()
			a=SimpleNamespace(binary=str(binary),pr=469,pr_repo='lobomfz/VIctory-xmem',cpu_only=True,base_commit=None,suite=None,no_auto_flags=False,base_env=[],cand_env=[],offline=False,quick_only=False)
			def fake(cmd,cwd,log,deadline):
				r=raw([row()],rounds=1);r['pr_info']['number']=999
				bench.atomic_json(Path(cmd[cmd.index('--out')+1])/'results.json',r);return 0
			with patch.object(auto_pr,'run_logged',fake):
				self.assertNotEqual(auto_pr.run_pr_inner(a,p,out,bench.time.monotonic()+120,{}),0)
			self.assertFalse((out/'pr-comment.md').exists())
			self.assertEqual(json.loads((out/'quick'/'ai-summary.json').read_text())['verdict']['status'],'invalid')

	def test_complete_native_wrapper_flow(self):
		with tempfile.TemporaryDirectory() as d:
			p=Path(d);binary=p/'fake';binary.write_bytes(b'fake');out=p/'out';out.mkdir()
			a=SimpleNamespace(binary=str(binary),pr=469,pr_repo='lobomfz/VIctory-xmem',cpu_only=True,base_commit=None,suite=None,no_auto_flags=False,base_env=[],cand_env=[],offline=False,quick_only=False)
			phases=[]
			def fake(cmd,cwd,log,deadline):
				profile=cmd[cmd.index('--profile')+1];phases.append(profile)
				r=raw([row()],rounds=1 if profile=='quick' else 4)
				for side in ('baseline','candidate'):r[side]['profile']=profile
				if profile=='standard':self.assertIn('--offline',cmd)
				bench.atomic_json(Path(cmd[cmd.index('--out')+1])/'results.json',r);return 0
			with patch.object(auto_pr,'run_logged',fake):
				self.assertEqual(auto_pr.run_pr_inner(a,p,out,bench.time.monotonic()+120,{}),0)
			self.assertEqual(phases,['quick','standard'])
			self.assertIn('IMPROVEMENT DETECTED',(out/'pr-comment.md').read_text())
			self.assertEqual(json.loads((out/'ai-summary.json').read_text())['status'],'complete')

	def test_native_wrapper_failed_standard_never_publishes(self):
		with tempfile.TemporaryDirectory() as d:
			p=Path(d);binary=p/'fake';binary.write_bytes(b'fake');out=p/'out';out.mkdir()
			a=SimpleNamespace(binary=str(binary),pr=469,pr_repo='lobomfz/VIctory-xmem',cpu_only=True,base_commit=None,suite=None,no_auto_flags=False,base_env=[],cand_env=[],offline=False,quick_only=False)
			def fake(cmd,cwd,log,deadline):
				profile=cmd[cmd.index('--profile')+1];r=raw([row()],rounds=1 if profile=='quick' else 4)
				for side in ('baseline','candidate'):r[side]['profile']=profile
				bench.atomic_json(Path(cmd[cmd.index('--out')+1])/'results.json',r);return 4 if profile=='standard' else 0
			with patch.object(auto_pr,'run_logged',fake):
				self.assertEqual(auto_pr.run_pr_inner(a,p,out,bench.time.monotonic()+120,{}),4)
			self.assertFalse((out/'pr-comment.md').exists())
			self.assertEqual(json.loads((out/'ai-summary.json').read_text())['status'],'standard_failed')

	def test_public_report_flags_and_limits(self):
		r=raw([row()]);r['candidate_env']=['VICTORY_TEST=1']
		s=auto_pr.compact(r);t=auto_pr.public_comment(s)
		self.assertIn('VICTORY_TEST=1',t);self.assertIn('fixed ABBA',t)


	def test_portable_orchestration_lock_is_distinct(self):
		with tempfile.TemporaryDirectory() as d:
			with patch.object(bench.tempfile,'gettempdir',return_value=d):
				with bench.renderer_lock(scope='orchestration'):
					with bench.renderer_lock():
						with self.assertRaises(RuntimeError):
							with bench.renderer_lock():pass
					with self.assertRaises(RuntimeError):
						with bench.renderer_lock(scope='orchestration'):pass

	def test_portable_wrapper_ignores_only_its_generated_export_paths(self):
		with tempfile.TemporaryDirectory() as d:
			p=Path(d);binary=p/'fake';binary.write_bytes(b'fake');out=p/'out';out.mkdir()
			a=SimpleNamespace(binary=str(binary),pr=469,pr_repo='lobomfz/VIctory-xmem',cpu_only=False,base_commit=None,suite=None,no_auto_flags=False,base_env=[],cand_env=[],offline=False,quick_only=False)
			def fake(cmd,cwd,log,deadline):
				profile=cmd[cmd.index('--profile')+1];folder=Path(cmd[cmd.index('--out')+1])
				r=raw([row()],rounds=1 if profile=='quick' else 4)
				for side,arm in (('baseline','base'),('candidate','candidate')):
					r[side]['profile']=profile
					r[side+'_env']=['BENCH_EXPORT_DXIL_DIR='+str(folder/('portable-root-uav-'+profile)/arm),'BENCH_EXPORT_DXIL_FIXTURE=portable-root_uav','VICTORY_MESH_OPT=3']
				bench.atomic_json(folder/'results.json',r);return 0
			with patch.object(auto_pr,'run_logged',fake):
				self.assertEqual(auto_pr.run_pr_inner(a,p,out,bench.time.monotonic()+120,{}),0)
			self.assertTrue((out/'pr-comment.md').is_file())
			flags=['BENCH_EXPORT_DXIL_DIR='+str(p/'external'),'BENCH_EXPORT_DXIL_FIXTURE=portable-root_uav','VICTORY_MESH_OPT=3']
			self.assertEqual(auto_pr.comparable_env(flags,out/'quick','base',[]),flags)
			generated=['BENCH_EXPORT_DXIL_DIR='+str(out/'quick'/'portable-root-uav-quick'/'base'),'BENCH_EXPORT_DXIL_FIXTURE=portable-root_uav']
			self.assertEqual(auto_pr.comparable_env(generated,out/'quick','base',generated),generated)
			self.assertNotEqual(auto_pr.comparable_env(generated+['VICTORY_MESH_OPT=0'],out/'quick','base',[]),auto_pr.comparable_env(generated+['VICTORY_MESH_OPT=3'],out/'quick','base',[]))


	def test_portable_report_keeps_fixture_scope_and_pins_evidence(self):
		with tempfile.TemporaryDirectory() as d:
			folder=Path(d);native=raw([row()]);base=native['pr_info']['base_sha'];head=native['pr_info']['head_sha']
			bench.atomic_json(folder/'results.json',native)
			root=folder/'portable-root-uav-test'/'comparison'
			(root/'comparison').mkdir(parents=True)
			(root/'base.spv').write_bytes(b'same shader');(root/'candidate.spv').write_bytes(b'same shader')
			sha=bench.digest(root/'base.spv');guest='c'*64
			device={'name':'test device','software':True};timing={'classification':'identical_spirv_control'}
			provenance={'fixture':'portable-root_uav','converter_id':'b540c8a2484eecc7c2155994c806bbd8a8706f41','guest_sha256':guest,'manifest_sha256':'d'*64,'oracle_data_sha256':{'0/input':'e'*64},'arms':{side:{'revision':rev,'spirv_sha256':sha,'guest_sha256':guest,'export_blake3_verified':True} for side,rev in (('base',base),('candidate',head))}}
			identity={'base_revision':base,'candidate_revision':head,'base':{'sha256':sha},'candidate':{'sha256':sha},'fixture_sha256':provenance['manifest_sha256'],'data_sha256':provenance['oracle_data_sha256'],'device':device,'profile':native['baseline']['profile']}
			evidence={'correctness':'exact_bytes_against_manifest_oracle','evidence':'software_execution','identical_spirv':True,'timestamp_comparison':timing}
			summary={**evidence,'status':'complete','fixture':'portable-root_uav','base_revision':base,'candidate_revision':head,'base_sha256':sha,'candidate_sha256':sha,'device':device}
			bench.atomic_json(root/'production-provenance.json',provenance)
			bench.atomic_json(root/'comparison'/'results.json',{**evidence,'identity':identity})
			bench.atomic_json(root/'ai-summary.json',summary)
			compact=auto_pr.summarize(folder/'results.json')
			self.assertEqual(compact['verdict'],auto_pr.compact(native)['verdict'])
			self.assertEqual(compact['portable_gpu']['code_comparison'],'identical_control')
			self.assertEqual(compact['portable_gpu']['activation'],'not_established_for_pr')
			self.assertEqual(compact['portable_gpu']['timing_verification'],'reported_only')
			self.assertEqual(auto_pr.portable_evidence(folder,dict(compact,base_profile='wrong'))['status'],'incomplete_or_invalid')
			self.assertIn('mesh, RT and gameplay coverage not established',auto_pr.public_comment(compact))
			summary['candidate_revision']='f'*40;bench.atomic_json(root/'ai-summary.json',summary)
			self.assertEqual(auto_pr.summarize(folder/'results.json')['portable_gpu']['status'],'incomplete_or_invalid')
			summary['candidate_revision']=head;bench.atomic_json(root/'ai-summary.json',summary)
			(root/'candidate.spv').write_bytes(b'changed')
			self.assertEqual(auto_pr.summarize(folder/'results.json')['portable_gpu']['status'],'incomplete_or_invalid')

	def test_portable_evidence_absent_or_ambiguous(self):
		with tempfile.TemporaryDirectory() as d:
			p=Path(d)
			self.assertEqual(auto_pr.portable_evidence(p,{})['status'],'not_run')
			(p/'portable-root-uav-1').mkdir();(p/'portable-root-uav-2').mkdir()
			self.assertEqual(auto_pr.portable_evidence(p,{})['status'],'invalid')

if __name__=='__main__':unittest.main()
