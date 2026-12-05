/* Experimental fixed synthetic GFX11 path.
 * Based on the v1 prologue and RADV integration in ChainedTears/Homecoming
 * fdbd7d395300c6cccfe4ad0e46d8038152ae30c5 (GPL-3.0).
 * No title code or externally supplied native binaries.
 */
#include "victory_native_gfx11.inc"

struct radv_shader_binary *
radv_victory_gfx11_test(const struct radv_compiler_info *compiler_info, struct radv_shader_stage *stage)
{
   const char *on = getenv("VICTORY_NATIVE_GFX11_TEST");
   const char *cache = getenv("MESA_SHADER_CACHE_DISABLE");
   if (!on || strcmp(on, "1") || !cache || strcmp(cache, "true") ||
       compiler_info->ac->gfx_level != GFX11 || stage->stage != MESA_SHADER_COMPUTE ||
       stage->spirv.size != sizeof(victory_test_spirv) ||
       memcmp(stage->spirv.data, victory_test_spirv, sizeof(victory_test_spirv)) ||
       stage->info.wave_size != 32)
      return NULL;

   const struct radv_shader_args *args = &stage->args;
   if (!args->ac.local_invocation_ids_packed.used || !args->ac.workgroup_ids[0].used)
      return NULL;
   uint32_t pro[32];
   unsigned n = 0;
#define MOV(d, s) pro[n++] = 0xbe800000u | (d) << 16 | (s)
#define ARG(a) (args->ac.args[(a).arg_index].offset)
   if ((args->ac.inline_push_const_mask & 3) == 3) {
      MOV(100, ARG(args->ac.inline_push_consts[0]));
      MOV(101, ARG(args->ac.inline_push_consts[1]));
   } else if (args->ac.push_constants.used) {
      const unsigned pc = ARG(args->ac.push_constants);
      if (pc & 1)
         return NULL;
      pro[n++] = 0xf4040000u | 100 << 6 | pc >> 1;
      pro[n++] = 0xf8000000u;
   } else {
      return NULL;
   }
   MOV(102, ARG(args->ac.workgroup_ids[0]));
   pro[n++] = 0xbf89fc07u;
   pro[n++] = 0xf4100000u | 100 >> 1;
   pro[n++] = 0xf8000000u;
   pro[n++] = 0xbf89fc07u;
   MOV(3, 102);
#undef ARG
#undef MOV
   pro[n++] = 0x360000ffu;
   pro[n++] = 0x000003ffu;
   /* Conservative ALU spacing before consuming the unpacked local ID. */
   pro[n++] = 0xbf800007u;

   const unsigned code_size = n * 4 + sizeof(victory_test_code);
   const size_t size = sizeof(struct radv_shader_binary_legacy) + code_size;
   struct radv_shader_binary_legacy *bin = calloc(size, 1);
   if (!bin)
      return NULL;
   bin->base.type = RADV_BINARY_TYPE_LEGACY;
   bin->base.total_size = size;
   bin->code_size = code_size;
   bin->exec_size = code_size;
   struct radv_shader_binary_layout layout = radv_shader_binary_get_layout(bin);
   memcpy(layout.code, pro, n * 4);
   memcpy((uint8_t *)layout.code + n * 4, victory_test_code, sizeof(victory_test_code));

   struct ac_shader_config *config = &bin->base.config;
   config->num_sgprs = 106;
   config->num_vgprs = 6;
   config->float_mode = 0xc0;
   config->lds_size = 0;
   config->wgp_mode = radv_should_use_wgp_mode(compiler_info->ac->gfx_level, MESA_SHADER_COMPUTE, &stage->info);
   config->mem_ordered = true;
   bin->base.info = stage->info;
   if (!radv_postprocess_binary_config(compiler_info, &bin->base, args)) {
      free(bin);
      return NULL;
   }
   fprintf(stderr, "VICTORY_NATIVE_GFX11_ACTIVE code=%u prologue=%u wave=32\n", code_size, n * 4);
   return &bin->base;
}

