#!/usr/bin/env python3
"""Supply the root interface the pinned standalone compiler omits."""
import sys
from pathlib import Path

path = Path(sys.argv[1])
src = path.read_text()
old = "    hr = vkd3d_shader_compile_dxbc(&dxbc, &spirv, NULL, options.compiler_options, NULL, NULL);"
new = """    const struct vkd3d_shader_resource_binding bindings[] = {
        { .type = VKD3D_SHADER_DESCRIPTOR_TYPE_SRV, .register_index = 0, .register_count = 1,
          .shader_visibility = VKD3D_SHADER_VISIBILITY_ALL,
          .flags = VKD3D_SHADER_BINDING_FLAG_BUFFER | VKD3D_SHADER_BINDING_FLAG_RAW_SSBO | VKD3D_SHADER_BINDING_FLAG_RAW_VA },
        { .type = VKD3D_SHADER_DESCRIPTOR_TYPE_SRV, .register_index = 1, .register_count = 1,
          .shader_visibility = VKD3D_SHADER_VISIBILITY_ALL,
          .flags = VKD3D_SHADER_BINDING_FLAG_BUFFER | VKD3D_SHADER_BINDING_FLAG_RAW_SSBO | VKD3D_SHADER_BINDING_FLAG_RAW_VA },
        { .type = VKD3D_SHADER_DESCRIPTOR_TYPE_UAV, .register_index = 0, .register_count = 1,
          .shader_visibility = VKD3D_SHADER_VISIBILITY_ALL,
          .flags = VKD3D_SHADER_BINDING_FLAG_BUFFER | VKD3D_SHADER_BINDING_FLAG_RAW_SSBO | VKD3D_SHADER_BINDING_FLAG_RAW_VA },
        { .type = VKD3D_SHADER_DESCRIPTOR_TYPE_UAV, .register_index = 1, .register_count = 1,
          .shader_visibility = VKD3D_SHADER_VISIBILITY_ALL,
          .flags = VKD3D_SHADER_BINDING_FLAG_BUFFER | VKD3D_SHADER_BINDING_FLAG_RAW_SSBO | VKD3D_SHADER_BINDING_FLAG_RAW_VA },
    };
    const struct vkd3d_shader_push_constant_buffer constants = {
        .register_index = 0, .shader_visibility = VKD3D_SHADER_VISIBILITY_ALL,
        .offset = 32, .size = 24,
    };
    const struct vkd3d_shader_interface_info iface = {
        .stage = VK_SHADER_STAGE_COMPUTE_BIT, .min_ssbo_alignment = 4,
        .bindings = bindings, .binding_count = ARRAY_SIZE(bindings),
        .push_constant_buffers = &constants, .push_constant_buffer_count = 1,
    };
    const enum vkd3d_shader_target_extension extensions[] = {
        VKD3D_SHADER_TARGET_EXTENSION_SCALAR_BLOCK_LAYOUT,
    };
    const struct vkd3d_shader_compile_arguments args = {
        .target = VKD3D_SHADER_TARGET_SPIRV_VULKAN_1_0,
        .min_subgroup_size = 32, .max_subgroup_size = 64,
        .target_extensions = extensions, .target_extension_count = ARRAY_SIZE(extensions),
    };
    hr = vkd3d_shader_compile_dxbc(&dxbc, &spirv, NULL, options.compiler_options, &iface, &args);"""
if src.count(old) != 1:
    raise SystemExit("pinned CLI source changed")
path.write_text(src.replace(old, new))
