// prepared table: 4 pairs of native input/output descriptors, 32 bytes per pair
// s[0:1]: table; s2: xor mask; s3: workgroup x; v0: local x
s_and_b32 s4, s3, 3
s_lshl_b32 s4, s4, 5
s_add_u32 s0, s0, s4
s_addc_u32 s1, s1, 0
s_load_dwordx4 s[8:11], s[0:1], 0x0
s_load_dwordx4 s[12:15], s[0:1], 0x10
s_waitcnt lgkmcnt(0)
v_lshl_add_u32 v3, s3, 6, v0
s_nop 7
v_lshlrev_b32 v4, 2, v3
s_nop 7
// scalar dword operations: each word retains its independent hardware bound
buffer_load_dword v5, v4, s[8:11], 0 offen
buffer_load_dword v6, v4, s[8:11], 0 offen offset:4
s_waitcnt vmcnt(0)
v_lshlrev_b32 v7, 3, v3
v_xor_b32 v5, s2, v5
v_xor_b32 v6, s2, v6
s_nop 7
buffer_store_dword v5, v7, s[12:15], 0 offen
buffer_store_dword v6, v7, s[12:15], 0 offen offset:4
s_waitcnt_vscnt null, 0
s_endpgm
