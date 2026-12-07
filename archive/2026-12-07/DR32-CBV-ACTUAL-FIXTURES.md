# #769 actual exported fixture census
CI47851569822 pin deb8019d427276039c53ce858de040c5780b37ea. Source CI47832040511 artifact16064993106, 16 actual DXIL modules (8 paired fixture cases, not the 19 title compute shaders). Strict same-handle/expression census finds 0 candidates in every module. Static calls total baseline73, optimized46; mutually exclusive branches included, not dynamic reads. No proven further CSE win. Preserve PR source.
```
DR32_CBV_FIXTURE file=dpp-quad-0-0.dxil loads=6 duplicate_rows=0 disassembly_sha=7daed4a7820a1e0bc62a6bc39fca5a0ab9e003c35e9de3e58875276d215ee3d2
DR32_CBV_FIXTURE file=dpp-quad-0-1.dxil loads=3 duplicate_rows=0 disassembly_sha=8a2bd0476b43febd66e53dadd8d98576bb0c964327ca7d4c6dcbd804d766aabe
DR32_CBV_FIXTURE file=dpp-quad-1-0.dxil loads=6 duplicate_rows=0 disassembly_sha=311632ddf0c2e013aeb7afeff2186b2dde218b4527324fed7fb27ac904e901bd
DR32_CBV_FIXTURE file=dpp-quad-1-1.dxil loads=4 duplicate_rows=0 disassembly_sha=76f1658ea344355362fb3c63a3151e94099b07cdf018230a0e5047b1af4b94c4
DR32_CBV_FIXTURE file=dpp-quad-2-0.dxil loads=6 duplicate_rows=0 disassembly_sha=46dbd970387c1bb048b0d050142ce707b87d8a2db984095097daad2f886b5b96
DR32_CBV_FIXTURE file=dpp-quad-2-1.dxil loads=4 duplicate_rows=0 disassembly_sha=88cdab73dcddaa3cb3318b95fde3feb0dc4ef0a8139d9aa5629128a30343a198
DR32_CBV_FIXTURE file=dpp-quad-3-0.dxil loads=10 duplicate_rows=0 disassembly_sha=994a6a003560508b43b4c4e1e7e9a24c5f43f573dcc55ff6494427ee0e4c04db
DR32_CBV_FIXTURE file=dpp-quad-3-1.dxil loads=4 duplicate_rows=0 disassembly_sha=545ff626c2db4dc7b0905925fcc5dfee7b67ed51137346e95298e7ebb57eae18
DR32_CBV_FIXTURE file=dpp-quad-4-0.dxil loads=18 duplicate_rows=0 disassembly_sha=303c7d70c52d85236893bf3801e3e15417025a221922b0d7742f02904d979210
DR32_CBV_FIXTURE file=dpp-quad-4-1.dxil loads=10 duplicate_rows=0 disassembly_sha=04cfbafcec5677dd4984a317c109548bff2f639e7faa5448a6dabae3b197e596
DR32_CBV_FIXTURE file=dpp-quad-5-0.dxil loads=6 duplicate_rows=0 disassembly_sha=5f0ba9f39d84e9a4053497868acc461f1b19dc9074737d029ba6bb26149d8837
DR32_CBV_FIXTURE file=dpp-quad-5-1.dxil loads=6 duplicate_rows=0 disassembly_sha=5f0ba9f39d84e9a4053497868acc461f1b19dc9074737d029ba6bb26149d8837
DR32_CBV_FIXTURE file=dpp-quad-6-0.dxil loads=3 duplicate_rows=0 disassembly_sha=39335d57ac0a67ed6473c66c879976da9b1d707255be271aa602164498fb23c5
DR32_CBV_FIXTURE file=dpp-quad-6-1.dxil loads=3 duplicate_rows=0 disassembly_sha=39335d57ac0a67ed6473c66c879976da9b1d707255be271aa602164498fb23c5
DR32_CBV_FIXTURE file=dpp-quad-7-0.dxil loads=18 duplicate_rows=0 disassembly_sha=717c63fc9b6b985dae9aeb418dbc03c4746a8f5cad06448fc8f770b14d003b77
DR32_CBV_FIXTURE file=dpp-quad-7-1.dxil loads=12 duplicate_rows=0 disassembly_sha=6afb6cd9e19f8d16747669dc3d4a21d3bb3454d11b9843155950f7f3eee28db2
```
