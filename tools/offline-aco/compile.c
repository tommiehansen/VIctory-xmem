/* Compile only. Never record, submit or time a command under DRM shim. */
#define _GNU_SOURCE
#include <vulkan/vulkan.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>

#define CHECK(x) do { VkResult result = (x); if (result != VK_SUCCESS) { fprintf(stderr, "%s -> %d\n", #x, result); exit(1); } } while (0)
#define REQUIRE(x) do { if (!(x)) { fprintf(stderr, "requirement failed: %s\n", #x); exit(1); } } while (0)
int main(int argc, char **argv)
{
    REQUIRE(argc == 5);
    unsigned words = strtoul(argv[2], NULL, 10), wave = strtoul(argv[3], NULL, 10);
    REQUIRE(words && words <= 64 && (wave == 32 || wave == 64));
    FILE *f = fopen(argv[1], "rb");
    REQUIRE(f);
    REQUIRE(!fseek(f, 0, SEEK_END));
    long len = ftell(f);
    REQUIRE(len > 20 && len % 4 == 0);
    rewind(f);
    uint32_t *code = malloc((size_t)len);
    REQUIRE(code && fread(code, 1, (size_t)len, f) == (size_t)len);
    fclose(f);
    REQUIRE(code[0] == 0x07230203);

    VkApplicationInfo app = {.sType=VK_STRUCTURE_TYPE_APPLICATION_INFO, .apiVersion=VK_API_VERSION_1_3};
    VkInstanceCreateInfo ici = {.sType=VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,.pApplicationInfo=&app};
    VkInstance instance;
    CHECK(vkCreateInstance(&ici,NULL,&instance));
    uint32_t n=1;
    VkPhysicalDevice physical;
    CHECK(vkEnumeratePhysicalDevices(instance,&n,&physical));
    REQUIRE(n==1);
    VkPhysicalDeviceSubgroupSizeControlProperties sub={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_PROPERTIES};
    VkPhysicalDeviceDriverProperties driver={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES,.pNext=&sub};
    VkPhysicalDeviceProperties2 props={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2,.pNext=&driver};
    vkGetPhysicalDeviceProperties2(physical,&props);
    REQUIRE(props.properties.vendorID==0x1002 && driver.driverID==VK_DRIVER_ID_MESA_RADV);
    // The DRM shim reports RADV's family name, not LLVM's gfx alias.
    unsigned expected_id = !strcmp(argv[4],"NAVI31") ? 0x744c :
                           !strcmp(argv[4],"GFX1200") ? 0x7590 :
                           !strcmp(argv[4],"GFX1201") ? 0x7550 : 0;
    fprintf(stderr,"ACO_IDENTITY name=%s device=0x%04x driver=%s expected=%s\n",
            props.properties.deviceName,props.properties.deviceID,driver.driverInfo,argv[4]);
    REQUIRE(expected_id && props.properties.deviceID == expected_id);
    char family_name[64]; snprintf(family_name,sizeof(family_name),"RADV %s",argv[4]);
    REQUIRE(strcasestr(props.properties.deviceName,family_name) != NULL);
    REQUIRE(wave>=sub.minSubgroupSize && wave<=sub.maxSubgroupSize && (sub.requiredSubgroupSizeStages & VK_SHADER_STAGE_COMPUTE_BIT));
    printf("ACO_DEVICE %s driver=%s requested_wave=%u\n",props.properties.deviceName,driver.driverInfo,wave);
    uint32_t nq=0;
    vkGetPhysicalDeviceQueueFamilyProperties(physical,&nq,NULL);
    VkQueueFamilyProperties *qs=calloc(nq,sizeof(*qs));
    REQUIRE(qs);
    vkGetPhysicalDeviceQueueFamilyProperties(physical,&nq,qs);
    uint32_t family=0;
    while(family<nq && !(qs[family].queueFlags & VK_QUEUE_COMPUTE_BIT)) ++family;
    REQUIRE(family<nq);
    free(qs);
    VkPhysicalDevicePipelineExecutablePropertiesFeaturesKHR exec={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_EXECUTABLE_PROPERTIES_FEATURES_KHR};
    VkPhysicalDeviceVulkan13Features v13={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES,.pNext=&exec};
    VkPhysicalDeviceVulkan12Features v12={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES,.pNext=&v13};
    VkPhysicalDeviceFeatures2 features={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2,.pNext=&v12};
    vkGetPhysicalDeviceFeatures2(physical,&features);
    REQUIRE(exec.pipelineExecutableInfo && v12.runtimeDescriptorArray && v13.subgroupSizeControl);
    float priority=1.0f;
    VkDeviceQueueCreateInfo q={.sType=VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,.queueFamilyIndex=family,.queueCount=1,.pQueuePriorities=&priority};
    const char *extensions[]={VK_KHR_PIPELINE_EXECUTABLE_PROPERTIES_EXTENSION_NAME};
    VkDeviceCreateInfo dci={.sType=VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,.pNext=&features,.queueCreateInfoCount=1,.pQueueCreateInfos=&q,.enabledExtensionCount=1,.ppEnabledExtensionNames=extensions};
    VkDevice device;
    CHECK(vkCreateDevice(physical,&dci,NULL,&device));
    VkDescriptorSetLayoutBinding binding={.binding=0,.descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,.descriptorCount=16,.stageFlags=VK_SHADER_STAGE_COMPUTE_BIT};
    VkDescriptorSetLayoutCreateInfo dlci={.sType=VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO,.bindingCount=1,.pBindings=&binding};
    VkDescriptorSetLayout set;
    CHECK(vkCreateDescriptorSetLayout(device,&dlci,NULL,&set));
    VkPushConstantRange pc={.stageFlags=VK_SHADER_STAGE_COMPUTE_BIT,.size=words*4};
    VkPipelineLayoutCreateInfo plci={.sType=VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,.setLayoutCount=1,.pSetLayouts=&set,.pushConstantRangeCount=1,.pPushConstantRanges=&pc};
    VkPipelineLayout layout;
    CHECK(vkCreatePipelineLayout(device,&plci,NULL,&layout));
    VkShaderModuleCreateInfo smci={.sType=VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,.codeSize=(size_t)len,.pCode=code};
    VkShaderModule module;
    CHECK(vkCreateShaderModule(device,&smci,NULL,&module));
    free(code);
    VkPipelineShaderStageRequiredSubgroupSizeCreateInfo sg={.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO,.requiredSubgroupSize=wave};
    VkComputePipelineCreateInfo cp={.sType=VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO,.flags=VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR|VK_PIPELINE_CREATE_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR,.stage={.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,.pNext=&sg,.stage=VK_SHADER_STAGE_COMPUTE_BIT,.module=module,.pName="main"},.layout=layout};
    VkPipeline pipeline;
    CHECK(vkCreateComputePipelines(device,VK_NULL_HANDLE,1,&cp,NULL,&pipeline));
    PFN_vkGetPipelineExecutablePropertiesKHR get_props=(void*)vkGetDeviceProcAddr(device,"vkGetPipelineExecutablePropertiesKHR");
    PFN_vkGetPipelineExecutableStatisticsKHR get_stats=(void*)vkGetDeviceProcAddr(device,"vkGetPipelineExecutableStatisticsKHR");
    PFN_vkGetPipelineExecutableInternalRepresentationsKHR get_ir=(void*)vkGetDeviceProcAddr(device,"vkGetPipelineExecutableInternalRepresentationsKHR");
    REQUIRE(get_props && get_stats && get_ir);
    VkPipelineInfoKHR pi={.sType=VK_STRUCTURE_TYPE_PIPELINE_INFO_KHR,.pipeline=pipeline};
    n=0; CHECK(get_props(device,&pi,&n,NULL)); REQUIRE(n==1);
    VkPipelineExecutablePropertiesKHR ep={.sType=VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_PROPERTIES_KHR};
    CHECK(get_props(device,&pi,&n,&ep)); REQUIRE(ep.subgroupSize==wave);
    printf("ACO_EXECUTABLE %s wave=%u\n",ep.name,ep.subgroupSize);
    VkPipelineExecutableInfoKHR ei={.sType=VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INFO_KHR,.pipeline=pipeline,.executableIndex=0};
    n=0; CHECK(get_stats(device,&ei,&n,NULL)); REQUIRE(n>0);
    VkPipelineExecutableStatisticKHR *stats=calloc(n,sizeof(*stats)); REQUIRE(stats);
    for(uint32_t i=0;i<n;++i) stats[i].sType=VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_STATISTIC_KHR;
    CHECK(get_stats(device,&ei,&n,stats));
    for(uint32_t i=0;i<n;++i) {
        VkPipelineExecutableStatisticKHR *s=&stats[i];
        printf("ACO_STAT %s = ",s->name);
        switch(s->format) {
        case VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_BOOL32_KHR: printf("%u",s->value.b32); break;
        case VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_INT64_KHR: printf("%lld",(long long)s->value.i64); break;
        case VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_UINT64_KHR: printf("%llu",(unsigned long long)s->value.u64); break;
        case VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_FLOAT64_KHR: printf("%.9g",s->value.f64); break;
        default: exit(1);
        }
        printf("\n");
    }
    free(stats);
    n=0; CHECK(get_ir(device,&ei,&n,NULL)); REQUIRE(n>0);
    VkPipelineExecutableInternalRepresentationKHR *ir=calloc(n,sizeof(*ir)); REQUIRE(ir);
    for(uint32_t i=0;i<n;++i) ir[i].sType=VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INTERNAL_REPRESENTATION_KHR;
    CHECK(get_ir(device,&ei,&n,ir));
    for(uint32_t i=0;i<n;++i) { ir[i].pData=calloc(ir[i].dataSize+1,1); REQUIRE(ir[i].pData); }
    CHECK(get_ir(device,&ei,&n,ir));
    for(uint32_t i=0;i<n;++i) {
        if(ir[i].isText) printf("ACO_IR_BEGIN %s\n%s\nACO_IR_END\n",ir[i].name,(char*)ir[i].pData);
        free(ir[i].pData);
    }
    free(ir);
    vkDestroyPipeline(device,pipeline,NULL);
    vkDestroyShaderModule(device,module,NULL);
    vkDestroyPipelineLayout(device,layout,NULL);
    vkDestroyDescriptorSetLayout(device,set,NULL);
    vkDestroyDevice(device,NULL);
    vkDestroyInstance(instance,NULL);
    puts("ACO_COMPILE_ONLY_OK");
    return 0;
}
