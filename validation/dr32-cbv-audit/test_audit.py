import unittest
from audit import census

def load(out, handle, row):
	return f'%{out} = call %dx.types.CBufRet.i32 @dx.op.cbufferLoadLegacy.i32(i32 59, %dx.types.Handle %{handle}, i32 {row}) #1'

class Audit(unittest.TestCase):
	def test_same_row(self):
		lines = ['entry:', '%a = add i32 %base, 16', '%r = lshr i32 %a, 4', load('x','h','%r'),
			'%b = add i32 16, %base', '%s = lshr i32 %b, 4', load('y','h','%s')]
		self.assertEqual(census('\n'.join(lines))['candidate_redundant_rows'], 1)
	def test_wrap_bits(self):
		self.assertEqual(census('\n'.join([load('x','h','-1'),load('y','h','4294967295')]))['candidate_redundant_rows'], 1)
	def test_hard_splits(self):
		for boundary in ['store i32 1, i32* %ptr', 'call void @dx.op.barrier(i32 80, i32 1)', 'br label %next', 'next:',
			'%a = add nuw i32 %base, 16', '%r = load i32, i32* %ptr', '%x = call i32 @unknown()']:
			with self.subTest(boundary=boundary):
				self.assertEqual(census('\n'.join([load('a','h','%row'),boundary,load('b','h','%row')]))['candidate_redundant_rows'], 0)
	def test_handle_and_address_identity(self):
		lines=[load('a','h','%row'),load('b','other','%row'),load('c','h','%different'),load('d','h','%row')]
		out=census('\n'.join(lines))
		self.assertEqual(out['loads'],4)
		self.assertEqual(out['candidate_redundant_rows'],1)
	def test_no_cross_block(self):
		self.assertEqual(census('\n'.join(['entry:',load('a','h','0'),'next:',load('b','h','0')]))['candidate_redundant_rows'],0)

if __name__ == '__main__':
	unittest.main()
