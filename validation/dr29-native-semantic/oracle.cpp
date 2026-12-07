// isolated Vulkan execution oracle; no production integration
#include <vulkan/vulkan.h>
#include "semantic_guard.hpp"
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
	Buffer src,dst,staging,patterns;
	static constexpr uint32_t pattern_words=1024,pattern_slots=2;
	std::array<uint32_t,pattern_slots> pattern_value{};
	std::array<bool,pattern_slots> pattern_valid{};
	uint32_t pattern_next=0,pattern_hits=0,pattern_misses=0;
	uint32_t* mapped{};
	VkDescriptorSetLayout desc_layout{};
	VkPipelineLayout layout{};
	VkDescriptorPool desc_pool{};
	VkDescriptorSet set{};
	VkPipeline pipeline[3]{};
	Buffer make_buffer(VkBufferUsageFlags usage,VkMemoryPropertyFlags flags,VkDeviceSize size=capacity){
		Buffer b; VkBufferCreateInfo info{VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO}; info.size=size; info.usage=usage; info.sharingMode=VK_SHARING_MODE_EXCLUSIVE;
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
		patterns=make_buffer(VK_BUFFER_USAGE_TRANSFER_SRC_BIT|VK_BUFFER_USAGE_TRANSFER_DST_BIT,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,VkDeviceSize(pattern_words)*pattern_slots*4);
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
		for(auto b:{src,dst,staging,patterns}){ vkDestroyBuffer(device,b.buffer,nullptr); vkFreeMemory(device,b.memory,nullptr); }
		vkDestroyQueryPool(device,queries,nullptr); vkDestroyFence(device,fence,nullptr); vkDestroyCommandPool(device,pool,nullptr); vkDestroyDevice(device,nullptr); vkDestroyInstance(instance,nullptr);
	}
	Times run(uint32_t mode,uint32_t count,uint32_t period,uint32_t value,bool native,uint32_t* op_count,bool changed=false){
		require(count>0 && count<=max_count && period>0 && period<=max_count && mode<3,"invalid args");
		const VkDeviceSize bytes=VkDeviceSize(count+2*guard)*4,offset=guard*4;
		const auto start=Clock::now(); begin(); vkCmdResetQueryPool(cmd,queries,0,2);
		vkCmdFillBuffer(cmd,dst.buffer,0,bytes,sentinel);
		// The native fill is a transfer write, not a shader write. Keep both
		// dependencies but restrict their stage/access masks to actual work.
		if(native && mode==0)
			barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
		else
			barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_SHADER_WRITE_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT|VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
		vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,queries,0);
		uint32_t operations=0;
		if(!native){
			Params p{count,period,value}; vkCmdBindPipeline(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,pipeline[mode]); vkCmdBindDescriptorSets(cmd,VK_PIPELINE_BIND_POINT_COMPUTE,layout,0,1,&set,0,nullptr);
			vkCmdPushConstants(cmd,layout,VK_SHADER_STAGE_COMPUTE_BIT,0,sizeof(p),&p); vkCmdDispatch(cmd,(count+63)/64,1,1); operations=1;
		}else if(mode==0){
			// Two bounded immutable pattern slots. Populate a miss inside
			// the timed recording; previous runs have completed their fence.
			// Hits remove inline payload upload and preserve exact dwords.
			if(count<=pattern_words){
				uint32_t slot=0;
				for(;slot<pattern_slots;++slot) if(pattern_valid[slot] && pattern_value[slot]==value) break;
				if(slot==pattern_slots){
					slot=pattern_next++%pattern_slots;
					++operations;
					vkCmdFillBuffer(cmd,patterns.buffer,VkDeviceSize(slot)*pattern_words*4,VkDeviceSize(pattern_words)*4,value);
					barrier(patterns.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VkDeviceSize(pattern_words)*pattern_slots*4);
					pattern_valid[slot]=true; pattern_value[slot]=value; ++pattern_misses;
				}else ++pattern_hits;
				copy(patterns.buffer,dst.buffer,VkDeviceSize(slot)*pattern_words*4,offset,VkDeviceSize(count)*4);
			}else{
				vkCmdFillBuffer(cmd,dst.buffer,offset,VkDeviceSize(count)*4,value);
			}
			++operations;
		}else if(mode==1){
			copy(src.buffer,dst.buffer,0,offset,VkDeviceSize(count)*4); operations=1;
		}else{
			uint32_t written=std::min(count,period); copy(src.buffer,dst.buffer,0,offset,VkDeviceSize(written)*4); operations=1;
			while(written<count){
				// every range is disjoint; explicit producer/consumer dependency
				barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
				uint32_t chunk=std::min(written,count-written); copy(dst.buffer,dst.buffer,offset,offset+VkDeviceSize(written)*4,VkDeviceSize(chunk)*4); written+=chunk; ++operations;
			}
		}
		vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,queries,1);
		if(native && mode==0)
			barrier(dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
		else
			barrier(dst.buffer,VK_ACCESS_SHADER_WRITE_BIT|VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT|VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
		copy(dst.buffer,staging.buffer,0,0,bytes);
		barrier(staging.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_HOST_READ_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,bytes);
		const auto recorded=Clock::now(); finish(); const auto completed=Clock::now();
		uint64_t ts[2]{}; check(vkGetQueryPoolResults(device,queries,0,2,sizeof(ts),ts,sizeof(uint64_t),VK_QUERY_RESULT_64_BIT|VK_QUERY_RESULT_WAIT_BIT));
		uint64_t mask=timestamp_bits==64?UINT64_MAX:((uint64_t(1)<<timestamp_bits)-1); double gpu=double((ts[1]-ts[0])&mask)*props.limits.timestampPeriod/1000.0;
		const auto end=Clock::now();
		for(uint32_t i=0;i<count+guard*2;++i){
			uint32_t expected=sentinel;
			if(i>=guard && i<guard+count){ uint32_t j=i-guard; expected=mode==0?value:source_word(mode==1?j:j%period); if(changed) expected^=1u; }
			if(mapped[i]!=expected){ std::fprintf(stderr,"DR29_MISMATCH mode=%u count=%u period=%u native=%d word=%u got=%08x expected=%08x\n",mode,count,period,native,i,mapped[i],expected); std::exit(3); }
		}
		*op_count=operations; return {us(start,end),us(start,recorded),us(recorded,completed),gpu};
	}
};
static double median(std::vector<double> v){ std::sort(v.begin(),v.end()); return (v[v.size()/2-1]+v[v.size()/2])/2; }
int main(int argc,char** argv){
	require(argc>=7,"usage: oracle validated.canonical guest.canonical guest.spv changed mode block [--amd]");
	auto load=[](const char* path){
		std::ifstream f(path,std::ios::binary|std::ios::ate); require(bool(f),"module missing"); auto size=static_cast<size_t>(f.tellg());
		require(size>0 && size%4==0,"module size"); std::vector<uint32_t> words(size/4); f.seekg(0); f.read(reinterpret_cast<char*>(words.data()),size); require(bool(f),"module read"); return words;
	};
	const auto verified=load(argv[1]),guest=load(argv[2]); bool changed=atoi(argv[4])!=0;
	uint32_t mode=atoi(argv[5]); int block=atoi(argv[6]); require(mode<2 && block>=0 && block<3,"mode/block");
	require((verified==guest)==!changed,"canonical proof identity");
	Fixture f(argv[3],argc>7 && std::strcmp(argv[7],"--amd")==0);
	uint64_t checks=0; uint32_t cases=0,activated=0,fallback=0; bool gate=true;
	if(mode==0 && !changed){
		uint32_t ops=0;
		for(uint32_t value:{0x13579bdfu,0x2468ace0u,0x12345678u,0x13579bdfu,0x13579bdfu}){
			const auto hits=f.pattern_hits;
			auto t=f.run(0,63,1,value,true,&ops); require(ops==(f.pattern_hits>hits?1u:2u),"pattern transfer operation count");
			std::printf("DR60_PATTERN value=%08x operations=%u total_us=%.3f gpu_us=%.3f\n",value,ops,t.total,t.gpu);
		}
		require(f.pattern_hits==1 && f.pattern_misses==4,"pattern hit/miss/eviction");
		std::printf("DR60_PATTERN_EXACT hits=1 misses=4 slots=2\n");
		f.pattern_valid.fill(false); f.pattern_next=0; f.pattern_hits=0; f.pattern_misses=0;
	}
	const std::array<uint32_t,7> counts={63,1023,1024,4097,16384,16385,262143};
	for(int ci=0;ci<7;++ci) for(uint32_t variant=0;variant<(mode==0?2u:1u);++variant){
		uint32_t count=counts[(ci+block)%7],value=variant?0x7fc00001u:0;
		ShaderProof p{verified,1,mode,true}; Dispatch d{1,mode,count,1,(count+63)/64,1,1,64,true,true,true,true,true,true,
			{1,1,0,capacity,capacity,true,true,true,true},{2,1,32,capacity-32,capacity,true,true,true,true}};
		auto decide=[&](bool fault){ auto dispatch=d; if(fault) dispatch.no_pending_alias_or_producer=false; return recognize(p,guest,dispatch)!=NativeRoute::Original; };
		uint32_t ops=0;
		require(decide(false)==!changed && !decide(true),"recognition/fallback");
		f.run(mode,count,1,value,decide(true),&ops,changed); checks+=count+guard*2; ++fallback;
		if(changed){ f.run(mode,count,1,value,decide(false),&ops,true); checks+=count+guard*2; ++fallback; ++cases; continue; }
		std::vector<double> total,gpu;
		for(int j=0;j<3;++j){ f.run(mode,count,1,value,false,&ops); f.run(mode,count,1,value,decide(false),&ops); }
		for(int j=0;j<24;++j){
			Times a{},b{};
			if((j+block)%2){ b=f.run(mode,count,1,value,decide(false),&ops); a=f.run(mode,count,1,value,false,&ops); }
			else{ a=f.run(mode,count,1,value,false,&ops); b=f.run(mode,count,1,value,decide(false),&ops); }
			total.push_back((b.total/a.total-1)*100); gpu.push_back(b.gpu-a.gpu);
			std::printf("DR32_FC_PAIR mode=%u block=%d count=%u value=%08x pair=%d total_us=%.3f,%.3f gpu_us=%.3f,%.3f\n",mode,block,count,value,j,a.total,b.total,a.gpu,b.gpu);
		}
		double t=median(total),g=median(gpu); gate &= t<=0 && g<=0;
		std::printf("DR32_FC_EXACT mode=%u block=%d count=%u value=%08x dispatch=1->0 total_pct=%.6f gpu_delta_us=%.3f strict_gate=%s\n",mode,block,count,value,t,g,t<=0&&g<=0?"PASS":"FAIL");
		checks+=uint64_t(count+guard*2)*54; ++cases; ++activated;
	}
	std::printf("DR32_FC_RESULT mode=%u block=%d changed=%d cases=%u activated=%u fallback=%u words=%llu strict_gate=%s physical_amd=%s\n",mode,block,changed,cases,activated,fallback,(unsigned long long)checks,gate?"PASS":"FAIL",f.props.vendorID==0x1002 && f.props.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU?"true":"false");
	return 0;
}
