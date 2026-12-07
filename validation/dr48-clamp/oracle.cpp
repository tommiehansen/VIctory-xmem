// Isolated Vulkan analogue of the actual batch HLSL, not a D3D12 State test.
#define main dr29_oracle_main
#include "../dr29-native-semantic/oracle.cpp"
#undef main
#include <numeric>

static constexpr uint32_t budget_limit=1u<<27, record_stride=8;
static constexpr uint32_t max_jobs=256, untouched=0xfeedface;
struct Job {uint32_t kind,source,times; std::array<uint32_t,5> words;};
struct Result {std::vector<uint32_t> words; double record,total,gpu;};
static uint32_t words(uint32_t kind){return kind==0?4:kind==1?5:3;}

static std::vector<uint32_t> expected(const std::vector<Job>& jobs){
	std::vector<uint32_t> out(jobs.size()*record_stride+5,untouched);
	uint32_t used=0,largest=0,asked=0,refused=0,biggest=0;
	for(size_t i=0;i<jobs.size();++i){
		const auto& job=jobs[i];
		auto r=job.words;
		uint32_t cost=0,mesh=0;
		if(job.kind<=1){
			if(r[0]>=1u<<23) r[0]=r[1]=0;
			r[1]=std::min(r[1],(1u<<26)/std::max(r[0],1u));
			cost=r[0]*r[1];
		}else if(job.kind==2){
			r[0]=std::min(r[0],r[0]<=(1u<<20)?1u<<20:65535u);
			r[1]=std::min(r[1],65535u);
			r[2]=std::min(r[2],65535u);
			if((r[1] && r[0]>(1u<<20)/r[1]) || (r[2] && r[0]*r[1]>(1u<<20)/r[2])) r[0]=r[1]=r[2]=0;
			cost=r[0]*r[1]*r[2]*64u;
		}else{
			if(r[0]>65535u) r[0]=r[1]=r[2]=0;
			mesh=r[0];
			r[1]=r[0]?1u:std::min(r[1],1u);
			r[2]=r[0]?1u:std::min(r[2],1u);
			cost=r[0]*r[1]*r[2]*128u;
		}
		cost*=job.times;
		largest=std::max(largest,mesh);
		asked+=std::min(mesh,1u<<24);
		if(cost>=1u<<22) biggest=std::max(biggest,cost);
		if(cost>budget_limit-used){
			++refused;
			r[0]=r[1]=0;
			if(job.kind>1) r[2]=0;
		}
		used=std::min(budget_limit,used+cost);
		std::copy_n(r.begin(),words(job.kind),out.begin()+i*record_stride);
	}
	// Multiple groups may reserve in either order. The exact ordered
	// saturation oracle is only used for one group, or all-fit batches.
	require(jobs.size()<=64 || refused==0,"unordered exhausted batch not exact");
	const std::array<uint32_t,5> counters={used,largest,asked,refused,biggest};
	std::copy(counters.begin(),counters.end(),out.end()-5);
	return out;
}

struct ClampFixture {
	Fixture& f;
	std::array<Buffer,4> sources{};
	Buffer jobs{},budget{};
	std::array<uint32_t*,4> source_ptr{};
	uint32_t* job_ptr{};
	uint32_t* budget_ptr{};
	VkDescriptorSetLayout desc{};
	VkPipelineLayout layout{};
	VkDescriptorPool pool{};
	VkDescriptorSet set{};
	std::array<VkPipeline,3> passes{};
	ClampFixture(Fixture& fixture,const char* const* paths):f(fixture){
		auto mapped_buffer=[&](uint32_t*& ptr){
			auto b=f.make_buffer(VK_BUFFER_USAGE_STORAGE_BUFFER_BIT,VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT|VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
			void* data=nullptr;check(vkMapMemory(f.device,b.memory,0,capacity,0,&data));
			ptr=static_cast<uint32_t*>(data);return b;
		};
		for(size_t i=0;i<sources.size();++i) sources[i]=mapped_buffer(source_ptr[i]);
		jobs=mapped_buffer(job_ptr);budget=mapped_buffer(budget_ptr);
		std::array<VkDescriptorSetLayoutBinding,7> bindings{};
		for(uint32_t i=0;i<bindings.size();++i){
			bindings[i].binding=i;bindings[i].descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
			bindings[i].descriptorCount=1;bindings[i].stageFlags=VK_SHADER_STAGE_COMPUTE_BIT;
		}
		VkDescriptorSetLayoutCreateInfo dl{VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO};dl.bindingCount=bindings.size();dl.pBindings=bindings.data();
		check(vkCreateDescriptorSetLayout(f.device,&dl,nullptr,&desc));
		VkPipelineLayoutCreateInfo pl{VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO};pl.setLayoutCount=1;pl.pSetLayouts=&desc;
		check(vkCreatePipelineLayout(f.device,&pl,nullptr,&layout));
		VkDescriptorPoolSize ps{VK_DESCRIPTOR_TYPE_STORAGE_BUFFER,7};
		VkDescriptorPoolCreateInfo dp{VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO};dp.maxSets=1;dp.poolSizeCount=1;dp.pPoolSizes=&ps;
		check(vkCreateDescriptorPool(f.device,&dp,nullptr,&pool));
		VkDescriptorSetAllocateInfo da{VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO};da.descriptorPool=pool;da.descriptorSetCount=1;da.pSetLayouts=&desc;
		check(vkAllocateDescriptorSets(f.device,&da,&set));
		std::array<VkDescriptorBufferInfo,7> info{};
		for(size_t i=0;i<4;++i) info[i]={sources[i].buffer,0,capacity};
		info[4]={jobs.buffer,0,capacity};info[5]={f.dst.buffer,0,capacity};info[6]={budget.buffer,0,capacity};
		std::array<VkWriteDescriptorSet,7> writes{};
		for(uint32_t i=0;i<writes.size();++i){
			writes[i].sType=VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET;writes[i].dstSet=set;writes[i].dstBinding=i;
			writes[i].descriptorCount=1;writes[i].descriptorType=VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;writes[i].pBufferInfo=&info[i];
		}
		vkUpdateDescriptorSets(f.device,writes.size(),writes.data(),0,nullptr);
		for(size_t i=0;i<passes.size();++i){
			std::ifstream in(paths[i],std::ios::binary|std::ios::ate);require(bool(in),"clamp SPIR-V missing");
			auto bytes=in.tellg();require(bytes>0 && bytes%4==0,"SPIR-V size");
			std::vector<uint32_t> code(size_t(bytes)/4);in.seekg(0);in.read(reinterpret_cast<char*>(code.data()),bytes);require(bool(in),"SPIR-V read");
			VkShaderModuleCreateInfo sm{VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO};sm.codeSize=code.size()*4;sm.pCode=code.data();
			VkShaderModule module{};check(vkCreateShaderModule(f.device,&sm,nullptr,&module));
			VkComputePipelineCreateInfo cp{VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO};
			cp.stage.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;cp.stage.stage=VK_SHADER_STAGE_COMPUTE_BIT;cp.stage.module=module;cp.stage.pName="main";cp.layout=layout;
			check(vkCreateComputePipelines(f.device,VK_NULL_HANDLE,1,&cp,nullptr,&passes[i]));
			vkDestroyShaderModule(f.device,module,nullptr);
		}
	}
	~ClampFixture(){
		check(vkDeviceWaitIdle(f.device));
		for(auto pass:passes)vkDestroyPipeline(f.device,pass,nullptr);
		vkDestroyDescriptorPool(f.device,pool,nullptr);
		vkDestroyPipelineLayout(f.device,layout,nullptr);
		vkDestroyDescriptorSetLayout(f.device,desc,nullptr);
		for(auto b:{sources[0],sources[1],sources[2],sources[3],jobs,budget}){
			vkUnmapMemory(f.device,b.memory);vkDestroyBuffer(f.device,b.buffer,nullptr);vkFreeMemory(f.device,b.memory,nullptr);
		}
	}
	Result run(const std::vector<Job>& input,int arm){
		require(!input.empty() && input.size()<=max_jobs,"job count");
		job_ptr[0]=input.size();job_ptr[1]=job_ptr[2]=job_ptr[3]=0;
		for(size_t i=0;i<input.size();++i){
			const auto& j=input[i];
			require(j.source<4 && j.times>=1 && j.times<=31,"job input");
			require(arm!=1 || j.source==0,"compact single-source admission");
			std::copy(j.words.begin(),j.words.end(),source_ptr[j.source]+i*record_stride);
			auto at=job_ptr+4+i*4;
			at[0]=j.source|(j.kind<<4)|(words(j.kind)<<8)|(j.times<<16);
			at[1]=at[2]=i*record_stride*4;at[3]=0;
		}
		std::fill_n(budget_ptr,5,0u);
		const VkDeviceSize bytes=input.size()*record_stride*4;
		const auto start=Clock::now();
		f.begin();vkCmdResetQueryPool(f.cmd,f.queries,0,2);
		vkCmdFillBuffer(f.cmd,f.dst.buffer,0,bytes,untouched);
		f.barrier(f.dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_SHADER_WRITE_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,bytes);
		for(auto b:sources) f.barrier(b.buffer,VK_ACCESS_HOST_WRITE_BIT,VK_ACCESS_SHADER_READ_BIT,VK_PIPELINE_STAGE_HOST_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT);
		f.barrier(jobs.buffer,VK_ACCESS_HOST_WRITE_BIT,VK_ACCESS_SHADER_READ_BIT,VK_PIPELINE_STAGE_HOST_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT);
		f.barrier(budget.buffer,VK_ACCESS_HOST_WRITE_BIT,VK_ACCESS_SHADER_READ_BIT|VK_ACCESS_SHADER_WRITE_BIT,VK_PIPELINE_STAGE_HOST_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT);
		vkCmdWriteTimestamp(f.cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,f.queries,0);
		vkCmdBindPipeline(f.cmd,VK_PIPELINE_BIND_POINT_COMPUTE,passes[arm]);
		vkCmdBindDescriptorSets(f.cmd,VK_PIPELINE_BIND_POINT_COMPUTE,layout,0,1,&set,0,nullptr);
		vkCmdDispatch(f.cmd,(input.size()+63)/64,1,1);
		vkCmdWriteTimestamp(f.cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,f.queries,1);
		f.barrier(f.dst.buffer,VK_ACCESS_SHADER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
		f.copy(f.dst.buffer,f.staging.buffer,0,0,bytes);
		f.barrier(f.staging.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_HOST_READ_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,bytes);
		f.barrier(budget.buffer,VK_ACCESS_SHADER_WRITE_BIT,VK_ACCESS_HOST_READ_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,VK_PIPELINE_STAGE_HOST_BIT);
		const auto recorded=Clock::now();f.finish();
		uint64_t ts[2]{};
		check(vkGetQueryPoolResults(f.device,f.queries,0,2,sizeof(ts),ts,sizeof(uint64_t),VK_QUERY_RESULT_64_BIT|VK_QUERY_RESULT_WAIT_BIT));
		const uint64_t mask=f.timestamp_bits==64?UINT64_MAX:((uint64_t(1)<<f.timestamp_bits)-1);
		const double gpu=double((ts[1]-ts[0])&mask)*f.props.limits.timestampPeriod/1000.0;
		const auto end=Clock::now();
		std::vector<uint32_t> result(f.mapped,f.mapped+input.size()*record_stride);
		result.insert(result.end(),budget_ptr,budget_ptr+5);
		return {std::move(result),us(start,recorded),us(start,end),gpu};
	}
};

int main(int argc,char** argv){
	require(argc==6 || argc==7,"usage: oracle scalar.spv original.spv singleton.spv aggregate.spv block [--amd]");
	const int block=atoi(argv[5]);require(block>=0 && block<3,"block");
	Fixture f(argv[1],argc==7 && std::strcmp(argv[6],"--amd")==0);
	const char* paths[]={argv[2],argv[3],argv[4]};
	ClampFixture clamp(f,paths);
	uint64_t exact=0;
	auto run=[&](const std::vector<Job>& jobs,int arm,const std::vector<uint32_t>& oracle){
		auto result=clamp.run(jobs,arm);require(result.words==oracle,"clamp CPU/GPU record or budget mismatch");
		exact+=result.words.size();return result;
	};
	for(uint32_t kind:{0u,1u}) for(uint32_t vertices:{0u,1u,3u,1024u,1u<<22,(1u<<23)-1,1u<<23,UINT32_MAX})
		for(uint32_t instances:{0u,1u,7u,8u,9u,16u,1u<<26,(1u<<26)+1,UINT32_MAX}){
			std::vector<Job> jobs={{kind,0,1,{vertices,instances,3,4,5}}};
			const auto oracle=expected(jobs);for(int arm=0;arm<3;++arm)run(jobs,arm,oracle);
		}
	uint32_t gates=0,passed=0;
	for(uint32_t shape=0;shape<6;++shape){
		const std::vector<uint32_t> counts=shape==4?std::vector<uint32_t>{1,8,32,64}:
			shape==5?std::vector<uint32_t>{8,32,128,256}:std::vector<uint32_t>{1,8,32,65,128,129,193,256};
		for(uint32_t count:counts){
			std::vector<Job> jobs;
			for(uint32_t i=0;i<count;++i){
				const uint32_t kind=shape>=3?std::array<uint32_t,4>{0,1,2,10}[i%4]:i%2;
				const uint32_t instances=shape==0?1:shape==1?i%9:shape==2?9+i%8:1;
				Job job{kind,shape==5?i%2:0,1,{3+i%5,instances,1,4,5}};
				// Single group: exercise zero costs, saturation and repeated
				// execution charging without nondeterministic group ordering.
				if(shape==4){
					job.kind=i%2;job.times=i%3==0?31:1;
					job.words={i%5==0?0u:(1u<<23)-1,8,3,4,5};
				}
				jobs.push_back(job);
			}
			const auto oracle=expected(jobs);
			const std::vector<int> arms=shape==5?std::vector<int>{0,2}:std::vector<int>{0,1,2};
			for(int warm=0;warm<3;++warm)for(int arm:arms)run(jobs,arm,oracle);
			std::array<std::vector<double>,3> total,gpu,record;
			std::vector<double> aa;
			for(int pair=0;pair<16;++pair){
				std::array<Result,3> result{};
				for(size_t j=0;j<arms.size();++j){
					const int arm=arms[(j+pair+block)%arms.size()];
					result[arm]=run(jobs,arm,oracle);
				}
				const auto control=run(jobs,0,oracle);
				aa.push_back(control.gpu-result[0].gpu);
				for(int arm:arms)if(arm){
					total[arm].push_back((result[arm].total/result[0].total-1)*100);
					record[arm].push_back((result[arm].record/result[0].record-1)*100);
					gpu[arm].push_back(result[arm].gpu-result[0].gpu);
					std::printf("DR48_CLAMP_PAIR block=%d shape=%u count=%u arm=%d pair=%d total_us=%.6f,%.6f gpu_us=%.6f,%.6f record_us=%.6f,%.6f aa_gpu_us=%.6f\n",
						block,shape,count,arm,pair,result[0].total,result[arm].total,result[0].gpu,result[arm].gpu,result[0].record,result[arm].record,control.gpu);
				}
			}
			for(int arm:arms)if(arm){
				const double t=median(total[arm]),g=median(gpu[arm]),r=median(record[arm]);
				const bool pass=t<=0 && g<=0 && r<=0;++gates;passed+=pass;
				std::printf("DR48_CLAMP_GATE block=%d shape=%u count=%u arm=%d total_pct=%.6f gpu_delta_us=%.6f record_pct=%.6f aa_gpu_delta_us=%.6f strict=%s\n",
					block,shape,count,arm,t,g,r,median(aa),pass?"PASS":"FAIL");
			}
		}
	}
	std::printf("DR48_CLAMP_EXACT block=%d words=%llu gates=%u passed=%u physical_amd=%s\n",
		block,(unsigned long long)exact,gates,passed,f.props.vendorID==0x1002 && f.props.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU?"true":"false");
	return 0;
}
