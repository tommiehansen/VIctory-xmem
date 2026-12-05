// integer-only synthetic kernel; host descriptors, no console descriptor bits
// s[0:1]: table; s2: xor mask; s3: workgroup x; v0: local x
s_load_dwordx4 s[8:11], s[0:1], 0x0
s_load_dwordx4 s[12:15], s[0:1], 0x10
s_waitcnt lgkmcnt(0)
v_lshl_add_u32 v3, s3, 6, v0
s_nop 7
v_lshlrev_b32 v4, 2, v3
s_nop 7
buffer_load_dword v5, v4, s[8:11], 0 offen
s_waitcnt vmcnt(0)
v_xor_b32 v5, s2, v5
s_nop 7
buffer_store_dword v5, v4, s[12:15], 0 offen
s_waitcnt_vscnt null, 0
s_endpgm
