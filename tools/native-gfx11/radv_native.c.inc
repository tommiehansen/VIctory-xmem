/* Experimental fixed synthetic GFX11 path.
 * Based on the v1 prologue and RADV integration in ChainedTears/Homecoming
 * fdbd7d395300c6cccfe4ad0e46d8038152ae30c5 (GPL-3.0).
 * No title code or externally supplied native binaries.
 */
#include "victory_native_gfx11.inc"
#include "victory_native_gfx12.inc"

struct radv_shader_binary *
radv_victory_gfx11_test(const struct radv_compiler_info *compiler_info, struct radv_shader_stage *stage)
{
   const bool gfx12 = compiler_info->ac->gfx_level == GFX12;
   const char *on = getenv(gfx12 ? "VICTORY_NATIVE_GFX12_TEST" : "VICTORY_NATIVE_GFX11_TEST");
   const char *cache = getenv("MESA_SHADER_CACHE_DISABLE");
   if (!on || strcmp(on, "1") || !cache || strcmp(cache, "true") ||
       (!gfx12 && compiler_info->ac->gfx_level != GFX11) || stage->stage != MESA_SHADER_COMPUTE ||
       stage->spirv.size != sizeof(victory_test_spirv) ||
       memcmp(stage->spirv.data, victory_test_spirv, sizeof(victory_test_spirv)) ||
       stage->info.wave_size != 32)
      return NULL;

   const struct radv_shader_args *args = &stage->args;
   if (!args->ac.local_invocation_ids_packed.used ||
       args->ac.args[args->ac.local_invocation_ids_packed.arg_index].offset != 0)
      return NULL;
   if (!gfx12 && !args->ac.workgroup_ids[0].used)
      return NULL;

   const uint8_t *body = victory_test_code;
   size_t body_size = sizeof(victory_test_code);
   uint32_t pro[32];
   unsigned n = 0;
#define MOV(d, s) pro[n++] = 0xbe800000u | (d) << 16 | (s)
#define ARG(a) (args->ac.args[(a).arg_index].offset)
   if (gfx12) {
      unsigned mode, lo;
      if ((args->ac.inline_push_const_mask & 3) == 3) {
         mode = 0;
         lo = ARG(args->ac.inline_push_consts[0]);
         if (ARG(args->ac.inline_push_consts[1]) != lo + 1)
            return NULL;
      } else if (args->ac.push_constants.used) {
         mode = 1;
         lo = ARG(args->ac.push_constants);
      } else {
         return NULL;
      }
      body = NULL;
      for (unsigned i = 0; i < ARRAY_SIZE(victory_gfx12_variants); ++i) {
         const struct victory_gfx12_variant *v = &victory_gfx12_variants[i];
         if (v->mode == mode && v->lo == lo) {
            body = v->code;
            body_size = v->size;
            break;
         }
      }
      if (!body)
         return NULL;
   } else {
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
   }

   const unsigned code_size = n * 4 + body_size;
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
   memcpy((uint8_t *)layout.code + n * 4, body, body_size);

   struct ac_shader_config *config = &bin->base.config;
   config->num_sgprs = 106;
   config->num_vgprs = 8;
   config->float_mode = 0xc0;
   config->lds_size = 0;
   config->wgp_mode = radv_should_use_wgp_mode(compiler_info->ac->gfx_level, MESA_SHADER_COMPUTE, &stage->info);
   config->mem_ordered = true;
   bin->base.info = stage->info;
   if (!radv_postprocess_binary_config(compiler_info, &bin->base, args)) {
      free(bin);
      return NULL;
   }
   fprintf(stderr, "VICTORY_NATIVE_%s_ACTIVE code=%u prologue=%u wave=32\n", gfx12 ? "GFX12" : "GFX11", code_size, n * 4);
   return &bin->base;
}

