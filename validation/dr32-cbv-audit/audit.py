#!/usr/bin/env python3
"""Read-only DXIL disassembly census. Candidates, never automatic rewrites."""
import argparse
import hashlib
import json
import re
from pathlib import Path

IDENT = r'%[-\w.$]+'
VALUE = rf'(?:{IDENT}|-?\d+)'
LOAD = re.compile(rf'^({IDENT})\s*=\s*(?:tail\s+)?call\s+%dx\.types\.CBufRet\.i32\s+@dx\.op\.cbufferLoadLegacy\.i32\(i32\s+59,\s*%dx\.types\.Handle\s+({IDENT}),\s*i32\s+({VALUE})\)(?:\s+#[0-9]+)?$')
BIN = re.compile(rf'^({IDENT})\s*=\s*(add|lshr|and|or|xor)\s+i32\s+({VALUE}),\s*({VALUE})$')
LABEL = re.compile(r'^(?:[-\w.$]+):(?:\s*;.*)?$')
PURE = re.compile(rf'^{IDENT}\s*=\s*(?:extractvalue|insertvalue|icmp|select|trunc|zext|sext|bitcast)\b')

def census(source):
	rows = {}
	expressions = {}
	duplicates = []
	loads = 0
	block = 0

	def key(value):
		if re.fullmatch(r'-?\d+', value):
			return ('u32', int(value) & 0xffffffff)
		return expressions.get(value, ('ssa', value))

	for line_number, raw in enumerate(source.splitlines(), 1):
		line = raw.split(';', 1)[0].strip()
		if not line:
			continue
		if LABEL.match(line) or line.startswith('define ') or line == '}':
			block += 1
			rows.clear()
			expressions.clear()
			continue
		match = BIN.fullmatch(line)
		if match:
			out, op, a, b = match.groups()
			left, right = key(a), key(b)
			if op in ('add', 'and', 'or', 'xor'):
				left, right = sorted((left, right), key=repr)
			expressions[out] = (op, left, right)
			continue
		match = LOAD.fullmatch(line)
		if match:
			out, handle, row = match.groups()
			loads += 1
			identity = (handle, key(row))
			if identity in rows:
				duplicates.append({'block': block, 'first_line': rows[identity], 'repeat_line': line_number, 'handle': handle})
			else:
				rows[identity] = line_number
			continue
		if PURE.match(line):
			continue
		# unknown calls, stores, barriers, control flow and all other instructions split the region
		rows.clear()
		expressions.clear()
	return {'loads': loads, 'candidate_redundant_rows': len(duplicates), 'candidates': duplicates}

def main():
	parser = argparse.ArgumentParser()
	parser.add_argument('disassembly', nargs='+', type=Path)
	args = parser.parse_args()
	for path in args.disassembly:
		data = path.read_bytes()
		print(json.dumps({'sha256': hashlib.sha256(data).hexdigest(), **census(data.decode('utf-8'))}))

if __name__ == '__main__':
	main()
