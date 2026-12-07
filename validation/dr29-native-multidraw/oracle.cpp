// isolated native Vulkan draw test; not a VKD3D or production replay integration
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
static constexpr uint32_t width=64,height=64,n=130,max_batch=64;
static void check(VkResult r){ if(r!=VK_SUCCESS){ std::fprintf(stderr,"VkResult=%d\n",r); std::exit(1); } }
static void require(bool b,const char* s){ if(!b){ std::fprintf(stderr,"%s\n",s); std::exit(2); } }
static double us(Clock::time_point a,Clock::time_point b){ return std::chrono::duration<double,std::micro>(b-a).count(); }
struct Buffer { VkBuffer b{}; VkDeviceMemory m{}; };
struct Timing { double total,record,enqueue,wait,readback,gpu; uint32_t calls; };
struct Record {
	uint64_t owner, generation, alias_epoch, state, predicate_epoch, list_epoch, offset;
	uint32_t stride;
	bool immutable, draw_id, counted, hazard;
};
static bool compatible(const Record& a,const Record& b){
	return a.immutable && b.immutable && !a.draw_id && !b.draw_id && !a.counted && !b.counted && !a.hazard && !b.hazard
		&& a.owner==b.owner && a.generation==b.generation && a.alias_epoch==b.alias_epoch && a.state==b.state
		&& a.predicate_epoch==b.predicate_epoch && a.list_epoch==b.list_epoch && a.stride==b.stride
		&& a.stride>0 && a.offset<=UINT64_MAX-a.stride && a.offset+a.stride==b.offset;
}
static void guard_oracle(){
	Record a{1,1,1,1,1,1,0,16,true,false,false,false}, b=a; b.offset=16;
	require(compatible(a,b),"positive adjacency");
	for(int i=0;i<12;++i){
		Record x=b;
		switch(i){
			case 0: ++x.owner; break; case 1: ++x.generation; break;
			case 2: ++x.alias_epoch; break; case 3: ++x.state; break;
			case 4: ++x.predicate_epoch; break; case 5: ++x.list_epoch; break;
			case 6: ++x.offset; break; case 7: ++x.stride; break;
			case 8: x.immutable=false; break; case 9: x.draw_id=true; break;
			case 10: x.counted=true; break; case 11: x.hazard=true; break;
		}
		require(!compatible(a,x),"guard failed");
	}
	a.offset=UINT64_MAX-7; b.offset=8; require(!compatible(a,b),"overflow guard");
	std::printf("DR30_DRAW_GUARDS positive=1 negative=13\n");
}
struct Fixture {
	VkInstance instance{};
	VkPhysicalDevice physical{};
	VkPhysicalDeviceProperties props{};
	VkPhysicalDeviceMemoryProperties memories{};
	VkDevice dev{};
	VkQueue queue{};
	uint32_t family{},timestamp_bits{};
	VkCommandPool pool{};
	VkCommandBuffer cmd{};
	VkFence fence{};
	VkQueryPool queries{};
	VkRenderPass pass{};
	VkImage image{};
	VkDeviceMemory image_memory{};
	VkImageView view{};
	VkFramebuffer fb{};
	VkPipelineLayout layout{};
	VkPipeline pipelines[2]{};
	Buffer args[2],indices,predicate,readback;
	VkBuffer alias[2]{};
	uint8_t* mapped{};
	PFN_vkCmdBeginConditionalRenderingEXT begin_conditional{};
	PFN_vkCmdEndConditionalRenderingEXT end_conditional{};
	uint32_t type(uint32_t bits,VkMemoryPropertyFlags flags){
		for(uint32_t i=0;i<memories.memoryTypeCount;++i) if((bits&(1u<<i)) && (memories.memoryTypes[i].propertyFlags&flags)==flags) return i;
		require(false,"required memory type missing"); return 0;
	}
	Buffer buffer(VkDeviceSize size,VkBufferUsageFlags usage,VkMemoryPropertyFlags flags){
		Buffer b; VkBufferCreateInfo c{VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO}; c.size=size; c.usage=usage; c.sharingMode=VK_SHARING_MODE_EXCLUSIVE; check(vkCreateBuffer(dev,&c,nullptr,&b.b));
		VkMemoryRequirements req{}; vkGetBufferMemoryRequirements(dev,b.b,&req); VkMemoryAllocateInfo a{VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO}; a.allocationSize=req.size; a.memoryTypeIndex=type(req.memoryTypeBits,flags); check(vkAllocateMemory(dev,&a,nullptr,&b.m)); check(vkBindBufferMemory(dev,b.b,b.m,0)); return b;
	}
	void destroy(Buffer b){ vkDestroyBuffer(dev,b.b,nullptr); vkFreeMemory(dev,b.m,nullptr); }
	void begin(){
		check(vkResetCommandBuffer(cmd,0)); VkCommandBufferBeginInfo b{VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO}; b.flags=VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT; check(vkBeginCommandBuffer(cmd,&b));
	}
	std::array<double,2> submit(){
		auto start=Clock::now(); check(vkEndCommandBuffer(cmd)); check(vkResetFences(dev,1,&fence));
		VkSubmitInfo s{VK_STRUCTURE_TYPE_SUBMIT_INFO}; s.commandBufferCount=1; s.pCommandBuffers=&cmd; check(vkQueueSubmit(queue,1,&s,fence)); auto enqueued=Clock::now(); check(vkWaitForFences(dev,1,&fence,VK_TRUE,60000000000ull)); return {us(start,enqueued),us(enqueued,Clock::now())};
	}
	Buffer upload(const void* data,VkDeviceSize size,VkBufferUsageFlags usage,VkAccessFlags access,VkPipelineStageFlags stage){
		auto staging=buffer(size,VK_BUFFER_USAGE_TRANSFER_SRC_BIT,VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT|VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
		void* p=nullptr; check(vkMapMemory(dev,staging.m,0,size,0,&p)); memcpy(p,data,size); vkUnmapMemory(dev,staging.m);
		auto b=buffer(size,usage|VK_BUFFER_USAGE_TRANSFER_DST_BIT,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
		begin(); VkBufferCopy copy{0,0,size}; vkCmdCopyBuffer(cmd,staging.b,b.b,1,&copy);
		VkBufferMemoryBarrier barrier{VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER}; barrier.srcAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT; barrier.dstAccessMask=access; barrier.srcQueueFamilyIndex=barrier.dstQueueFamilyIndex=VK_QUEUE_FAMILY_IGNORED; barrier.buffer=b.b; barrier.size=size;
		vkCmdPipelineBarrier(cmd,VK_PIPELINE_STAGE_TRANSFER_BIT,stage,0,0,nullptr,1,&barrier,0,nullptr); submit(); destroy(staging); return b;
	}
	VkShaderModule shader(const char* path){
		std::ifstream f(path,std::ios::binary|std::ios::ate); require(bool(f),"shader missing"); auto size=static_cast<size_t>(f.tellg()); require(size>0 && size%4==0,"SPIR-V size"); std::vector<uint32_t> code(size/4); f.seekg(0); f.read(reinterpret_cast<char*>(code.data()),size); require(bool(f),"SPIR-V read");
		VkShaderModuleCreateInfo s{VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO}; s.codeSize=size; s.pCode=code.data(); VkShaderModule m{}; check(vkCreateShaderModule(dev,&s,nullptr,&m)); return m;
	}
	Fixture(const char* vertex,const char* draw_id_vertex,const char* fragment,bool amd){
		VkApplicationInfo app{VK_STRUCTURE_TYPE_APPLICATION_INFO}; app.pApplicationName="native multi-draw oracle"; app.apiVersion=VK_API_VERSION_1_1;
		VkInstanceCreateInfo ci{VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO}; ci.pApplicationInfo=&app; check(vkCreateInstance(&ci,nullptr,&instance));
		uint32_t count=0; check(vkEnumeratePhysicalDevices(instance,&count,nullptr)); require(count>0,"no devices"); std::vector<VkPhysicalDevice> devices(count); check(vkEnumeratePhysicalDevices(instance,&count,devices.data()));
		for(auto p:devices){ VkPhysicalDeviceProperties x{}; vkGetPhysicalDeviceProperties(p,&x); if(!amd || (x.vendorID==0x1002 && x.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU)){ physical=p; break; } }
		require(physical!=VK_NULL_HANDLE,"physical AMD device required"); vkGetPhysicalDeviceProperties(physical,&props); vkGetPhysicalDeviceMemoryProperties(physical,&memories);
		std::printf("DR29_DRAW_DEVICE vendor=%04x device=%04x type=%d driver=%u name=%s\n",props.vendorID,props.deviceID,props.deviceType,props.driverVersion,props.deviceName);
		require(props.limits.maxDrawIndirectCount>=max_batch,"insufficient indirect limit");
		count=0; check(vkEnumerateDeviceExtensionProperties(physical,nullptr,&count,nullptr)); std::vector<VkExtensionProperties> exts(count); check(vkEnumerateDeviceExtensionProperties(physical,nullptr,&count,exts.data()));
		require(std::any_of(exts.begin(),exts.end(),[](auto& e){ return strcmp(e.extensionName,VK_EXT_CONDITIONAL_RENDERING_EXTENSION_NAME)==0; }),"conditional rendering unavailable");
		VkPhysicalDeviceConditionalRenderingFeaturesEXT conditional{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CONDITIONAL_RENDERING_FEATURES_EXT};
		VkPhysicalDeviceShaderDrawParametersFeatures ids{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DRAW_PARAMETERS_FEATURES}; ids.pNext=&conditional;
		VkPhysicalDeviceFeatures2 features{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2}; features.pNext=&ids; vkGetPhysicalDeviceFeatures2(physical,&features);
		require(features.features.multiDrawIndirect && features.features.drawIndirectFirstInstance && ids.shaderDrawParameters && conditional.conditionalRendering,"required features unavailable");
		conditional.inheritedConditionalRendering=VK_FALSE; VkPhysicalDeviceFeatures enabled{}; enabled.multiDrawIndirect=VK_TRUE; enabled.drawIndirectFirstInstance=VK_TRUE;
		count=0; vkGetPhysicalDeviceQueueFamilyProperties(physical,&count,nullptr); std::vector<VkQueueFamilyProperties> families(count); vkGetPhysicalDeviceQueueFamilyProperties(physical,&count,families.data());
		for(family=0;family<count;++family) if((families[family].queueFlags&VK_QUEUE_GRAPHICS_BIT) && families[family].timestampValidBits) break; require(family<count,"graphics timestamps unavailable"); timestamp_bits=families[family].timestampValidBits;
		float priority=1; VkDeviceQueueCreateInfo q{VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO}; q.queueFamilyIndex=family; q.queueCount=1; q.pQueuePriorities=&priority;
		const char* ext=VK_EXT_CONDITIONAL_RENDERING_EXTENSION_NAME; VkDeviceCreateInfo d{VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO}; d.pNext=&ids; d.queueCreateInfoCount=1; d.pQueueCreateInfos=&q; d.pEnabledFeatures=&enabled; d.enabledExtensionCount=1; d.ppEnabledExtensionNames=&ext; check(vkCreateDevice(physical,&d,nullptr,&dev)); vkGetDeviceQueue(dev,family,0,&queue);
		begin_conditional=reinterpret_cast<PFN_vkCmdBeginConditionalRenderingEXT>(vkGetDeviceProcAddr(dev,"vkCmdBeginConditionalRenderingEXT")); end_conditional=reinterpret_cast<PFN_vkCmdEndConditionalRenderingEXT>(vkGetDeviceProcAddr(dev,"vkCmdEndConditionalRenderingEXT")); require(begin_conditional && end_conditional,"conditional functions unavailable");
		VkCommandPoolCreateInfo pc{VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO}; pc.flags=VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT; pc.queueFamilyIndex=family; check(vkCreateCommandPool(dev,&pc,nullptr,&pool));
		VkCommandBufferAllocateInfo ca{VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO}; ca.commandPool=pool; ca.level=VK_COMMAND_BUFFER_LEVEL_PRIMARY; ca.commandBufferCount=1; check(vkAllocateCommandBuffers(dev,&ca,&cmd));
		VkFenceCreateInfo fc{VK_STRUCTURE_TYPE_FENCE_CREATE_INFO}; check(vkCreateFence(dev,&fc,nullptr,&fence));
		VkQueryPoolCreateInfo qc{VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO}; qc.queryType=VK_QUERY_TYPE_TIMESTAMP; qc.queryCount=2; check(vkCreateQueryPool(dev,&qc,nullptr,&queries));
		std::array<VkDrawIndirectCommand,n> draws{}; std::array<VkDrawIndexedIndirectCommand,n> indexed{};
		for(uint32_t i=0;i<n;++i){ draws[i]={6,1,6*(i%4),i}; indexed[i]={6,1,6*(i%2),int32_t(6*(i%4)),i}; }
		args[0]=upload(draws.data(),sizeof(draws),VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT,VK_ACCESS_INDIRECT_COMMAND_READ_BIT,VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT);
		args[1]=upload(indexed.data(),sizeof(indexed),VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT,VK_ACCESS_INDIRECT_COMMAND_READ_BIT,VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT);
		// read-only overlapping buffer aliases; retain owner allocation until all fence waits finish
		for(uint32_t i=0;i<2;++i){
			VkBufferCreateInfo a{VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO}; a.size=i?sizeof(indexed):sizeof(draws); a.usage=VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT|VK_BUFFER_USAGE_TRANSFER_DST_BIT; a.sharingMode=VK_SHARING_MODE_EXCLUSIVE;
			check(vkCreateBuffer(dev,&a,nullptr,&alias[i]));
			VkMemoryRequirements ra{},rb{}; vkGetBufferMemoryRequirements(dev,args[i].b,&ra); vkGetBufferMemoryRequirements(dev,alias[i],&rb);
			require(ra.size==rb.size && ra.alignment==rb.alignment && ra.memoryTypeBits==rb.memoryTypeBits,"alias requirements");
			check(vkBindBufferMemory(dev,alias[i],args[i].m,0));
		}
		uint16_t ix[12]={0,1,2,3,4,5,6,7,8,9,10,11}; indices=upload(ix,sizeof(ix),VK_BUFFER_USAGE_INDEX_BUFFER_BIT,VK_ACCESS_INDEX_READ_BIT,VK_PIPELINE_STAGE_VERTEX_INPUT_BIT);
		uint32_t zero=0; predicate=upload(&zero,4,VK_BUFFER_USAGE_CONDITIONAL_RENDERING_BIT_EXT,VK_ACCESS_CONDITIONAL_RENDERING_READ_BIT_EXT,VK_PIPELINE_STAGE_CONDITIONAL_RENDERING_BIT_EXT);
		readback=buffer(width*height*4,VK_BUFFER_USAGE_TRANSFER_DST_BIT,VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT|VK_MEMORY_PROPERTY_HOST_COHERENT_BIT); void* ptr=nullptr; check(vkMapMemory(dev,readback.m,0,width*height*4,0,&ptr)); mapped=static_cast<uint8_t*>(ptr);
		VkImageCreateInfo im{VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO}; im.imageType=VK_IMAGE_TYPE_2D; im.format=VK_FORMAT_R8G8B8A8_UINT; im.extent={width,height,1}; im.mipLevels=1; im.arrayLayers=1; im.samples=VK_SAMPLE_COUNT_1_BIT; im.tiling=VK_IMAGE_TILING_OPTIMAL; im.usage=VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT|VK_IMAGE_USAGE_TRANSFER_SRC_BIT; im.sharingMode=VK_SHARING_MODE_EXCLUSIVE; im.initialLayout=VK_IMAGE_LAYOUT_UNDEFINED; check(vkCreateImage(dev,&im,nullptr,&image));
		VkMemoryRequirements req{}; vkGetImageMemoryRequirements(dev,image,&req); VkMemoryAllocateInfo ma{VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO}; ma.allocationSize=req.size; ma.memoryTypeIndex=type(req.memoryTypeBits,VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT); check(vkAllocateMemory(dev,&ma,nullptr,&image_memory)); check(vkBindImageMemory(dev,image,image_memory,0));
		VkImageViewCreateInfo iv{VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO}; iv.image=image; iv.viewType=VK_IMAGE_VIEW_TYPE_2D; iv.format=im.format; iv.subresourceRange={VK_IMAGE_ASPECT_COLOR_BIT,0,1,0,1}; check(vkCreateImageView(dev,&iv,nullptr,&view));
		VkAttachmentDescription att{}; att.format=im.format; att.samples=VK_SAMPLE_COUNT_1_BIT; att.loadOp=VK_ATTACHMENT_LOAD_OP_CLEAR; att.storeOp=VK_ATTACHMENT_STORE_OP_STORE; att.stencilLoadOp=VK_ATTACHMENT_LOAD_OP_DONT_CARE; att.stencilStoreOp=VK_ATTACHMENT_STORE_OP_DONT_CARE; att.initialLayout=VK_IMAGE_LAYOUT_UNDEFINED; att.finalLayout=VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL;
		VkAttachmentReference ar{0,VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL}; VkSubpassDescription sub{}; sub.pipelineBindPoint=VK_PIPELINE_BIND_POINT_GRAPHICS; sub.colorAttachmentCount=1; sub.pColorAttachments=&ar;
		VkSubpassDependency deps[2]{}; deps[0].srcSubpass=VK_SUBPASS_EXTERNAL; deps[0].dstSubpass=0; deps[0].srcStageMask=VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT; deps[0].dstStageMask=VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT; deps[0].dstAccessMask=VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
		deps[1].srcSubpass=0; deps[1].dstSubpass=VK_SUBPASS_EXTERNAL; deps[1].srcStageMask=VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT; deps[1].dstStageMask=VK_PIPELINE_STAGE_TRANSFER_BIT; deps[1].srcAccessMask=VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT; deps[1].dstAccessMask=VK_ACCESS_TRANSFER_READ_BIT;
		VkRenderPassCreateInfo rp{VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO}; rp.attachmentCount=1; rp.pAttachments=&att; rp.subpassCount=1; rp.pSubpasses=&sub; rp.dependencyCount=2; rp.pDependencies=deps; check(vkCreateRenderPass(dev,&rp,nullptr,&pass));
		VkFramebufferCreateInfo fi{VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO}; fi.renderPass=pass; fi.attachmentCount=1; fi.pAttachments=&view; fi.width=width; fi.height=height; fi.layers=1; check(vkCreateFramebuffer(dev,&fi,nullptr,&fb));
		VkPipelineLayoutCreateInfo pl{VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO}; check(vkCreatePipelineLayout(dev,&pl,nullptr,&layout));
		auto fs=shader(fragment);
		for(uint32_t i=0;i<2;++i){
			auto vs=shader(i?draw_id_vertex:vertex); VkPipelineShaderStageCreateInfo stages[2]{};
			for(auto& s:stages){ s.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO; s.pName="main"; }
			stages[0].stage=VK_SHADER_STAGE_VERTEX_BIT; stages[0].module=vs; stages[1].stage=VK_SHADER_STAGE_FRAGMENT_BIT; stages[1].module=fs;
			VkPipelineVertexInputStateCreateInfo vi{VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO};
			VkPipelineInputAssemblyStateCreateInfo ia{VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO}; ia.topology=VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST;
			VkViewport vp{0,0,float(width),float(height),0,1}; VkRect2D rect{{0,0},{width,height}}; VkPipelineViewportStateCreateInfo vps{VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO}; vps.viewportCount=1; vps.pViewports=&vp; vps.scissorCount=1; vps.pScissors=&rect;
			VkPipelineRasterizationStateCreateInfo rs{VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO}; rs.polygonMode=VK_POLYGON_MODE_FILL; rs.cullMode=VK_CULL_MODE_NONE; rs.frontFace=VK_FRONT_FACE_COUNTER_CLOCKWISE; rs.lineWidth=1;
			VkPipelineMultisampleStateCreateInfo ms{VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO}; ms.rasterizationSamples=VK_SAMPLE_COUNT_1_BIT;
			VkPipelineColorBlendAttachmentState blend{}; blend.colorWriteMask=15; VkPipelineColorBlendStateCreateInfo bs{VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO}; bs.attachmentCount=1; bs.pAttachments=&blend;
			VkGraphicsPipelineCreateInfo gp{VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO}; gp.stageCount=2; gp.pStages=stages; gp.pVertexInputState=&vi; gp.pInputAssemblyState=&ia; gp.pViewportState=&vps; gp.pRasterizationState=&rs; gp.pMultisampleState=&ms; gp.pColorBlendState=&bs; gp.layout=layout; gp.renderPass=pass; check(vkCreateGraphicsPipelines(dev,VK_NULL_HANDLE,1,&gp,nullptr,&pipelines[i])); vkDestroyShaderModule(dev,vs,nullptr);
		}
		vkDestroyShaderModule(dev,fs,nullptr);
	}
	~Fixture(){
		vkDeviceWaitIdle(dev); vkUnmapMemory(dev,readback.m);
		for(auto p:pipelines) vkDestroyPipeline(dev,p,nullptr);
		vkDestroyPipelineLayout(dev,layout,nullptr); vkDestroyFramebuffer(dev,fb,nullptr); vkDestroyRenderPass(dev,pass,nullptr); vkDestroyImageView(dev,view,nullptr); vkDestroyImage(dev,image,nullptr); vkFreeMemory(dev,image_memory,nullptr);
		for(auto a:alias) vkDestroyBuffer(dev,a,nullptr);
		for(auto b:{args[0],args[1],indices,predicate,readback}) destroy(b);
		vkDestroyQueryPool(dev,queries,nullptr); vkDestroyFence(dev,fence,nullptr); vkDestroyCommandPool(dev,pool,nullptr); vkDestroyDevice(dev,nullptr); vkDestroyInstance(instance,nullptr);
	}
	Timing run(bool indexed,bool predicated,uint32_t cap,bool draw_id=false,bool unsafe_control=false,uint32_t run_length=130,bool alias_test=false,bool adaptive=false,bool mixed=false){
		require(cap>=1 && cap<=max_batch && run_length>=1 && run_length<=n,"invalid batch/run length");
		// guard all shaders observing DrawIndex; unsafe arm is an explicit negative control only
		uint32_t actual=(draw_id && !unsafe_control) || (adaptive && !mixed && run_length<8)?1:cap;
		if(actual==1) adaptive=false;
		auto start=Clock::now(); begin(); vkCmdResetQueryPool(cmd,queries,0,2);
		VkClearValue clear{}; VkRenderPassBeginInfo rp{VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO}; rp.renderPass=pass; rp.framebuffer=fb; rp.renderArea={{0,0},{width,height}}; rp.clearValueCount=1; rp.pClearValues=&clear; vkCmdBeginRenderPass(cmd,&rp,VK_SUBPASS_CONTENTS_INLINE);
		vkCmdBindPipeline(cmd,VK_PIPELINE_BIND_POINT_GRAPHICS,pipelines[draw_id]);
		if(indexed) vkCmdBindIndexBuffer(cmd,indices.b,0,VK_INDEX_TYPE_UINT16);
		uint32_t calls=0,stride=indexed?sizeof(VkDrawIndexedIndirectCommand):sizeof(VkDrawIndirectCommand);
		// immutable partition lookup, no repeated policy/validation in the emit loop
		struct Partition { std::array<uint8_t,5> sizes{}; uint8_t count=0; };
		static constexpr auto partitions=[]{
			std::array<Partition,n+1> out{};
			for(uint32_t length=8;length<=n;++length){
				uint32_t batches=(length+31)/32, base=length/batches, extra=length%batches;
				out[length].count=uint8_t(batches);
				for(uint32_t k=0;k<batches;++k) out[length].sizes[k]=uint8_t(base+(k<extra));
			}
			return out;
		}();
		auto emit=[&](uint32_t first,uint32_t end,VkBuffer arg_buffer){
			require(first<=end && end<=n,"draw bounds");
			const uint32_t length=end-first;
			auto command=[&](uint32_t index,uint32_t count){
				if(indexed) vkCmdDrawIndexedIndirect(cmd,arg_buffer,VkDeviceSize(index)*stride,count,stride);
				else vkCmdDrawIndirect(cmd,arg_buffer,VkDeviceSize(index)*stride,count,stride);
				++calls;
			};
			// one original singleton loop; short and DrawIndex fallback use exactly this route
			if(actual==1 || (adaptive && length<8)){
				for(;first<end;++first) command(first,1);
				return;
			}
			if(adaptive){
				const auto& p=partitions[length];
				if(p.count==1){ command(first,length); return; }
				for(uint32_t k=0;k<p.count;++k){
					command(first,p.sizes[k]); first+=p.sizes[k];
				}
				return;
			}
			// retained unsafe DrawIndex negative-control route
			while(first<end){ uint32_t count=std::min(actual,end-first); command(first,count); first+=count; }
		};
		uint32_t epoch=0,run_index=0;
		const std::array<uint32_t,12> schedule={1,3,7,8,9,16,24,31,32,33,63,64};
		auto emit_runs=[&](uint32_t first,uint32_t end){
			while(first<end){
				uint32_t span=mixed?schedule[(run_index++)%schedule.size()]:run_length;
				uint32_t next=std::min(first+span,end);
				// a real state rebind separates synthetic compatible runs
				vkCmdBindPipeline(cmd,VK_PIPELINE_BIND_POINT_GRAPHICS,pipelines[draw_id]);
				VkBuffer selected=alias_test && (epoch++%2)?alias[indexed]:args[indexed].b;
				emit(first,next,selected); first=next;
			}
		};
		vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,queries,0);
		if(predicated){ emit_runs(0,98); VkConditionalRenderingBeginInfoEXT p{VK_STRUCTURE_TYPE_CONDITIONAL_RENDERING_BEGIN_INFO_EXT}; p.buffer=predicate.b; begin_conditional(cmd,&p); emit_runs(98,n); end_conditional(cmd); } else emit_runs(0,n);
		vkCmdWriteTimestamp(cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,queries,1); vkCmdEndRenderPass(cmd);
		VkBufferImageCopy copy{}; copy.imageSubresource={VK_IMAGE_ASPECT_COLOR_BIT,0,0,1}; copy.imageExtent={width,height,1}; vkCmdCopyImageToBuffer(cmd,image,VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,readback.b,1,&copy);
		VkBufferMemoryBarrier b{VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER}; b.srcAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT; b.dstAccessMask=VK_ACCESS_HOST_READ_BIT; b.srcQueueFamilyIndex=b.dstQueueFamilyIndex=VK_QUEUE_FAMILY_IGNORED; b.buffer=readback.b; b.size=width*height*4; vkCmdPipelineBarrier(cmd,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,0,0,nullptr,1,&b,0,nullptr);
		auto recorded=Clock::now(); auto submission=submit(); auto done=Clock::now();
		uint64_t ts[2]{}; check(vkGetQueryPoolResults(dev,queries,0,2,sizeof(ts),ts,sizeof(uint64_t),VK_QUERY_RESULT_64_BIT|VK_QUERY_RESULT_WAIT_BIT)); uint64_t mask=timestamp_bits==64?UINT64_MAX:((uint64_t(1)<<timestamp_bits)-1); double gpu=double((ts[1]-ts[0])&mask)*props.limits.timestampPeriod/1000.0;
		std::array<uint8_t,width*height*4> pixels{}; memcpy(pixels.data(),mapped,pixels.size()); auto finished=Clock::now();
		uint32_t visible=predicated?98:n, changed=0;
		for(uint32_t y=0;y<height;++y) for(uint32_t x=0;x<width;++x){
			uint32_t i=(y/8)*8+x/8; while(i+64<visible)i+=64;
			uint32_t group=i%4+(indexed?i%2:0),draw=draw_id?i%actual:0;
			uint8_t expected[4]={uint8_t(i+1),uint8_t(group+1),uint8_t(165+draw),255}; auto pixel=pixels.data()+(y*width+x)*4;
			if(memcmp(pixel,expected,4)!=0){ std::fprintf(stderr,"DR29_DRAW_MISMATCH x=%u y=%u indexed=%d predicated=%d cap=%u id=%d got=%u,%u,%u,%u expected=%u,%u,%u,%u\n",x,y,indexed,predicated,cap,draw_id,pixel[0],pixel[1],pixel[2],pixel[3],expected[0],expected[1],expected[2],expected[3]); std::exit(3); }
			if(pixel[2]!=165) ++changed;
		}
		uint32_t oracle_index=0;
		auto blocks=[&](uint32_t remaining){
			uint32_t count=0;
			while(remaining){
				uint32_t length=std::min(remaining,mixed?schedule[oracle_index++%schedule.size()]:run_length);
				count+=actual==1 || (adaptive && length<8)?length:(length+actual-1)/actual;
				remaining-=length;
			}
			return count;
		};
		uint32_t expected_calls=predicated?blocks(98):blocks(n);
		if(predicated) expected_calls+=blocks(32);
		require(calls==expected_calls,"actual draw count");
		if(unsafe_control){ require(changed>0,"DrawIndex negative control did not activate"); std::printf("DR29_DRAW_ID_NEGATIVE changed_pixels=%u calls=%u\n",changed,calls); }
		return {us(start,finished),us(start,recorded),submission[0],submission[1],us(done,finished),gpu,calls};
	}
};
static double median(std::vector<double> v){ std::sort(v.begin(),v.end()); return (v[v.size()/2-1]+v[v.size()/2])/2; }
int main(int argc,char** argv){
	require(argc>=5,"usage: oracle vs.spv vs_drawid.spv fs.spv block [--amd]"); int block=atoi(argv[4]); require(block>=0 && block<3,"invalid block");
	guard_oracle(); Fixture f(argv[1],argv[2],argv[3],argc>5 && strcmp(argv[5],"--amd")==0);
	for(int i=0;i<2;++i) for(int p=0;p<2;++p){ auto guarded=f.run(i,p,32,true,false); require(guarded.calls==n,"DrawIndex guard"); f.run(i,p,32,true,true); }
	for(int i=0;i<2;++i) for(int p=0;p<2;++p){
		auto a=f.run(i,p,1,false,false,8,true), b=f.run(i,p,32,false,false,8,true);
		require(a.calls==n && b.calls<n,"read-only alias control");
		std::printf("DR30_DRAW_ALIAS_EXACT indexed=%d predicated=%d calls=%u->%u pixels=%u\n",i,p,a.calls,b.calls,width*height*2);
	}
	bool gate=true;
	for(int ci=0;ci<4;++ci){
		int id=(ci+block)%4,indexed=id/2,predicated=id%2;
		std::array<uint32_t,15> lengths={1,2,3,4,7,8,9,16,24,32,33,39,64,65,130};
		for(int j=0;j<15;++j){
			uint32_t length=lengths[(j+ci+block)%15]; bool mixed=length==130; for(int w=0;w<2;++w){ f.run(indexed,predicated,1,false,false,length,true,false,mixed); f.run(indexed,predicated,32,false,false,length,true,true,mixed); }
			std::vector<double> total,record,enqueue,wait,gpu;
			uint32_t calls=0;
			for(int pair=0;pair<24;++pair){
				Timing a{},b{};
				if((pair+block)%2){ b=f.run(indexed,predicated,32,false,false,length,true,true,mixed); a=f.run(indexed,predicated,1,false,false,length,true,false,mixed); }
				else{ a=f.run(indexed,predicated,1,false,false,length,true,false,mixed); b=f.run(indexed,predicated,32,false,false,length,true,true,mixed); }
				calls=b.calls; total.push_back((b.total/a.total-1)*100); record.push_back(b.record-a.record); enqueue.push_back(b.enqueue-a.enqueue); wait.push_back(b.wait-a.wait); gpu.push_back(b.gpu-a.gpu);
				std::printf("DR32_PLAN_PAIR block=%d case=%d length=%u pair=%d total_us=%.3f,%.3f record_us=%.3f,%.3f enqueue_us=%.3f,%.3f wait_us=%.3f,%.3f gpu_us=%.3f,%.3f\n",block,id,length,pair,a.total,b.total,a.record,b.record,a.enqueue,b.enqueue,a.wait,b.wait,a.gpu,b.gpu);
			}
			double t=median(total),g=median(gpu); gate &= t<=0 && g<=0;
			std::printf("DR32_PLAN_EXACT block=%d case=%d length=%u calls=130->%u pixels=%u total_pct=%.6f record_delta_us=%.3f enqueue_delta_us=%.3f wait_delta_us=%.3f gpu_delta_us=%.3f\n",block,id,length,calls,width*height*52,t,median(record),median(enqueue),median(wait),g);
		}
	}
	std::printf("DR32_PLAN_DIAGNOSTIC block=%d physical_amd=%s strict_total_gpu_gate=%s no_qualification=true\n",block,f.props.vendorID==0x1002 && f.props.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU?"true":"false",gate?"PASS":"FAIL");
	return 0;
}
