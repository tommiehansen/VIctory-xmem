#!/usr/bin/env python3
"""Construct a clearly marked compile-only GFX1200 profile if Mesa lacks one.

Based on the pinned Mesa device table; inspired by Lichii's offline RADV
approach (zortos293/Lichii 53b3dc599b2dad78913003471dd5bf3e2ce1efe6).
The derived profile is not a hardware dump or evidence of actual occupancy.
"""
import pathlib
import sys

p = pathlib.Path(sys.argv[1])
s = p.read_text()
if '.name = "gfx1200",' in s:
    print("GFX1200_PROFILE=mesa")
    sys.exit(0)

start = s.index('   {\n      .name = "gfx1201",')
end = s.index('\n   },\n', start) + len('\n   },\n')
block = s[start:end]
changes = [
    ('"gfx1201"', '"gfx1200"', 1),
    ('CHIP_GFX1201', 'CHIP_GFX1200', 1),
    ('.device_id = 0x7550', '.device_id = 0x7590', 1),
    ('.external_rev = 0x51', '.external_rev = 0x41', 1),
    ('.ip_discovery_version = 0xc0001', '.ip_discovery_version = 0xc0000', 2),
    ('.num_shader_engines = 4', '.num_shader_engines = 2', 1),
    ('.cu_active_number = 64', '.cu_active_number = 32', 1),
    ('.enabled_rb_pipes_mask = 0xffff', '.enabled_rb_pipes_mask = 0xff', 1),
    ('.num_rb_pipes = 16', '.num_rb_pipes = 8', 1),
    ('.vram_bit_width = 256', '.vram_bit_width = 128', 1),
]
for old, new, n in changes:
    assert block.count(old) == n, old
    block = block.replace(old, new)
row = '            { 0xff, 0xff, 0x0, 0x0, },\n'
assert block.count(row) == 4
pos = block.index(row) + 2 * len(row)
block = block[:pos] + block[pos:].replace(row, '            { 0x0, 0x0, 0x0, 0x0, },\n', 2)
p.write_text(s[:end] + block + s[end:])
print("GFX1200_PROFILE=derived_from_gfx1201_compile_only")
