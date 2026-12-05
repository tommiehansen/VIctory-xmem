/* SPDX-License-Identifier: GPL-3.0-only */
#include <vulkan/vulkan.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#define CHECK(x) do { VkResult r=(x); if(r!=VK_SUCCESS){fprintf(stderr,"%s: %d\n",#x,r);exit(1);} } while(0)
#define REQUIRE(x) do { if(!(x)){fprintf(stderr,"failed: %s\n",#x);exit(1);} } while(0)
enum { OBSERVED=1, NEIGHBOR=2, ALIAS=4, EXTERNAL_EFFECT=8 };
typedef struct { VkBuffer buf; VkDeviceMemory mem; uint32_t *p; VkDeviceSize size; } Buffer;
static VkDevice dev;
static VkPhysicalDevice phys;
static VkQueue queue;
static VkCommandPool pool;
static VkQueryPool query;
static uint32_t valid_bits;
static float tick_ns;
static uint32_t rng=0x9e3779b9u;
static uint32_t random_word(void){rng^=rng<<13;rng^=rng>>17;rng^=rng<<5;return rng;}
static Buffer buffer(VkDeviceSize size) {
    Buffer b={.size=size};
    VkBufferCreateInfo ci={.sType=VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,.size=size,
        .usage=VK_BUFFER_USAGE_STORAGE_BUFFER_BIT|VK_BUFFER_USAGE_TRANSFER_DST_BIT};
    CHECK(vkCreateBuffer(dev,&ci,0,&b.buf));
    VkMemoryRequirements req; vkGetBufferMemoryRequirements(dev,b.buf,&req);
    VkPhysicalDeviceMemoryProperties mp; vkGetPhysicalDeviceMemoryProperties(phys,&mp);
    uint32_t i=0;
    for(;i<mp.memoryTypeCount;i++) if((req.memoryTypeBits&(1u<<i)) &&
        (mp.memoryTypes[i].propertyFlags&6)==6) break;
    REQUIRE(i<mp.memoryTypeCount);
    VkMemoryAllocateInfo ai={.sType=VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,.allocationSize=req.size,.memoryTypeIndex=i};
    CHECK(vkAllocateMemory(dev,&ai,0,&b.mem)); CHECK(vkBindBufferMemory(dev,b.buf,b.mem,0));
    CHECK(vkMapMemory(dev,b.mem,0,size,0,(void**)&b.p)); return b;
}
static void release(Buffer b){vkUnmapMemory(dev,b.mem);vkDestroyBuffer(dev,b.buf,0);vkFreeMemory(dev,b.mem,0);}
static VkPipeline pipeline(const char *path,VkPipelineLayout layout) {
    FILE *f=fopen(path,"rb"); REQUIRE(f); REQUIRE(!fseek(f,0,SEEK_END));
    long n=ftell(f); REQUIRE(n>0 && n%4==0); rewind(f);
    uint32_t *code=malloc(n); REQUIRE(code && fread(code,1,n,f)==(size_t)n); fclose(f);
    VkShaderModuleCreateInfo mi={.sType=VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,.codeSize=n,.pCode=code};
    VkShaderModule m; CHECK(vkCreateShaderModule(dev,&mi,0,&m));free(code);
    VkComputePipelineCreateInfo ci={.sType=VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO,.layout=layout,
        .stage={.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,.stage=VK_SHADER_STAGE_COMPUTE_BIT,.module=m,.pName="main"}};
    VkPipeline p; CHECK(vkCreateComputePipelines(dev,VK_NULL_HANDLE,1,&ci,0,&p));vkDestroyShaderModule(dev,m,0);return p;
}
static double now_ms(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return 1000.0*t.tv_sec+t.tv_nsec/1e6;}
// The only admitted graph is decode -> {visibility, material} -> join.
typedef struct { uint32_t reads, writes; } Node;
static int can_fuse(const Node *nodes, size_t count, uint32_t flags) {
    const Node expected[]={{1,2},{2,4},{2,8},{4|8,16}};
    if(count!=4 || flags!=0) return 0;
    for(size_t i=0;i<count;i++) if(nodes[i].reads!=expected[i].reads || nodes[i].writes!=expected[i].writes) return 0;
    return 1;
}
static void execute(const VkPipeline *pipes,VkPipelineLayout layout,VkDescriptorSet set,Buffer out,const uint32_t *want,
    uint32_t groups,uint32_t n,uint32_t mode,int block,int arm,int candidate,int fused,int report) {
    VkCommandBufferAllocateInfo ai={.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,.commandPool=pool,
        .level=VK_COMMAND_BUFFER_LEVEL_PRIMARY,.commandBufferCount=1};
    VkCommandBuffer cmd;CHECK(vkAllocateCommandBuffers(dev,&ai,&cmd));
    VkCommandBufferBeginInfo bi={.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,.flags=VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT};
    CHECK(vkBeginCommandBuffer(cmd,&bi));
    vkCmdResetQueryPool(cmd,query,0,2);vkCmdFillBuffer(cmd,out.buf,0,out.size,0xdeadbeefu);
    VkMemoryBarrier transfer={.sType=VK_STRUCTURE_TYPE_MEMORY_BARRIER,.srcAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT,
        .dstAccessMask=VK_ACCESS_SHADER_WRITE_BIT};
    vkCmdPipelineBarrier(cmd,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,0,1,&transfer,0,0,0,0);
    vkCmdBindDescriptorSets(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,layout,0,1,&set,0,0);
    vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,query,0);
    VkMemoryBarrier dependency={.sType=VK_STRUCTURE_TYPE_MEMORY_BARRIER,
        .srcAccessMask=VK_ACCESS_SHADER_WRITE_BIT,.dstAccessMask=VK_ACCESS_SHADER_READ_BIT};
    if(fused){
        vkCmdBindPipeline(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,pipes[4]);
        vkCmdDispatch(cmd,groups,1,1);
    }else{
        for(int pass=0;pass<4;pass++){
            if(pass) vkCmdPipelineBarrier(cmd,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,0,1,&dependency,0,0,0,0);
            vkCmdBindPipeline(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,pipes[pass]);
            vkCmdDispatch(cmd,groups,1,1);
        }
    }
    vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,query,1);
    VkMemoryBarrier host={.sType=VK_STRUCTURE_TYPE_MEMORY_BARRIER,.srcAccessMask=VK_ACCESS_SHADER_WRITE_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,
        .dstAccessMask=VK_ACCESS_HOST_READ_BIT};
    vkCmdPipelineBarrier(cmd,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT|VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,0,1,&host,0,0,0,0);
    CHECK(vkEndCommandBuffer(cmd));
    VkSubmitInfo si={.sType=VK_STRUCTURE_TYPE_SUBMIT_INFO,.commandBufferCount=1,.pCommandBuffers=&cmd};
    double begin=now_ms();CHECK(vkQueueSubmit(queue,1,&si,VK_NULL_HANDLE));CHECK(vkQueueWaitIdle(queue));double elapsed=now_ms()-begin;
    uint64_t ts[2];CHECK(vkGetQueryPoolResults(dev,query,0,2,sizeof(ts),ts,8,VK_QUERY_RESULT_64_BIT|VK_QUERY_RESULT_WAIT_BIT));
    uint64_t delta=ts[1]-ts[0];if(valid_bits<64)delta&=(UINT64_C(1)<<valid_bits)-1;
    for(size_t i=0;i<out.size/4;i++) if(out.p[i]!=want[i]){
        fprintf(stderr,"mismatch n=%u candidate=%d word=%zu got=%08x want=%08x\n",n,candidate,i,out.p[i],want[i]);exit(1);}
    if(report)printf("GRAPH_EXACT n=%u mode=%u block=%d arm=%d candidate=%d fused=%d dispatches=%d intermediate_bytes=%llu gpu_ms=%.9f submit_ms=%.9f\n",
        n,mode,block,arm,candidate,fused,fused?1:4,(unsigned long long)(fused?0:28ull*n),delta*tick_ns/1e6,elapsed);
    vkFreeCommandBuffers(dev,pool,1,&cmd);
}
int main(int argc,char **argv){
    REQUIRE(argc==7);
    int blocks=atoi(argv[6]);REQUIRE(blocks==4||blocks==8);
    VkApplicationInfo app={.sType=VK_STRUCTURE_TYPE_APPLICATION_INFO,.apiVersion=VK_API_VERSION_1_1};
    VkInstanceCreateInfo ii={.sType=VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,.pApplicationInfo=&app};
    VkInstance instance;CHECK(vkCreateInstance(&ii,0,&instance));
    uint32_t count=0;CHECK(vkEnumeratePhysicalDevices(instance,&count,0));REQUIRE(count==1);
    CHECK(vkEnumeratePhysicalDevices(instance,&count,&phys));
    VkPhysicalDeviceProperties props;vkGetPhysicalDeviceProperties(phys,&props);
    printf("adapter=%s type=%u vendor=%x\n",props.deviceName,props.deviceType,props.vendorID);tick_ns=props.limits.timestampPeriod;
    REQUIRE(props.limits.maxComputeWorkGroupInvocations>=64);
    uint32_t qn=0;vkGetPhysicalDeviceQueueFamilyProperties(phys,&qn,0);VkQueueFamilyProperties *qs=calloc(qn,sizeof(*qs));
    vkGetPhysicalDeviceQueueFamilyProperties(phys,&qn,qs);uint32_t family=0;
    for(;family<qn;family++)if(qs[family].queueFlags&VK_QUEUE_COMPUTE_BIT && qs[family].timestampValidBits)break;
    REQUIRE(family<qn);valid_bits=qs[family].timestampValidBits;free(qs);
    float priority=1;VkDeviceQueueCreateInfo qi={.sType=VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,.queueFamilyIndex=family,.queueCount=1,.pQueuePriorities=&priority};
    VkDeviceCreateInfo di={.sType=VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,.queueCreateInfoCount=1,.pQueueCreateInfos=&qi};
    CHECK(vkCreateDevice(phys,&di,0,&dev));vkGetDeviceQueue(dev,family,0,&queue);
    VkCommandPoolCreateInfo pi={.sType=VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,.queueFamilyIndex=family};
    CHECK(vkCreateCommandPool(dev,&pi,0,&pool));VkQueryPoolCreateInfo qpi={.sType=VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO,.queryType=VK_QUERY_TYPE_TIMESTAMP,.queryCount=2};
    CHECK(vkCreateQueryPool(dev,&qpi,0,&query));
    VkDescriptorSetLayoutBinding bindings[3];for(int i=0;i<3;i++)bindings[i]=(VkDescriptorSetLayoutBinding){.binding=i,.descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,.descriptorCount=1,.stageFlags=VK_SHADER_STAGE_COMPUTE_BIT};
    VkDescriptorSetLayoutCreateInfo sli={.sType=VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO,.bindingCount=3,.pBindings=bindings};
    VkDescriptorSetLayout sl;CHECK(vkCreateDescriptorSetLayout(dev,&sli,0,&sl));
    VkPipelineLayoutCreateInfo pli={.sType=VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,.setLayoutCount=1,.pSetLayouts=&sl};
    VkPipelineLayout layout;CHECK(vkCreatePipelineLayout(dev,&pli,0,&layout));
    VkPipeline pipes[5];for(int i=0;i<5;i++)pipes[i]=pipeline(argv[i+1],layout);
    VkDescriptorPoolSize ps={VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,3};
    VkDescriptorPoolCreateInfo dpi={.sType=VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO,.maxSets=1,.poolSizeCount=1,.pPoolSizes=&ps};
    VkDescriptorPool dp;CHECK(vkCreateDescriptorPool(dev,&dpi,0,&dp));VkDescriptorSet set;
    VkDescriptorSetAllocateInfo dai={.sType=VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO,.descriptorPool=dp,.descriptorSetCount=1,.pSetLayouts=&sl};
    CHECK(vkAllocateDescriptorSets(dev,&dai,&set));
    const Node graph[]={{1,2},{2,4},{2,8},{4|8,16}};
    Node different[]={{1,2},{2,4},{2,8},{2|8,16}};
    REQUIRE(can_fuse(graph,4,0));
    REQUIRE(!can_fuse(graph,3,0)); REQUIRE(!can_fuse(different,4,0));
    REQUIRE(!can_fuse(graph,4,OBSERVED)); REQUIRE(!can_fuse(graph,4,NEIGHBOR));
    REQUIRE(!can_fuse(graph,4,ALIAS)); REQUIRE(!can_fuse(graph,4,EXTERNAL_EFFECT));
    const uint32_t sizes[]={63,2049,131071};
    for(size_t z=0;z<3;z++)for(uint32_t mode=0;mode<3;mode++){
        uint32_t n=sizes[z], stride=n+1, groups=(n+63)/64;
        Buffer input=buffer((VkDeviceSize)stride*4), config=buffer(16), out=buffer((VkDeviceSize)stride*16);
        uint32_t *want=malloc(out.size),*fused_want=malloc(out.size);REQUIRE(want&&fused_want);
        config.p[0]=n;config.p[1]=stride;config.p[2]=mode;config.p[3]=0;
        for(uint32_t i=0;i<stride;i++)input.p[i]=random_word();
        for(size_t i=0;i<out.size/4;i++)want[i]=fused_want[i]=0xdeadbeef;
        // Independent scalar oracle for all four arrays and the unused tail.
        for(uint32_t i=0;i<n;i++){
            uint32_t x=input.p[i],a=(x&65535u)*17u+(x>>16)*31u;
            want[i]=a;want[stride+i]=(a&255u)<117u ? 1u:0u;
            want[2*stride+i]=(a^(a>>7))*2654435761u;
        }
        for(uint32_t i=0;i<n;i++){
            uint32_t j=mode==NEIGHBOR?(i?i-1:0):i;
            uint32_t value=want[stride+j]?want[2*stride+i]^0x83a6f2d1u:0;
            want[3*stride+i]=fused_want[3*stride+i]=value;
        }
        Buffer bufs[]={input,config,out};VkDescriptorBufferInfo infos[3];VkWriteDescriptorSet writes[3];
        for(int i=0;i<3;i++){infos[i]=(VkDescriptorBufferInfo){bufs[i].buf,0,bufs[i].size};
            writes[i]=(VkWriteDescriptorSet){.sType=VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET,.dstSet=set,.dstBinding=i,.descriptorCount=1,.descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,.pBufferInfo=&infos[i]};}
        vkUpdateDescriptorSets(dev,3,writes,0,0);
        int eligible=can_fuse(graph,4,mode);REQUIRE(eligible==(mode==0));
        for(int arm=0;arm<2;arm++)execute(pipes,layout,set,out,arm&&eligible?fused_want:want,groups,n,mode,-1,0,arm,arm&&eligible,0);
        for(int b=0;b<blocks;b++)for(int a=0;a<4;a++){
            int candidate=((a==1||a==2)^(b&1)),fused=candidate&&eligible;
            execute(pipes,layout,set,out,fused?fused_want:want,groups,n,mode,b,a,candidate,fused,1);
        }
        free(want);free(fused_want);release(input);release(config);release(out);
    }
    vkDestroyDescriptorPool(dev,dp,0);for(int i=0;i<5;i++)vkDestroyPipeline(dev,pipes[i],0);
    vkDestroyPipelineLayout(dev,layout,0);vkDestroyDescriptorSetLayout(dev,sl,0);vkDestroyQueryPool(dev,query,0);
    vkDestroyCommandPool(dev,pool,0);vkDestroyDevice(dev,0);vkDestroyInstance(instance,0);
    printf("GRAPH_COMPLETE blocks=%d rows=%d\n",blocks,blocks*4*9);return 0;
}
