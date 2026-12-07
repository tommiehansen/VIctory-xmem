// isolated Vulkan execution oracle; no production integration
#include <vulkan/vulkan.h>
#include "fanout_plan.hpp"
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
	Buffer src,dst,staging,retained;
	uint32_t source_generation=1,retained_generation=0,retained_count=0,retained_period=0,source_mask=0;
	uint32_t active_owners=0; bool last_hit=false;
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
		src=make_buffer(gpu_usage,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT); dst=make_buffer(gpu_usage,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT); retained=make_buffer(gpu_usage,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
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
		for(auto b:{src,dst,staging,retained}){ vkDestroyBuffer(device,b.buffer,nullptr); vkFreeMemory(device,b.memory,nullptr); }
		vkDestroyQueryPool(device,queries,nullptr); vkDestroyFence(device,fence,nullptr); vkDestroyCommandPool(device,pool,nullptr); vkDestroyDevice(device,nullptr); vkDestroyInstance(instance,nullptr);
	}
	bool adopt(uint32_t count,uint32_t period){
		if(active_owners) return false;
		// transfer existing result ownership only after the producer fence, no extra GPU copy
		std::swap(dst,retained);
		VkDescriptorBufferInfo bi{dst.buffer,0,capacity};
		VkWriteDescriptorSet w{VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET}; w.dstSet=set; w.dstBinding=1; w.descriptorCount=1; w.descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER; w.pBufferInfo=&bi; vkUpdateDescriptorSets(device,1,&w,0,nullptr);
		retained_generation=source_generation; retained_count=count; retained_period=period; return true;
	}
	void evict(){ retained_generation=0; retained_count=0; retained_period=0; }
	void prime(uint32_t count,uint32_t period){ Plan p{}; run(2,count,period,0,0,&p); require(adopt(count,period),"prime owner"); }
	// two independently recorded, submitted readers of the same immutable output.
	// logical eviction happens before waiting; physical allocation remains pinned.
	void concurrent_readers(uint32_t count,uint32_t period){
		require(retained_generation==source_generation && retained_count==count && retained_period==period,"reader key");
		const uint32_t expected_mask=source_mask;
		const VkDeviceSize bytes=VkDeviceSize(count+2*guard)*4;
		std::array<Buffer,2> outputs{}; std::array<VkCommandBuffer,2> commands{}; std::array<VkFence,2> fences{};
		VkCommandBufferAllocateInfo ai{VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO}; ai.commandPool=pool; ai.level=VK_COMMAND_BUFFER_LEVEL_PRIMARY; ai.commandBufferCount=2; check(vkAllocateCommandBuffers(device,&ai,commands.data()));
		for(uint32_t k=0;k<2;++k){
			outputs[k]=make_buffer(VK_BUFFER_USAGE_TRANSFER_DST_BIT,VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT|VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
			VkFenceCreateInfo fi{VK_STRUCTURE_TYPE_FENCE_CREATE_INFO}; check(vkCreateFence(device,&fi,nullptr,&fences[k]));
			VkCommandBufferBeginInfo bi{VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO}; bi.flags=VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT; check(vkBeginCommandBuffer(commands[k],&bi));
			VkBufferCopy region{0,0,bytes}; vkCmdCopyBuffer(commands[k],retained.buffer,outputs[k].buffer,1,&region);
			VkBufferMemoryBarrier b{VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER}; b.srcAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT; b.dstAccessMask=VK_ACCESS_HOST_READ_BIT; b.srcQueueFamilyIndex=b.dstQueueFamilyIndex=VK_QUEUE_FAMILY_IGNORED; b.buffer=outputs[k].buffer; b.size=bytes;
			vkCmdPipelineBarrier(commands[k],VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,0,0,nullptr,1,&b,0,nullptr);
			check(vkEndCommandBuffer(commands[k])); VkSubmitInfo si{VK_STRUCTURE_TYPE_SUBMIT_INFO}; si.commandBufferCount=1; si.pCommandBuffers=&commands[k]; ++active_owners; check(vkQueueSubmit(queue,1,&si,fences[k]));
		}
		evict(); require(!adopt(count,period),"evicted backing still owned");
		for(uint32_t k=0;k<2;++k){
			check(vkWaitForFences(device,1,&fences[k],VK_TRUE,60000000000ull));
			void* data=nullptr; check(vkMapMemory(device,outputs[k].memory,0,bytes,0,&data));
			auto words=static_cast<uint32_t*>(data);
			for(uint32_t i=0;i<count+guard*2;++i){
				uint32_t expected=i>=guard && i<guard+count?(source_word((i-guard)%period)^expected_mask):sentinel;
				require(words[i]==expected,"retained reader word");
			}
			vkUnmapMemory(device,outputs[k].memory); vkDestroyFence(device,fences[k],nullptr); vkDestroyBuffer(device,outputs[k].buffer,nullptr); vkFreeMemory(device,outputs[k].memory,nullptr); --active_owners;
			if(k==0) require(!adopt(count,period),"second reader still owns backing");
		}
		vkFreeCommandBuffers(device,pool,2,commands.data()); require(active_owners==0 && retained_generation==0,"retirement");
	}
	void mutate_source(){
		source_mask^=0xa5a5a5a5u; ++source_generation;
		for(uint32_t i=0;i<capacity/4;++i) mapped[i]=source_word(i)^source_mask;
		begin(); copy(staging.buffer,src.buffer,0,0,capacity);
		barrier(src.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_SHADER_READ_BIT|VK_ACCESS_TRANSFER_READ_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT|VK_PIPELINE_STAGE_TRANSFER_BIT); finish();
	}
	Times run(uint32_t mode,uint32_t count,uint32_t period,uint32_t value,uint32_t arm,Plan* plan){
		require(count>0 && count<=max_count && period>0 && period<=max_count && mode<3,"invalid args");
		const VkDeviceSize bytes=VkDeviceSize(count+2*guard)*4,offset=guard*4;
		require(arm<=8,"arm"); *plan={};
		const auto start=Clock::now();
		// A miss never transfers ownership or allocates/populates a cache entry.
		if(arm==8 && retained_generation==0 && period<count && count<16384) arm=0;
		if(arm==8){
			bool warm=mode==2 && retained_generation==source_generation && retained_count==count && retained_period==period && retained.memory!=dst.memory && retained.memory!=src.memory;
			arm=warm?6:7;
		}
		// exact retained output identity, no mutable alias, already completed producer
		if(arm==6 && (mode!=2 || retained_generation!=source_generation || retained_count!=count || retained_period!=period || retained.memory==dst.memory || retained.memory==src.memory)) arm=0;
		// cold policy: avoid region-heavy tiny transfers; direct copy when period covers output
		if(arm==7 && mode==2 && period<count && count<16384) arm=0;
		last_hit=arm==6;
		const bool native=arm!=0; begin(); vkCmdResetQueryPool(cmd,queries,0,2);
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
		}else if(arm==6){
			copy(retained.buffer,dst.buffer,offset,offset,VkDeviceSize(count)*4); operations=1;
		}else if(arm>=2){
			// fanout: read only the already valid prefix, write disjoint suffix regions.
			// at most 32 regions per command, no dependency between its regions.
			const uint32_t fanout=arm==7?((count<=16384 && period<=64)?4:32):arm==5?((count>=1024 && count<=16384 && period<=64)?4:32):arm==2?32:arm==3?4:8;
			// Only replace the wide fanout policy. Keep the separately
			// qualified narrow path, warm reuse, and original fallback.
			const auto balanced=(arm==7 && fanout==32)
				?replication::balanced_fanout((count+period-1)/period):replication::FanoutPlan{};
			uint32_t written=0;
			while(written<count){
				uint32_t prefix=written?written:period;
				const uint32_t limit=balanced.commands?balanced.limits[operations]:fanout;
				if(written){
					barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
					++barriers;
				}
				std::array<VkBufferCopy,32> parts{}; uint32_t used=0, next=written;
				while(next<count && used<limit){
					uint32_t chunk=std::min(prefix,count-next);
					parts[used++]={written?offset:0,offset+VkDeviceSize(next)*4,VkDeviceSize(chunk)*4};
					require(!written || next>=written,"fanout alias");
					next+=chunk;
				}
				require(used>0,"empty fanout");
				vkCmdCopyBuffer(cmd,written?dst.buffer:src.buffer,dst.buffer,used,parts.data());
				++operations; regions+=used; written=next;
			}
			if(balanced.commands) require(operations==balanced.commands && regions==balanced.regions && barriers+1==operations,"exact balanced fanout");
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
			if(i>=guard && i<guard+count){ uint32_t j=i-guard; expected=mode==0?value:(source_word(mode==1?j:j%period)^source_mask); }
			if(mapped[i]!=expected){ std::fprintf(stderr,"DR29_MISMATCH mode=%u count=%u period=%u native=%d word=%u got=%08x expected=%08x\n",mode,count,period,native,i,mapped[i],expected); std::exit(3); }
		}
		*plan={operations,regions?regions:operations,barriers,uint64_t(count)*4}; return {us(start,end),us(start,recorded),us(recorded,completed),gpu};
	}
};
static double median(std::vector<double> v){ std::sort(v.begin(),v.end()); return (v[v.size()/2-1]+v[v.size()/2])/2; }
int main(int argc,char** argv){
	require(argc>=3,"usage: oracle kernel.spv block [--amd]"); int block=atoi(argv[2]); require(block>=0 && block<3,"block"); Fixture f(argv[1],argc>3 && std::strcmp(argv[3],"--amd")==0);
	bool warm_gate=true,cold_gate=true,population_gate=true; uint64_t checks=0; uint32_t cases=0,populations=0;
	for(uint32_t count:{1023u,1024u,4097u}) for(uint32_t period:{3u,64u,65u}){
		f.prime(count,period); Plan p[2]{};
		std::vector<double> total,gpu;
		for(int j=0;j<3;++j){ f.run(2,count,period,0,0,&p[0]); f.run(2,count,period,0,6,&p[1]); require(f.last_hit,"warm hit"); }
		for(int j=0;j<24;++j){
			Times a{},b{};
			if((j+block)%2){ b=f.run(2,count,period,0,6,&p[1]); require(f.last_hit,"warm hit"); a=f.run(2,count,period,0,0,&p[0]); }
			else{ a=f.run(2,count,period,0,0,&p[0]); b=f.run(2,count,period,0,6,&p[1]); require(f.last_hit,"warm hit"); }
			total.push_back((b.total/a.total-1)*100); gpu.push_back(b.gpu-a.gpu);
			std::printf("DR32_WARM_PAIR block=%d count=%u period=%u pair=%d total_us=%.3f,%.3f gpu_us=%.3f,%.3f\n",block,count,period,j,a.total,b.total,a.gpu,b.gpu);
		}
		double t=median(total),g=median(gpu); warm_gate &= t<=0 && g<=0;
		std::printf("DR32_WARM_EXACT block=%d count=%u period=%u total_pct=%.6f gpu_delta_us=%.3f strict_gate=%s\n",block,count,period,t,g,t<=0&&g<=0?"PASS":"FAIL");
		f.concurrent_readers(count,period);
		f.run(2,count,period,0,6,&p[1]); require(!f.last_hit,"evicted fallback");
		require(f.adopt(count,period),"cold population");
		f.mutate_source(); f.run(2,count,period,0,6,&p[1]); require(!f.last_hit,"mutated fallback");
		require(f.adopt(count,period),"repopulate");
		f.run(2,count,period,0,6,&p[1]); require(f.last_hit,"repopulated hit");
		std::printf("DR32_OWNER_EXACT block=%d count=%u period=%u readers=2 eviction_fallback=1 mutation_fallback=1 repopulation_hit=1\n",block,count,period);
		// Eviction belongs to the ownership transition, not every cold dispatch.
		f.evict();
		total.clear(); gpu.clear();
		for(int j=0;j<24;++j){
			auto cold=[&](){ auto start=Clock::now(); Times b=f.run(2,count,period,0,8,&p[1]); require(!f.last_hit && f.retained_generation==0,"cold miss must not populate"); b.total=us(start,Clock::now()); return b; };
			auto original=[&](){ auto start=Clock::now(); Times a=f.run(2,count,period,0,0,&p[0]); a.total=us(start,Clock::now()); return a; };
			Times a{},b{}; if((j+block)%2){ b=cold(); a=original(); }else{ a=original(); b=cold(); }
			total.push_back((b.total/a.total-1)*100); gpu.push_back(b.gpu-a.gpu);
			std::printf("DR33_BYPASS_PAIR block=%d count=%u period=%u pair=%d total_us=%.3f,%.3f gpu_us=%.3f,%.3f\n",block,count,period,j,a.total,b.total,a.gpu,b.gpu);
		}
		t=median(total); g=median(gpu); population_gate &= t<=0 && g<=0; ++populations;
		std::printf("DR33_BYPASS_EXACT block=%d count=%u period=%u total_pct=%.6f gpu_delta_us=%.3f strict_gate=%s\n",block,count,period,t,g,t<=0&&g<=0?"PASS":"FAIL");
		checks+=uint64_t(count+guard*2)*108; ++cases;
	}
	uint32_t cold_cases=0;
	for(uint32_t count:{63u,1023u,1024u,4097u,16384u,16385u,262143u}) for(uint32_t period:{3u,64u,65u,257u,4096u}){
		Plan p[2]{}; std::vector<double> total,gpu;
		bool native=period>=count || count>=16384;
		// Ineligible cases run the same compute commands. Keep the existing
		// strict A/B gate and add independent A/A controls, not a waiver.
		std::vector<double> aa_total,aa_gpu;
		for(int j=0;j<3;++j){ f.run(2,count,period,0,0,&p[0]); f.run(2,count,period,0,7,&p[1]); }
		for(int j=0;j<24;++j){
			Times a{},b{}; if((j+block)%2){ b=f.run(2,count,period,0,7,&p[1]); a=f.run(2,count,period,0,0,&p[0]); }else{ a=f.run(2,count,period,0,0,&p[0]); b=f.run(2,count,period,0,7,&p[1]); }
			total.push_back((b.total/a.total-1)*100); gpu.push_back(b.gpu-a.gpu);
			if(!native){
				Plan control{};
				Times z=f.run(2,count,period,0,0,&control);
				require(control.commands==p[0].commands && control.regions==p[0].regions && control.barriers==p[0].barriers,"fallback A/A shape");
				require(control.commands==p[1].commands && control.regions==p[1].regions && control.barriers==p[1].barriers,"fallback A/B shape");
				aa_total.push_back((z.total/a.total-1)*100); aa_gpu.push_back(z.gpu-a.gpu);
			}
			std::printf("DR32_COLD_PAIR block=%d count=%u period=%u pair=%d total_us=%.3f,%.3f gpu_us=%.3f,%.3f\n",block,count,period,j,a.total,b.total,a.gpu,b.gpu);
		}
		double t=median(total),g=median(gpu); cold_gate &= t<=0 && g<=0;
		if(!native) std::printf("DR38_REPL_FALLBACK_AA block=%d count=%u period=%u ab_total_pct=%.6f ab_gpu_us=%.3f aa_total_pct=%.6f aa_gpu_us=%.3f\n",block,count,period,t,g,median(aa_total),median(aa_gpu));
		std::printf("DR32_COLD_EXACT block=%d count=%u period=%u native=%d commands=%u regions=%u barriers=%u total_pct=%.6f gpu_delta_us=%.3f strict_gate=%s\n",block,count,period,native,p[1].commands,p[1].regions,p[1].barriers,t,g,t<=0&&g<=0?"PASS":"FAIL");
		checks+=uint64_t(count+guard*2)*54; ++cold_cases;
	}
	std::printf("DR32_OWNER_RESULT block=%d warm_cases=%u populations=%u cold_cases=%u words=%llu warm_gate=%s population_gate=%s cold_gate=%s physical_amd=%s\n",block,cases,populations,cold_cases,(unsigned long long)checks,warm_gate?"PASS":"FAIL",population_gate?"PASS":"FAIL",cold_gate?"PASS":"FAIL",f.props.vendorID==0x1002 && f.props.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU?"true":"false");
	return 0;
}
