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
    REQUIRE(argc == 5 || argc == 6);
    int mesh = argc == 6;
    unsigned words = strtoul(argv[2], NULL, 10), wave = strtoul(argv[3], NULL, 10);
    REQUIRE((mesh ? words <= 64 : (words && words <= 64)) && (wave == 32 || wave == 64));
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
    VkShaderStageFlagBits requested_stage = mesh ? VK_SHADER_STAGE_MESH_BIT_EXT : VK_SHADER_STAGE_COMPUTE_BIT;
    int fixed_wave = (sub.requiredSubgroupSizeStages & requested_stage) != 0;
    REQUIRE(wave>=sub.minSubgroupSize && wave<=sub.maxSubgroupSize && (mesh || fixed_wave));
    printf("ACO_DEVICE %s driver=%s requested_wave=%u\n",props.properties.deviceName,driver.driverInfo,wave);
    uint32_t nq=0;
    vkGetPhysicalDeviceQueueFamilyProperties(physical,&nq,NULL);
    VkQueueFamilyProperties *qs=calloc(nq,sizeof(*qs));
    REQUIRE(qs);
    vkGetPhysicalDeviceQueueFamilyProperties(physical,&nq,qs);
    uint32_t family=0;
    while(family<nq && !(qs[family].queueFlags & (mesh ? VK_QUEUE_GRAPHICS_BIT : VK_QUEUE_COMPUTE_BIT))) ++family;
    REQUIRE(family<nq);
    free(qs);
    VkPhysicalDeviceMeshShaderFeaturesEXT mesh_features={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_EXT};
    VkPhysicalDevicePipelineExecutablePropertiesFeaturesKHR exec={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_EXECUTABLE_PROPERTIES_FEATURES_KHR,.pNext=mesh ? &mesh_features : NULL};
    VkPhysicalDeviceVulkan13Features v13={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES,.pNext=&exec};
    VkPhysicalDeviceVulkan12Features v12={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES,.pNext=&v13};
    VkPhysicalDeviceFeatures2 features={.sType=VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2,.pNext=&v12};
    vkGetPhysicalDeviceFeatures2(physical,&features);
    REQUIRE(exec.pipelineExecutableInfo && v12.runtimeDescriptorArray && v13.subgroupSizeControl);
    REQUIRE(!mesh || (mesh_features.meshShader && v13.dynamicRendering));
    float priority=1.0f;
    VkDeviceQueueCreateInfo q={.sType=VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,.queueFamilyIndex=family,.queueCount=1,.pQueuePriorities=&priority};
    const char *extensions[]={VK_KHR_PIPELINE_EXECUTABLE_PROPERTIES_EXTENSION_NAME,VK_EXT_MESH_SHADER_EXTENSION_NAME};
    VkDeviceCreateInfo dci={.sType=VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,.pNext=&features,.queueCreateInfoCount=1,.pQueueCreateInfos=&q,.enabledExtensionCount=mesh ? 2 : 1,.ppEnabledExtensionNames=extensions};
    VkDevice device;
    CHECK(vkCreateDevice(physical,&dci,NULL,&device));
    // Explicit, reflected set/binding/type/count tuples for compute fixtures.
    // The existing one-binding layout is retained for earlier harness users.
    VkDescriptorSetLayoutBinding bindings[8][32]={0};
    uint32_t counts[8]={0}, set_count=1;
    const char *spec=getenv("ACO_DESCRIPTOR_LAYOUT");
    if (spec) {
        char *copy=strdup(spec); REQUIRE(copy);
        char *save=NULL;
        for (char *part=strtok_r(copy,",",&save);part;part=strtok_r(NULL,",",&save)) {
            unsigned s,b,type,count; char extra;
            REQUIRE(sscanf(part,"%u:%u:%u:%u%c",&s,&b,&type,&count,&extra)==4);
            REQUIRE(s<8 && s<props.properties.limits.maxBoundDescriptorSets && counts[s]<32 &&
                count>0 && count<=256 && (type==0 || type==1));
            for (uint32_t i=0;i<counts[s];++i) REQUIRE(bindings[s][i].binding!=b);
            bindings[s][counts[s]++]=(VkDescriptorSetLayoutBinding){
                .binding=b,.descriptorType=type ? VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER : VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,
                .descriptorCount=count,.stageFlags=(mesh ? VK_SHADER_STAGE_FRAGMENT_BIT : VK_SHADER_STAGE_COMPUTE_BIT)};
            if(s+1>set_count) set_count=s+1;
        }
        free(copy);
        REQUIRE(counts[0] || set_count>1);
    } else {
        bindings[0][0]=(VkDescriptorSetLayoutBinding){.binding=0,.descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,.descriptorCount=16,.stageFlags=VK_SHADER_STAGE_COMPUTE_BIT};
        counts[0]=1;
    }
    VkDescriptorSetLayout sets[8]={0};
    for(uint32_t s=0;s<set_count;++s) {
        VkDescriptorSetLayoutCreateInfo dlci={.sType=VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO,.bindingCount=counts[s],.pBindings=bindings[s]};
        CHECK(vkCreateDescriptorSetLayout(device,&dlci,NULL,&sets[s]));
    }
    VkPushConstantRange pc={.stageFlags=mesh ? VK_SHADER_STAGE_FRAGMENT_BIT : VK_SHADER_STAGE_COMPUTE_BIT,.size=words*4};
    VkPipelineLayoutCreateInfo plci={.sType=VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,.setLayoutCount=set_count,.pSetLayouts=sets,.pushConstantRangeCount=words ? 1 : 0,.pPushConstantRanges=words ? &pc : NULL};
    VkPipelineLayout layout;
    CHECK(vkCreatePipelineLayout(device,&plci,NULL,&layout));
    VkShaderModuleCreateInfo smci={.sType=VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,.codeSize=(size_t)len,.pCode=code};
    VkShaderModule module;
    CHECK(vkCreateShaderModule(device,&smci,NULL,&module));
    free(code);
    VkPipelineShaderStageRequiredSubgroupSizeCreateInfo sg={.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO,.requiredSubgroupSize=wave};
    VkComputePipelineCreateInfo cp={.sType=VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO,.flags=VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR|VK_PIPELINE_CREATE_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR,.stage={.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,.pNext=&sg,.stage=VK_SHADER_STAGE_COMPUTE_BIT,.module=module,.pName="main"},.layout=layout};
    VkPipeline pipeline;
    VkShaderModule fragment = VK_NULL_HANDLE;
    if (!mesh) {
        CHECK(vkCreateComputePipelines(device,VK_NULL_HANDLE,1,&cp,NULL,&pipeline));
    } else {
        FILE *ff = fopen(argv[5],"rb"); REQUIRE(ff);
        REQUIRE(!fseek(ff,0,SEEK_END));
        long flen=ftell(ff); REQUIRE(flen>20 && flen%4==0);
        rewind(ff);
        uint32_t *fcode=malloc((size_t)flen); REQUIRE(fcode);
        REQUIRE(fread(fcode,1,(size_t)flen,ff)==(size_t)flen && fcode[0]==0x07230203);
        fclose(ff);
        VkShaderModuleCreateInfo fm={.sType=VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,.codeSize=(size_t)flen,.pCode=fcode};
        CHECK(vkCreateShaderModule(device,&fm,NULL,&fragment));
        free(fcode);
        VkPipelineShaderStageCreateInfo stages[]={
            {.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,.pNext=fixed_wave ? &sg : NULL,.stage=VK_SHADER_STAGE_MESH_BIT_EXT,.module=module,.pName="main"},
            {.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,.stage=VK_SHADER_STAGE_FRAGMENT_BIT,.module=fragment,.pName="main"}
        };
        VkViewport viewport={.width=16,.height=16,.maxDepth=1};
        VkRect2D scissor={.extent={16,16}};
        VkPipelineViewportStateCreateInfo vp={.sType=VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO,.viewportCount=1,.pViewports=&viewport,.scissorCount=1,.pScissors=&scissor};
        VkPipelineRasterizationStateCreateInfo rs={.sType=VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO,.polygonMode=VK_POLYGON_MODE_FILL,.cullMode=VK_CULL_MODE_NONE,.frontFace=VK_FRONT_FACE_COUNTER_CLOCKWISE,.lineWidth=1};
        VkPipelineMultisampleStateCreateInfo ms={.sType=VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO,.rasterizationSamples=VK_SAMPLE_COUNT_1_BIT};
        VkPipelineColorBlendAttachmentState blend={.colorWriteMask=0xf};
        VkPipelineColorBlendStateCreateInfo cb={.sType=VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO,.attachmentCount=1,.pAttachments=&blend};
        VkFormat format=VK_FORMAT_R32G32B32A32_SFLOAT;
        VkPipelineDepthStencilStateCreateInfo ds={.sType=VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO,.depthTestEnable=VK_TRUE,.depthWriteEnable=VK_FALSE,.depthCompareOp=VK_COMPARE_OP_LESS,.stencilTestEnable=VK_FALSE};
        VkPipelineRenderingCreateInfo rendering={.sType=VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO,.colorAttachmentCount=1,.pColorAttachmentFormats=&format,.depthAttachmentFormat=VK_FORMAT_D32_SFLOAT_S8_UINT,.stencilAttachmentFormat=VK_FORMAT_D32_SFLOAT_S8_UINT};
        VkGraphicsPipelineCreateInfo gp={.sType=VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO,.pNext=&rendering,.flags=VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR|VK_PIPELINE_CREATE_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR,.stageCount=2,.pStages=stages,.pViewportState=&vp,.pRasterizationState=&rs,.pMultisampleState=&ms,.pColorBlendState=&cb,.pDepthStencilState=&ds,.layout=layout};
        CHECK(vkCreateGraphicsPipelines(device,VK_NULL_HANDLE,1,&gp,NULL,&pipeline));
        printf("NGG_GRAPHICS_PIPELINE requested_wave=%u forced=%d\n",wave,fixed_wave);
    }
    PFN_vkGetPipelineExecutablePropertiesKHR get_props=(void*)vkGetDeviceProcAddr(device,"vkGetPipelineExecutablePropertiesKHR");
    PFN_vkGetPipelineExecutableStatisticsKHR get_stats=(void*)vkGetDeviceProcAddr(device,"vkGetPipelineExecutableStatisticsKHR");
    PFN_vkGetPipelineExecutableInternalRepresentationsKHR get_ir=(void*)vkGetDeviceProcAddr(device,"vkGetPipelineExecutableInternalRepresentationsKHR");
    REQUIRE(get_props && get_stats && get_ir);
    VkPipelineInfoKHR pi={.sType=VK_STRUCTURE_TYPE_PIPELINE_INFO_KHR,.pipeline=pipeline};
    n=0; CHECK(get_props(device,&pi,&n,NULL)); REQUIRE(mesh ? n>=1 : n==1);
    uint32_t num_exec=n;
    VkPipelineExecutablePropertiesKHR *eps=calloc(n,sizeof(*eps)); REQUIRE(eps);
    for(uint32_t i=0;i<n;++i) eps[i].sType=VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_PROPERTIES_KHR;
    CHECK(get_props(device,&pi,&n,eps));
    int saw_mesh=0;
    for(uint32_t e=0;e<num_exec;++e) {
    VkPipelineExecutablePropertiesKHR ep=eps[e];
    if (mesh && (ep.stages & VK_SHADER_STAGE_MESH_BIT_EXT)) {
        saw_mesh=1;
        REQUIRE(!fixed_wave || ep.subgroupSize==wave);
    }
    REQUIRE(mesh || ep.subgroupSize==wave);
    printf("ACO_EXECUTABLE %s wave=%u stages=0x%x\n",ep.name,ep.subgroupSize,ep.stages);
    VkPipelineExecutableInfoKHR ei={.sType=VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INFO_KHR,.pipeline=pipeline,.executableIndex=e};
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
    }
    free(eps);
    REQUIRE(!mesh || saw_mesh);
    vkDestroyPipeline(device,pipeline,NULL);
    if (fragment) vkDestroyShaderModule(device,fragment,NULL);
    vkDestroyShaderModule(device,module,NULL);
    vkDestroyPipelineLayout(device,layout,NULL);
    for(uint32_t s=0;s<set_count;++s) vkDestroyDescriptorSetLayout(device,sets[s],NULL);
    vkDestroyDevice(device,NULL);
    vkDestroyInstance(instance,NULL);
    puts("ACO_COMPILE_ONLY_OK");
    return 0;
}
