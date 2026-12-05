// GFX12 prepared descriptor ABI; separate ISA from GFX11.
// The push-constant pair is admitted only at verified SGPR offsets.
// INPUT_LO/INPUT_HI and INDIRECT_PUSH are substituted by the build.
.if INDIRECT_PUSH
s_load_b64 s[100:101], s[INPUT_LO:INPUT_HI], 0x0
s_wait_kmcnt 0
.else
s_mov_b32 s100, sINPUT_LO
s_mov_b32 s101, sINPUT_HI
.endif
s_load_b128 s[0:3], s[100:101], 0x0
s_wait_kmcnt 0
// GFX12 RADV uses TTMP9, not a workgroup-id SGPR argument.
s_mov_b32 s3, ttmp9
s_and_b32 s4, s3, 3
s_lshl_b32 s4, s4, 5
s_add_u32 s0, s0, s4
s_addc_u32 s1, s1, 0
s_load_b128 s[8:11], s[0:1], 0x0
s_load_b128 s[12:15], s[0:1], 0x10
s_wait_kmcnt 0
v_and_b32 v0, 0x3ff, v0
s_nop 7
v_lshl_add_u32 v3, s3, 6, v0
s_nop 7
v_lshlrev_b32 v4, 2, v3
s_nop 7
buffer_load_b32 v5, v4, s[8:11], null offen
buffer_load_b32 v6, v4, s[8:11], null offen offset:4
s_wait_loadcnt 0
v_lshlrev_b32 v7, 3, v3
v_xor_b32 v5, s2, v5
v_xor_b32 v6, s2, v6
s_nop 7
buffer_store_b32 v5, v7, s[12:15], null offen
buffer_store_b32 v6, v7, s[12:15], null offen offset:4
s_wait_storecnt 0
s_endpgm
