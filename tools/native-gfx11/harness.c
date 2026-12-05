/* SPDX-License-Identifier: GPL-3.0-only
 * Adapted from ChainedTears/Homecoming fdbd7d395300c6cccfe4ad0e46d8038152ae30c5 tools/native/test/harness.c.
 * Fixed GFX11 integer descriptor ABI fixture; CPU oracle. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <vulkan/vulkan.h>

#define CHECK(x)                                                                                             \
   do {                                                                                                      \
      VkResult r_ = (x);                                                                                     \
      if (r_ != VK_SUCCESS) {                                                                                \
         fprintf(stderr, "%s: %d\n", #x, r_);                                                               \
         exit(1);                                                                                            \
      }                                                                                                      \
   } while (0)

static VkDevice dev;
static VkPhysicalDevice phys;

typedef struct {
   VkBuffer buf;
   VkDeviceMemory mem;
   void *map;
   VkDeviceAddress va;
} Buffer;

static Buffer make_buffer(VkDeviceSize size)
{
   Buffer b;
   VkBufferCreateInfo bi = {VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO, NULL, 0, size,
                            VK_BUFFER_USAGE_STORAGE_BUFFER_BIT | VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT};
   CHECK(vkCreateBuffer(dev, &bi, NULL, &b.buf));
   VkMemoryRequirements req;
   vkGetBufferMemoryRequirements(dev, b.buf, &req);
   VkPhysicalDeviceMemoryProperties mp;
   vkGetPhysicalDeviceMemoryProperties(phys, &mp);
   uint32_t type = UINT32_MAX;
   for (uint32_t i = 0; i < mp.memoryTypeCount; i++) {
      VkMemoryPropertyFlags want = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
      if ((req.memoryTypeBits & (1u << i)) && (mp.memoryTypes[i].propertyFlags & want) == want) {
         type = i;
         break;
      }
   }
   if (type == UINT32_MAX) exit(2);
   VkMemoryAllocateFlagsInfo fi = {VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO, NULL,
                                   VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT, 0};
   VkMemoryAllocateInfo ai = {VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, &fi, req.size, type};
   CHECK(vkAllocateMemory(dev, &ai, NULL, &b.mem));
   CHECK(vkBindBufferMemory(dev, b.buf, b.mem, 0));
   CHECK(vkMapMemory(dev, b.mem, 0, VK_WHOLE_SIZE, 0, &b.map));
   VkBufferDeviceAddressInfo da = {VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, NULL, b.buf};
   b.va = vkGetBufferDeviceAddress(dev, &da);
   return b;
}

static void *read_file(const char *path, size_t *size)
{
   FILE *f = fopen(path, "rb");
   if (!f) {
      perror(path);
      exit(1);
   }
   fseek(f, 0, SEEK_END);
   *size = ftell(f);
   fseek(f, 0, SEEK_SET);
   void *d = malloc(*size);
   if (fread(d, 1, *size, f) != *size)
      exit(1);
   fclose(f);
   return d;
}

static float bits_f(uint32_t u) { float f; memcpy(&f, &u, 4); return f; }
static uint32_t f_bits(float f) { uint32_t u; memcpy(&u, &f, 4); return u; }

int main(int argc, char **argv)
{
   if (argc != 4) {
      fprintf(stderr, "usage: harness STUB.spv WAVE GROUPS\n");
      return 2;
   }
   const uint32_t wave = atoi(argv[2]), groups = atoi(argv[3]), n = groups * 64;
   const uint32_t constant = 0xa5c39e71u;
   if (wave != 32 || groups == 0 || groups > 65536) return 2;

   VkApplicationInfo app = {VK_STRUCTURE_TYPE_APPLICATION_INFO, NULL, "native-cs", 1, NULL, 0, VK_API_VERSION_1_3};
   VkInstanceCreateInfo ii = {VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, NULL, 0, &app};
   VkInstance inst;
   CHECK(vkCreateInstance(&ii, NULL, &inst));
   uint32_t count = 1;
   CHECK(vkEnumeratePhysicalDevices(inst, &count, &phys));
   if (count != 1) return 2;
   VkPhysicalDeviceDescriptorBufferPropertiesEXT dbp = {
      VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_PROPERTIES_EXT};
   VkPhysicalDeviceProperties2 props = {VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2, &dbp};
   vkGetPhysicalDeviceProperties2(phys, &props);
   printf("device: %s\n", props.properties.deviceName);
   if (props.properties.vendorID != 0x1002 || dbp.storageBufferDescriptorSize != 16) return 2;

   VkPhysicalDeviceDescriptorBufferFeaturesEXT dbf = {
      VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_FEATURES_EXT, NULL, VK_TRUE};
   VkPhysicalDeviceVulkan13Features f13 = {VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES, &dbf};
   f13.subgroupSizeControl = VK_TRUE;
   f13.computeFullSubgroups = VK_TRUE;
   VkPhysicalDeviceVulkan12Features f12 = {VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES, &f13};
   f12.bufferDeviceAddress = VK_TRUE;
   VkPhysicalDeviceFeatures supported;
   vkGetPhysicalDeviceFeatures(phys, &supported);
   if (!supported.robustBufferAccess) return 2;
   VkPhysicalDeviceFeatures enabled = {0};
   enabled.robustBufferAccess = VK_TRUE;
   float prio = 1;
   VkDeviceQueueCreateInfo qi = {VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO, NULL, 0, 0, 1, &prio};
   const char *ext[] = {VK_EXT_DESCRIPTOR_BUFFER_EXTENSION_NAME};
   VkDeviceCreateInfo di = {VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, &f12, 0, 1, &qi, 0, NULL, 1, ext};
   di.pEnabledFeatures = &enabled;
   CHECK(vkCreateDevice(phys, &di, NULL, &dev));
   VkQueue queue;
   vkGetDeviceQueue(dev, 0, 0, &queue);
   PFN_vkGetDescriptorEXT get_descriptor = (PFN_vkGetDescriptorEXT)vkGetDeviceProcAddr(dev, "vkGetDescriptorEXT");

   Buffer in = make_buffer((VkDeviceSize)n * 16), out = make_buffer(n * 8);
   Buffer table = make_buffer(256), ud = make_buffer(256), entries = make_buffer(256);
   uint32_t *x = in.map;
   const uint32_t words[4] = {n >= 256 ? n-192 : n, n >= 256 ? n-129 : n-1, n >= 256 ? n-65 : n/2+1, n >= 256 ? n-63 : 1};
   for (uint32_t bank = 0; bank < 4; bank++)
      for (uint32_t i = 0; i < n; i++)
         x[bank*n+i] = (i * 2654435761u) ^ (i >> 3) ^ (bank * 0x1234567u);
   memset(out.map, 0xcd, n * 8);
   uint32_t *meta = entries.map;
   for (uint32_t bank = 0; bank < 4; bank++) {
      VkDeviceAddress va = in.va + (VkDeviceSize)bank*n*4;
      meta[bank*4] = (uint32_t)va;
      meta[bank*4+1] = (uint32_t)(va >> 32);
      meta[bank*4+2] = words[bank];
      meta[bank*4+3] = 0;
      for (uint32_t k = 0; k < 2; k++) {
         VkDescriptorAddressInfoEXT ai = {VK_STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT, NULL,
            k ? out.va : va, k ? (VkDeviceSize)n*8 : (VkDeviceSize)words[bank]*4, VK_FORMAT_UNDEFINED};
         VkDescriptorGetInfoEXT gi = {VK_STRUCTURE_TYPE_DESCRIPTOR_GET_INFO_EXT, NULL,
                                      VK_DESCRIPTOR_TYPE_STORAGE_BUFFER};
         gi.data.pStorageBuffer = &ai;
         get_descriptor(dev, &gi, 16, (uint8_t *)table.map + bank*32 + k*16);
      }
   }
   uint32_t *u = ud.map;
   u[0] = (uint32_t)table.va; u[1] = (uint32_t)(table.va >> 32);
   u[2] = constant; u[3] = 0;
   u[4] = (uint32_t)entries.va; u[5] = (uint32_t)(entries.va >> 32);
   u[6] = (uint32_t)out.va; u[7] = (uint32_t)(out.va >> 32);

   size_t spv_size;
   void *spv = read_file(argv[1], &spv_size);
   VkShaderModuleCreateInfo mi = {VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, NULL, 0, spv_size, spv};
   VkShaderModule module;
   CHECK(vkCreateShaderModule(dev, &mi, NULL, &module));
   VkPushConstantRange pr = {VK_SHADER_STAGE_COMPUTE_BIT, 0, 8};
   VkPipelineLayoutCreateInfo li = {VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO, NULL, 0, 0, NULL, 1, &pr};
   VkPipelineLayout layout;
   CHECK(vkCreatePipelineLayout(dev, &li, NULL, &layout));
   VkPipelineShaderStageRequiredSubgroupSizeCreateInfo rs = {
      VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO, NULL, wave};
   VkComputePipelineCreateInfo ci = {VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO};
   ci.stage = (VkPipelineShaderStageCreateInfo){VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, &rs,
                                                VK_PIPELINE_SHADER_STAGE_CREATE_REQUIRE_FULL_SUBGROUPS_BIT,
                                                VK_SHADER_STAGE_COMPUTE_BIT, module, "main"};
   ci.layout = layout;
   VkPipeline pipe;
   CHECK(vkCreateComputePipelines(dev, VK_NULL_HANDLE, 1, &ci, NULL, &pipe));

   VkQueryPoolCreateInfo qpi = {VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO, NULL, 0, VK_QUERY_TYPE_TIMESTAMP, 2};
   VkQueryPool qp;
   CHECK(vkCreateQueryPool(dev, &qpi, NULL, &qp));
   VkCommandPoolCreateInfo cpi = {VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO, NULL, 0, 0};
   VkCommandPool pool;
   CHECK(vkCreateCommandPool(dev, &cpi, NULL, &pool));
   VkCommandBufferAllocateInfo cai = {VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO, NULL, pool,
                                      VK_COMMAND_BUFFER_LEVEL_PRIMARY, 1};
   VkCommandBuffer cmd;
   CHECK(vkAllocateCommandBuffers(dev, &cai, &cmd));
   VkCommandBufferBeginInfo bi = {VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO};
   CHECK(vkBeginCommandBuffer(cmd, &bi));
   vkCmdResetQueryPool(cmd, qp, 0, 2);
   vkCmdBindPipeline(cmd, VK_PIPELINE_BIND_POINT_COMPUTE, pipe);
   vkCmdPushConstants(cmd, layout, VK_SHADER_STAGE_COMPUTE_BIT, 0, 8, &ud.va);
   vkCmdWriteTimestamp(cmd, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, qp, 0);
   vkCmdDispatch(cmd, groups, 1, 1);
   vkCmdWriteTimestamp(cmd, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, qp, 1);
   CHECK(vkEndCommandBuffer(cmd));
   VkSubmitInfo si = {VK_STRUCTURE_TYPE_SUBMIT_INFO, NULL, 0, NULL, NULL, 1, &cmd};
   CHECK(vkQueueSubmit(queue, 1, &si, VK_NULL_HANDLE));
   CHECK(vkQueueWaitIdle(queue));
   uint64_t ts[2];
   CHECK(vkGetQueryPoolResults(dev, qp, 0, 2, sizeof(ts), ts, 8, VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WAIT_BIT));

   const uint32_t *o = out.map;
   uint32_t bad = 0;
   for (uint32_t i = 0; i < n; i++) {
      const uint32_t bank = (i / 64) & 3;
      const uint32_t a = i < words[bank] ? x[bank*n+i] : 0;
      const uint32_t b = i+1 < words[bank] ? x[bank*n+i+1] : 0;
      const uint32_t expected[2] = {a ^ constant, b ^ constant};
      for (uint32_t k = 0; k < 2; k++) if (o[2*i+k] != expected[k]) {
         if (bad < 5) printf("thread %u dword %u: got %08x want %08x\n", i, k, o[2*i+k], expected[k]);
         bad++;
      }
   }
   printf("wave%u, %u threads: %u wrong; GPU time %.3f us\n", wave, n, bad,
          (ts[1] - ts[0]) * props.properties.limits.timestampPeriod / 1000.0);
   (void)bits_f; (void)f_bits;
   return bad != 0;
}
