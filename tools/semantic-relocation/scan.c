/* SPDX-License-Identifier: GPL-3.0-only */
#include <vulkan/vulkan.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#define CHECK(x) do { VkResult r=(x); if(r!=VK_SUCCESS){fprintf(stderr,"%s: %d\n",#x,r);exit(1);} } while(0)
#define REQUIRE(x) do { if(!(x)){fprintf(stderr,"failed: %s\n",#x);exit(1);} } while(0)
enum { STRIDE=2051, HEAPS=32 };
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
static void execute(VkPipeline p,VkPipelineLayout layout,VkDescriptorSet set,Buffer out,const uint32_t *want,
    uint32_t groups,uint32_t n,int block,int arm,int candidate,int report) {
    VkCommandBufferAllocateInfo ai={.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,.commandPool=pool,
        .level=VK_COMMAND_BUFFER_LEVEL_PRIMARY,.commandBufferCount=1};
    VkCommandBuffer cmd;CHECK(vkAllocateCommandBuffers(dev,&ai,&cmd));
    VkCommandBufferBeginInfo bi={.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,.flags=VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT};
    CHECK(vkBeginCommandBuffer(cmd,&bi));
    vkCmdResetQueryPool(cmd,query,0,2);vkCmdFillBuffer(cmd,out.buf,0,out.size,0xdeadbeefu);
    VkMemoryBarrier transfer={.sType=VK_STRUCTURE_TYPE_MEMORY_BARRIER,.srcAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT,
        .dstAccessMask=VK_ACCESS_SHADER_WRITE_BIT};
    vkCmdPipelineBarrier(cmd,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,0,1,&transfer,0,0,0,0);
    vkCmdBindPipeline(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,p);
    vkCmdBindDescriptorSets(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,layout,0,1,&set,0,0);
    vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,query,0);
    vkCmdDispatch(cmd,groups,1,1);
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
    if(report)printf("RELOCATION_EXACT n=%u block=%d arm=%d candidate=%d gpu_ms=%.9f submit_ms=%.9f\n",n,block,arm,candidate,delta*tick_ns/1e6,elapsed);
    vkFreeCommandBuffers(dev,pool,1,&cmd);
}
int main(int argc,char **argv){
    REQUIRE(argc==4);
    int blocks=atoi(argv[3]);REQUIRE(blocks==4||blocks==8);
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
    VkPipeline pipes[2]={pipeline(argv[1],layout),pipeline(argv[2],layout)};
    VkDescriptorPoolSize ps={VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,3};
    VkDescriptorPoolCreateInfo dpi={.sType=VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO,.maxSets=1,.poolSizeCount=1,.pPoolSizes=&ps};
    VkDescriptorPool dp;CHECK(vkCreateDescriptorPool(dev,&dpi,0,&dp));VkDescriptorSet set;
    VkDescriptorSetAllocateInfo dai={.sType=VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO,.descriptorPool=dp,.descriptorSetCount=1,.pSetLayouts=&sl};
    CHECK(vkAllocateDescriptorSets(dev,&dai,&set));
    const uint32_t sizes[]={65,512,4096}, caps[]={0,1,63,64,65,256,1024,1024};
    for(size_t z=0;z<3;z++){
        uint32_t n=sizes[z], groups=HEAPS*2;
        Buffer nodes=buffer((VkDeviceSize)HEAPS*n*16), jobs=buffer(groups*16), out=buffer((VkDeviceSize)groups*STRIDE*4);
        uint32_t *want=malloc(out.size),*order=malloc(n*4);REQUIRE(want&&order);
        for(size_t k=0;k<out.size/4;k++)want[k]=0xdeadbeef;
        for(uint32_t h=0;h<HEAPS;h++){
            for(uint32_t i=0;i<n;i++)order[i]=h*n+i;
            for(uint32_t i=n-1;i>0;i--){uint32_t j=random_word()%(i+1),t=order[i];order[i]=order[j];order[j]=t;}
            for(uint32_t i=0;i<n;i++){
                uint32_t *node=nodes.p+order[i]*4;
                node[0]=i+1<n?order[i+1]:UINT32_MAX;node[1]=i?order[i-1]:UINT32_MAX;
                node[2]=random_word();node[3]=random_word()%7;
            }
            for(uint32_t rev=0;rev<2;rev++){
                uint32_t g=h*2+rev,cap=caps[(h+rev)%8],rounds=h%7==0?1:4096;
                uint32_t length=h==0?0:n;
                uint32_t *j=jobs.p+g*4,*w=want+g*STRIDE;
                j[0]=length?order[rev?n-1:0]:UINT32_MAX;j[1]=cap;j[2]=rounds;j[3]=0;
                // oracle uses original permutation, not links or either GPU implementation
                uint32_t seen=0,total=0;
                for(uint32_t r=0;r<rounds && seen<length && total<cap;r++){
                    uint32_t stop=seen+64<length?seen+64:length;
                    while(seen<stop){
                        uint32_t id=order[rev?n-1-seen:seen],*node=nodes.p+id*4;
                        int used=node[2]&1,ok=rev?used:(!used&&node[3]>=2);
                        if(ok){if(total<cap){w[3+total*2]=id;w[4+total*2]=node[2];}total++;}
                        seen++;
                    }
                }
                w[0]=total<cap?total:cap;w[1]=seen==length?UINT32_MAX:order[rev?n-1-seen:seen];w[2]=seen;
            }
        }
        Buffer bufs[]={nodes,jobs,out};VkDescriptorBufferInfo infos[3];VkWriteDescriptorSet writes[3];
        for(int i=0;i<3;i++){infos[i]=(VkDescriptorBufferInfo){bufs[i].buf,0,bufs[i].size};
            writes[i]=(VkWriteDescriptorSet){.sType=VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET,.dstSet=set,.dstBinding=i,.descriptorCount=1,.descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,.pBufferInfo=&infos[i]};}
        vkUpdateDescriptorSets(dev,3,writes,0,0);
        for(int c=0;c<2;c++)execute(pipes[c],layout,set,out,want,groups,n,-1,0,c,0);
        for(int b=0;b<blocks;b++)for(int a=0;a<4;a++){
            int candidate=((a==1||a==2)^(b&1));execute(pipes[candidate],layout,set,out,want,groups,n,b,a,candidate,1);
        }
        free(order);free(want);release(nodes);release(jobs);release(out);
    }
    vkDestroyDescriptorPool(dev,dp,0);for(int i=0;i<2;i++)vkDestroyPipeline(dev,pipes[i],0);
    vkDestroyPipelineLayout(dev,layout,0);vkDestroyDescriptorSetLayout(dev,sl,0);vkDestroyQueryPool(dev,query,0);
    vkDestroyCommandPool(dev,pool,0);vkDestroyDevice(dev,0);vkDestroyInstance(instance,0);
    printf("RELOCATION_COMPLETE blocks=%d rows=%d\n",blocks,blocks*4*3);return 0;
}
