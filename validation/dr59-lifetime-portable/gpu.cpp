// Representative Vulkan queue/fence workload; no D3D12 equivalence claim.
#include <vulkan/vulkan.h>
#include <array>
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <cstring>
#include <vector>
static void check(VkResult r){if(r!=VK_SUCCESS){std::fprintf(stderr,"VkResult=%d\n",r);std::exit(2);}}
static void need(bool ok){if(!ok)std::abort();}
static VkInstance instance;
static VkPhysicalDevice physical;
static VkDevice device;
static VkQueue queue;
static VkCommandPool pool;
static VkQueryPool queries;
static VkSemaphore timeline;
static VkBuffer buffer;
static VkDeviceMemory memory;
static uint32_t* mapped;
static std::array<VkCommandBuffer,8> commands;
static uint64_t value=0;
static uint32_t bits;
static float period;
extern "C" void gpu_init(){
	VkApplicationInfo app{VK_STRUCTURE_TYPE_APPLICATION_INFO};app.apiVersion=VK_API_VERSION_1_2;
	VkInstanceCreateInfo ci{VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO};ci.pApplicationInfo=&app;check(vkCreateInstance(&ci,nullptr,&instance));
	uint32_t n=0;check(vkEnumeratePhysicalDevices(instance,&n,nullptr));need(n>0);
	std::vector<VkPhysicalDevice> devices(n);check(vkEnumeratePhysicalDevices(instance,&n,devices.data()));
	for(auto p:devices){VkPhysicalDeviceProperties prop{};vkGetPhysicalDeviceProperties(p,&prop);if(prop.vendorID==0x1002 && prop.deviceType==VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU){physical=p;period=prop.limits.timestampPeriod;std::printf("DR59_DEVICE %s driver=%u\n",prop.deviceName,prop.driverVersion);break;}}
	need(physical!=VK_NULL_HANDLE);
	vkGetPhysicalDeviceQueueFamilyProperties(physical,&n,nullptr);std::vector<VkQueueFamilyProperties> families(n);vkGetPhysicalDeviceQueueFamilyProperties(physical,&n,families.data());
	uint32_t family=0;for(;family<n;family++)if((families[family].queueFlags&VK_QUEUE_COMPUTE_BIT)&&families[family].timestampValidBits)break;
	need(family<n);bits=families[family].timestampValidBits;
	float priority=1;VkDeviceQueueCreateInfo q{VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO};q.queueFamilyIndex=family;q.queueCount=1;q.pQueuePriorities=&priority;
	VkPhysicalDeviceTimelineSemaphoreFeatures tf{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES};tf.timelineSemaphore=VK_TRUE;
	VkDeviceCreateInfo dc{VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO};dc.pNext=&tf;dc.queueCreateInfoCount=1;dc.pQueueCreateInfos=&q;check(vkCreateDevice(physical,&dc,nullptr,&device));vkGetDeviceQueue(device,family,0,&queue);
	VkSemaphoreTypeCreateInfo st{VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO};st.semaphoreType=VK_SEMAPHORE_TYPE_TIMELINE;
	VkSemaphoreCreateInfo sc{VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO};sc.pNext=&st;check(vkCreateSemaphore(device,&sc,nullptr,&timeline));
	VkBufferCreateInfo bc{VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO};bc.size=9*256;bc.usage=VK_BUFFER_USAGE_TRANSFER_DST_BIT;bc.sharingMode=VK_SHARING_MODE_EXCLUSIVE;check(vkCreateBuffer(device,&bc,nullptr,&buffer));
	VkMemoryRequirements req{};vkGetBufferMemoryRequirements(device,buffer,&req);
	VkPhysicalDeviceMemoryProperties mp{};vkGetPhysicalDeviceMemoryProperties(physical,&mp);
	uint32_t mt=0;for(;mt<mp.memoryTypeCount;mt++)if((req.memoryTypeBits&(1u<<mt))&&(mp.memoryTypes[mt].propertyFlags&(VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT|VK_MEMORY_PROPERTY_HOST_COHERENT_BIT))==(VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT|VK_MEMORY_PROPERTY_HOST_COHERENT_BIT))break;
	need(mt<mp.memoryTypeCount);
	VkMemoryAllocateInfo ma{VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO};ma.allocationSize=req.size;ma.memoryTypeIndex=mt;check(vkAllocateMemory(device,&ma,nullptr,&memory));check(vkBindBufferMemory(device,buffer,memory,0));void* data=nullptr;check(vkMapMemory(device,memory,0,VK_WHOLE_SIZE,0,&data));mapped=static_cast<uint32_t*>(data);
	VkCommandPoolCreateInfo pc{VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO};pc.queueFamilyIndex=family;check(vkCreateCommandPool(device,&pc,nullptr,&pool));
	VkCommandBufferAllocateInfo ca{VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO};ca.commandPool=pool;ca.level=VK_COMMAND_BUFFER_LEVEL_PRIMARY;ca.commandBufferCount=8;check(vkAllocateCommandBuffers(device,&ca,commands.data()));
	VkQueryPoolCreateInfo qc{VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO};qc.queryType=VK_QUERY_TYPE_TIMESTAMP;qc.queryCount=16;check(vkCreateQueryPool(device,&qc,nullptr,&queries));
	for(uint32_t i=0;i<8;i++){
		auto cmd=commands[i];VkCommandBufferBeginInfo begin{VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO};check(vkBeginCommandBuffer(cmd,&begin));vkCmdResetQueryPool(cmd,queries,i*2,2);
		vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,queries,i*2);vkCmdFillBuffer(cmd,buffer,i*256,256,i+1);vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,queries,i*2+1);
		VkBufferMemoryBarrier b{VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER};b.srcAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT;b.dstAccessMask=VK_ACCESS_HOST_READ_BIT;b.srcQueueFamilyIndex=b.dstQueueFamilyIndex=VK_QUEUE_FAMILY_IGNORED;b.buffer=buffer;b.offset=i*256;b.size=256;
		vkCmdPipelineBarrier(cmd,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,0,0,nullptr,1,&b,0,nullptr);check(vkEndCommandBuffer(cmd));
	}
}
extern "C" void gpu_begin(){for(size_t i=0;i<9*64;i++)mapped[i]=0xdeadbeef;}
extern "C" uint64_t gpu_submit(size_t slot){
	need(slot<8);++value;VkTimelineSemaphoreSubmitInfo t{VK_STRUCTURE_TYPE_TIMELINE_SEMAPHORE_SUBMIT_INFO};t.signalSemaphoreValueCount=1;t.pSignalSemaphoreValues=&value;
	VkSubmitInfo s{VK_STRUCTURE_TYPE_SUBMIT_INFO};s.pNext=&t;s.commandBufferCount=1;s.pCommandBuffers=&commands[slot];s.signalSemaphoreCount=1;s.pSignalSemaphores=&timeline;check(vkQueueSubmit(queue,1,&s,VK_NULL_HANDLE));return value;
}
extern "C" uint64_t gpu_complete(){uint64_t v=0;check(vkGetSemaphoreCounterValue(device,timeline,&v));return v;}
extern "C" void gpu_wait(uint64_t v){VkSemaphoreWaitInfo w{VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO};w.semaphoreCount=1;w.pSemaphores=&timeline;w.pValues=&v;check(vkWaitSemaphores(device,&w,60000000000ull));}
extern "C" uint64_t gpu_exact(size_t count){
	need(count==8);
	for(size_t i=0;i<9*64;i++)need(mapped[i]==(i<count*64?i/64+1:0xdeadbeef));
	uint64_t ts[16]{};check(vkGetQueryPoolResults(device,queries,0,16,sizeof(ts),ts,8,VK_QUERY_RESULT_64_BIT|VK_QUERY_RESULT_WAIT_BIT));
	uint64_t mask=bits==64?UINT64_MAX:((uint64_t(1)<<bits)-1);double ns=0;for(size_t i=0;i<16;i+=2)ns+=double((ts[i+1]-ts[i])&mask)*period;
	return uint64_t(ns);
}
extern "C" void gpu_end(){check(vkDeviceWaitIdle(device));vkUnmapMemory(device,memory);vkDestroyQueryPool(device,queries,nullptr);vkDestroyCommandPool(device,pool,nullptr);vkDestroyBuffer(device,buffer,nullptr);vkFreeMemory(device,memory,nullptr);vkDestroySemaphore(device,timeline,nullptr);vkDestroyDevice(device,nullptr);vkDestroyInstance(instance,nullptr);}
