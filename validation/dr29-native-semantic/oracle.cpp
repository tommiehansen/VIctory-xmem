// isolated Vulkan execution oracle; no production integration
#include <vulkan/vulkan.h>
#include <algorithm>
#include <array>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <vector>

using Clock=std::chrono::steady_clock;
static void check(VkResult r){ if(r!=VK_SUCCESS){ std::fprintf(stderr,"VkResult=%d\n",r); std::exit(1); } }
static void require(bool b,const char* s){ if(!b){ std::fprintf(stderr,"%s\n",s); std::exit(2); } }
static double us(Clock::time_point a,Clock::time_point b){ return std::chrono::duration<double,std::micro>(b-a).count(); }
static constexpr uint32_t max_count=262143,guard=8,sentinel=0xdeadbeef;
static constexpr VkDeviceSize capacity=VkDeviceSize(max_count+guard*2)*4;
static uint32_t source_word(uint32_t i){ return (i*0x9e3779b9u)^0x7fc00001u; }
struct Buffer { VkBuffer buffer{}; VkDeviceMemory memory{}; };
struct Params { uint32_t count,period,value; };
struct Times { double total,record,submit_wait,gpu; };
struct Plan { uint32_t commands=0, regions=0, barriers=0; uint64_t bytes=0; };
struct Fixture {
	VkInstance instance{};
	VkPhysicalDevice physical{};
	VkPhysicalDeviceProperties props{};
	VkPhysicalDeviceMemoryProperties memories{};
	VkDevice device{};
	VkQueue queue{};
	uint32_t family{},timestamp_bits{};
	VkCommandPool pool{};
	VkCommandBuffer cmd{};
	VkFence fence{};
	VkQueryPool queries{};
	Buffer src,dst,staging;
	uint32_t* mapped{};
	VkDescriptorSetLayout desc_layout{};
	VkPipelineLayout layout{};
	VkDescriptorPool desc_pool{};
	VkDescriptorSet set{};
	VkPipeline pipeline[3]{};
	Buffer make_buffer(VkBufferUsageFlags usage,VkMemoryPropertyFlags flags){
		Buffer b; VkBufferCreateInfo info{VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO}; info.size=capacity; info.usage=usage; info.sharingMode=VK_SHARING_MODE_EXCLUSIVE;
		check(vkCreateBuffer(device,&info,nullptr,&b.buffer));
		VkMemoryRequirements req{}; vkGetBufferMemoryRequirements(device,b.buffer,&req);
		uint32_t i=0; for(;i<memories.memoryTypeCount;++i) if((req.memoryTypeBits&(1u<<i)) && (memories.memoryTypes[i].propertyFlags&flags)==flags) break;
		require(i<memories.memoryTypeCount,"required memory type missing");
		VkMemoryAllocateInfo a{VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO}; a.allocationSize=req.size; a.memoryTypeIndex=i;
		check(vkAllocateMemory(device,&a,nullptr,&b.memory)); check(vkBindBufferMemory(device,b.buffer,b.memory,0)); return b;
	}
	void begin(){
		check(vkResetCommandBuffer(cmd,0)); VkCommandBufferBeginInfo b{VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO}; b.flags=VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT; check(vkBeginCommandBuffer(cmd,&b));
	}
	void finish(){
		check(vkEndCommandBuffer(cmd)); check(vkResetFences(device,1,&fence));
		VkSubmitInfo s{VK_STRUCTURE_TYPE_SUBMIT_INFO}; s.commandBufferCount=1; s.pCommandBuffers=&cmd; check(vkQueueSubmit(queue,1,&s,fence)); check(vkWaitForFences(device,1,&fence,VK_TRUE,60000000000ull));
	}
	void barrier(VkBuffer buffer,VkAccessFlags from,VkAccessFlags to,VkPipelineStageFlags src_stage,VkPipelineStageFlags dst_stage,VkDeviceSize bytes=capacity){
		VkBufferMemoryBarrier b{VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER}; b.srcAccessMask=from; b.dstAccessMask=to; b.srcQueueFamilyIndex=b.dstQueueFamilyIndex=VK_QUEUE_FAMILY_IGNORED; b.buffer=buffer; b.offset=0; b.size=bytes;
		vkCmdPipelineBarrier(cmd,src_stage,dst_stage,0,0,nullptr,1,&b,0,nullptr);
	}
	void copy(VkBuffer a,VkBuffer b,VkDeviceSize from,VkDeviceSize to,VkDeviceSize bytes){
		require(bytes>0 && from+bytes<=capacity && to+bytes<=capacity,"copy bounds");
		require(a!=b || from+bytes<=to || to+bytes<=from,"overlapping copy");
		VkBufferCopy region{from,to,bytes}; vkCmdCopyBuffer(cmd,a,b,1,&region);
	}
	Fixture(const char* shader,bool require_amd){
		VkApplicationInfo app{VK_STRUCTURE_TYPE_APPLICATION_INFO}; app.pApplicationName="native semantic oracle"; app.apiVersion=VK_API_VERSION_1_1;
		VkInstanceCreateInfo ci{VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO}; ci.pApplicationInfo=&app; check(vkCreateInstance(&ci,nullptr,&instance));
		uint32_t n=0; check(vkEnumeratePhysicalDevices(instance,&n,nullptr)); require(n>0,"no Vulkan devices"); std::vector<VkPhysicalDevice> devices(n); check(vkEnumeratePhysicalDevices(instance,&n,devices.data()));
		for(auto p:devices){ VkPhysicalDeviceProperties candidate{}; vkGetPhysicalDeviceProperties(p,&candidate); if(!require_amd || (candidate.vendorID==0x1002 && candidate.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU)){ physical=p; break; } }
		require(physical!=VK_NULL_HANDLE,"physical AMD device required"); vkGetPhysicalDeviceProperties(physical,&props); vkGetPhysicalDeviceMemoryProperties(physical,&memories);
		std::printf("DR29_DEVICE vendor=%04x device=%04x type=%d driver=%u name=%s\n",props.vendorID,props.deviceID,props.deviceType,props.driverVersion,props.deviceName);
		n=0; vkGetPhysicalDeviceQueueFamilyProperties(physical,&n,nullptr); std::vector<VkQueueFamilyProperties> families(n); vkGetPhysicalDeviceQueueFamilyProperties(physical,&n,families.data());
		for(family=0;family<n;++family) if((families[family].queueFlags&VK_QUEUE_COMPUTE_BIT) && families[family].timestampValidBits) break;
		require(family<n,"compute queue with timestamps required"); timestamp_bits=families[family].timestampValidBits;
		float priority=1; VkDeviceQueueCreateInfo q{VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO}; q.queueFamilyIndex=family; q.queueCount=1; q.pQueuePriorities=&priority;
		VkDeviceCreateInfo d{VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO}; d.queueCreateInfoCount=1; d.pQueueCreateInfos=&q; check(vkCreateDevice(physical,&d,nullptr,&device)); vkGetDeviceQueue(device,family,0,&queue);
		VkCommandPoolCreateInfo pc{VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO}; pc.flags=VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT; pc.queueFamilyIndex=family; check(vkCreateCommandPool(device,&pc,nullptr,&pool));
		VkCommandBufferAllocateInfo ca{VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO}; ca.commandPool=pool; ca.level=VK_COMMAND_BUFFER_LEVEL_PRIMARY; ca.commandBufferCount=1; check(vkAllocateCommandBuffers(device,&ca,&cmd));
		VkFenceCreateInfo fc{VK_STRUCTURE_TYPE_FENCE_CREATE_INFO}; check(vkCreateFence(device,&fc,nullptr,&fence));
		VkQueryPoolCreateInfo qc{VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO}; qc.queryType=VK_QUERY_TYPE_TIMESTAMP; qc.queryCount=2; check(vkCreateQueryPool(device,&qc,nullptr,&queries));
		VkBufferUsageFlags gpu_usage=VK_BUFFER_USAGE_STORAGE_BUFFER_BIT|VK_BUFFER_USAGE_TRANSFER_SRC_BIT|VK_BUFFER_USAGE_TRANSFER_DST_BIT;
		src=make_buffer(gpu_usage,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT); dst=make_buffer(gpu_usage,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
		staging=make_buffer(VK_BUFFER_USAGE_TRANSFER_SRC_BIT|VK_BUFFER_USAGE_TRANSFER_DST_BIT,VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT|VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
		void* p=nullptr; check(vkMapMemory(device,staging.memory,0,capacity,0,&p)); mapped=static_cast<uint32_t*>(p); for(uint32_t i=0;i<capacity/4;++i) mapped[i]=source_word(i);
		begin(); copy(staging.buffer,src.buffer,0,0,capacity);
		barrier(src.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_SHADER_READ_BIT|VK_ACCESS_TRANSFER_READ_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT|VK_PIPELINE_STAGE_TRANSFER_BIT); finish();
		VkDescriptorSetLayoutBinding bindings[2]{}; for(uint32_t i=0;i<2;++i){ bindings[i].binding=i; bindings[i].descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER; bindings[i].descriptorCount=1; bindings[i].stageFlags=VK_SHADER_STAGE_COMPUTE_BIT; }
		VkDescriptorSetLayoutCreateInfo dl{VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO}; dl.bindingCount=2; dl.pBindings=bindings; check(vkCreateDescriptorSetLayout(device,&dl,nullptr,&desc_layout));
		VkPushConstantRange range{VK_SHADER_STAGE_COMPUTE_BIT,0,sizeof(Params)}; VkPipelineLayoutCreateInfo pl{VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO}; pl.setLayoutCount=1; pl.pSetLayouts=&desc_layout; pl.pushConstantRangeCount=1; pl.pPushConstantRanges=&range; check(vkCreatePipelineLayout(device,&pl,nullptr,&layout));
		VkDescriptorPoolSize ps{VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,2}; VkDescriptorPoolCreateInfo dp{VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO}; dp.maxSets=1; dp.poolSizeCount=1; dp.pPoolSizes=&ps; check(vkCreateDescriptorPool(device,&dp,nullptr,&desc_pool));
		VkDescriptorSetAllocateInfo da{VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO}; da.descriptorPool=desc_pool; da.descriptorSetCount=1; da.pSetLayouts=&desc_layout; check(vkAllocateDescriptorSets(device,&da,&set));
		VkDescriptorBufferInfo bi[2]={{src.buffer,0,capacity},{dst.buffer,0,capacity}}; VkWriteDescriptorSet writes[2]{};
		for(uint32_t i=0;i<2;++i){ writes[i].sType=VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET; writes[i].dstSet=set; writes[i].dstBinding=i; writes[i].descriptorCount=1; writes[i].descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER; writes[i].pBufferInfo=&bi[i]; } vkUpdateDescriptorSets(device,2,writes,0,nullptr);
		std::ifstream f(shader,std::ios::binary|std::ios::ate); require(bool(f),"shader missing"); auto size=f.tellg(); require(size>0 && size%4==0,"SPIR-V size"); std::vector<uint32_t> code(size_t(size)/4); f.seekg(0); f.read(reinterpret_cast<char*>(code.data()),size); require(bool(f),"SPIR-V read");
		VkShaderModuleCreateInfo sm{VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO}; sm.codeSize=code.size()*4; sm.pCode=code.data(); VkShaderModule module{}; check(vkCreateShaderModule(device,&sm,nullptr,&module));
		for(uint32_t mode=0;mode<3;++mode){
			VkSpecializationMapEntry entry{0,0,4}; VkSpecializationInfo sp{1,&entry,4,&mode}; VkComputePipelineCreateInfo cp{VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO}; cp.stage.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO; cp.stage.stage=VK_SHADER_STAGE_COMPUTE_BIT; cp.stage.module=module; cp.stage.pName="main"; cp.stage.pSpecializationInfo=&sp; cp.layout=layout; check(vkCreateComputePipelines(device,VK_NULL_HANDLE,1,&cp,nullptr,&pipeline[mode]));
		}
		vkDestroyShaderModule(device,module,nullptr);
	}
	~Fixture(){
		vkDeviceWaitIdle(device); vkUnmapMemory(device,staging.memory); for(auto p:pipeline) vkDestroyPipeline(device,p,nullptr);
		vkDestroyDescriptorPool(device,desc_pool,nullptr); vkDestroyPipelineLayout(device,layout,nullptr); vkDestroyDescriptorSetLayout(device,desc_layout,nullptr);
		for(auto b:{src,dst,staging}){ vkDestroyBuffer(device,b.buffer,nullptr); vkFreeMemory(device,b.memory,nullptr); }
		vkDestroyQueryPool(device,queries,nullptr); vkDestroyFence(device,fence,nullptr); vkDestroyCommandPool(device,pool,nullptr); vkDestroyDevice(device,nullptr); vkDestroyInstance(instance,nullptr);
	}
	Times run(uint32_t mode,uint32_t count,uint32_t period,uint32_t value,uint32_t arm,Plan* plan){
		require(count>0 && count<=max_count && period>0 && period<=max_count && mode<3,"invalid args");
		const VkDeviceSize bytes=VkDeviceSize(count+2*guard)*4,offset=guard*4;
		const bool native=arm!=0; require(arm<=2,"arm"); *plan={};
		const auto start=Clock::now(); begin(); vkCmdResetQueryPool(cmd,queries,0,2);
		vkCmdFillBuffer(cmd,dst.buffer,0,bytes,sentinel);
		barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_SHADER_WRITE_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT|VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
		vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,queries,0);
		uint32_t operations=0, regions=0, barriers=0;
		if(!native){
			Params p{count,period,value}; vkCmdBindPipeline(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,pipeline[mode]); vkCmdBindDescriptorSets(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,layout,0,1,&set,0,nullptr);
			vkCmdPushConstants(cmd,layout,VK_SHADER_STAGE_COMPUTE_BIT,0,sizeof(p),&p); vkCmdDispatch(cmd,(count+63)/64,1,1); operations=1;
		}else if(mode==0){
			vkCmdFillBuffer(cmd,dst.buffer,offset,VkDeviceSize(count)*4,value); operations=1;
		}else if(mode==1){
			copy(src.buffer,dst.buffer,0,offset,VkDeviceSize(count)*4); operations=1;
		}else if(arm==2){
			// fanout: read only the already valid prefix, write disjoint suffix regions.
			// at most 32 regions per command, no dependency between its regions.
			constexpr uint32_t fanout=32;
			uint32_t written=0;
			while(written<count){
				uint32_t prefix=written?written:period;
				if(written){
					barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
					++barriers;
				}
				std::array<VkBufferCopy,fanout> parts{}; uint32_t used=0, next=written;
				while(next<count && used<fanout){
					uint32_t chunk=std::min(prefix,count-next);
					parts[used++]={written?offset:0,offset+VkDeviceSize(next)*4,VkDeviceSize(chunk)*4};
					require(!written || next>=written,"fanout alias");
					next+=chunk;
				}
				require(used>0,"empty fanout");
				vkCmdCopyBuffer(cmd,written?dst.buffer:src.buffer,dst.buffer,used,parts.data());
				++operations; regions+=used; written=next;
			}
		}else{
			uint32_t written=std::min(count,period); copy(src.buffer,dst.buffer,0,offset,VkDeviceSize(written)*4); operations=1; regions=1;
			while(written<count){
				// every range is disjoint; explicit producer/consumer dependency
				barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
				uint32_t chunk=std::min(written,count-written); copy(dst.buffer,dst.buffer,offset,offset+VkDeviceSize(written)*4,VkDeviceSize(chunk)*4); written+=chunk; ++operations; ++regions; ++barriers;
			}
		}
		vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,queries,1);
		barrier(dst.buffer,VK_ACCESS_SHADER_WRITE_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT|VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
		copy(dst.buffer,staging.buffer,0,0,bytes);
		barrier(staging.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_HOST_READ_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,bytes);
		const auto recorded=Clock::now(); finish(); const auto completed=Clock::now();
		uint64_t ts[2]{}; check(vkGetQueryPoolResults(device,queries,0,2,sizeof(ts),ts,sizeof(uint64_t),VK_QUERY_RESULT_64_BIT|VK_QUERY_RESULT_WAIT_BIT));
		uint64_t mask=timestamp_bits==64?UINT64_MAX:((uint64_t(1)<<timestamp_bits)-1); double gpu=double((ts[1]-ts[0])&mask)*props.limits.timestampPeriod/1000.0;
		const auto end=Clock::now();
		for(uint32_t i=0;i<count+guard*2;++i){
			uint32_t expected=sentinel;
			if(i>=guard && i<guard+count){ uint32_t j=i-guard; expected=mode==0?value:source_word(mode==1?j:j%period); }
			if(mapped[i]!=expected){ std::fprintf(stderr,"DR29_MISMATCH mode=%u count=%u period=%u native=%d word=%u got=%08x expected=%08x\n",mode,count,period,native,i,mapped[i],expected); std::exit(3); }
		}
		*plan={operations,regions?regions:operations,barriers,uint64_t(count)*4}; return {us(start,end),us(start,recorded),us(recorded,completed),gpu};
	}
};
static double median(std::vector<double> v){ std::sort(v.begin(),v.end()); return (v[v.size()/2-1]+v[v.size()/2])/2; }
int main(int argc,char** argv){
	require(argc>=2,"usage: oracle kernel.spv [--amd]"); Fixture f(argv[1],argc>2 && std::strcmp(argv[2],"--amd")==0);
	bool gate=true; uint64_t checks=0; uint32_t cases=0;
	for(uint32_t count:{63u,4097u,262143u}) for(uint32_t period:{3u,64u,257u}){
		Plan plans[3]{}; std::vector<double> total[2],gpu[2];
		for(int j=0;j<3;++j) for(uint32_t a=0;a<3;++a) f.run(2,count,period,0,a,&plans[a]);
		for(int j=0;j<24;++j){
			Times t[3]{};
			for(uint32_t k=0;k<3;++k){ uint32_t a=(j+k)%3; t[a]=f.run(2,count,period,0,a,&plans[a]); }
			for(int a=1;a<3;++a){
				total[a-1].push_back((t[a].total/t[0].total-1)*100); gpu[a-1].push_back(t[a].gpu-t[0].gpu);
			}
			std::printf("DR30_REP_PAIR count=%u period=%u pair=%d total_us=%.3f,%.3f,%.3f gpu_us=%.3f,%.3f,%.3f record_us=%.3f,%.3f,%.3f wait_us=%.3f,%.3f,%.3f\n",count,period,j,t[0].total,t[1].total,t[2].total,t[0].gpu,t[1].gpu,t[2].gpu,t[0].record,t[1].record,t[2].record,t[0].submit_wait,t[1].submit_wait,t[2].submit_wait);
		}
		double a=median(total[0]),b=median(total[1]),ga=median(gpu[0]),gb=median(gpu[1]); gate &= b<=0 && gb<=0;
		std::printf("DR30_REP_EXACT count=%u period=%u old_commands=%u old_regions=%u old_barriers=%u new_commands=%u new_regions=%u new_barriers=%u logical_read_write_bytes=%llu old_total_pct=%.6f new_total_pct=%.6f old_gpu_delta_us=%.3f new_gpu_delta_us=%.3f\n",count,period,plans[1].commands,plans[1].regions,plans[1].barriers,plans[2].commands,plans[2].regions,plans[2].barriers,(unsigned long long)plans[2].bytes,a,b,ga,gb);
		checks+=uint64_t(count+guard*2)*81; ++cases;
	}
	std::printf("DR30_REP_DIAGNOSTIC cases=%u exact_word_checks=%llu strict_total_and_gpu_gate=%s physical_amd=%s\n",cases,(unsigned long long)checks,gate?"PASS":"FAIL",f.props.vendorID==0x1002 && f.props.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU?"true":"false");
	return 0;
}
