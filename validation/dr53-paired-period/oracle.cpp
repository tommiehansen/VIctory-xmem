// Isolated Vulkan analogue of the exact fixed-period production vector kernel.
// The scalar and vector arms share recording, transfers, fences, and both
// dependencies. This is not a D3D12 State or gameplay benchmark.
#define main dr29_oracle_main
#include "../dr29-native-semantic/oracle.cpp"
#undef main

static VkPipeline make_vector(Fixture& f,const char* path){
	std::ifstream in(path,std::ios::binary|std::ios::ate);
	require(bool(in),"vector SPIR-V missing");
	auto bytes=in.tellg();
	require(bytes>0 && bytes%4==0,"vector SPIR-V size");
	std::vector<uint32_t> code(size_t(bytes)/4);
	in.seekg(0);
	in.read(reinterpret_cast<char*>(code.data()),bytes);
	require(bool(in),"vector SPIR-V read");
	VkShaderModuleCreateInfo sm{VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO};
	sm.codeSize=code.size()*4;
	sm.pCode=code.data();
	VkShaderModule module{};
	check(vkCreateShaderModule(f.device,&sm,nullptr,&module));
	VkComputePipelineCreateInfo cp{VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO};
	cp.stage.sType=VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
	cp.stage.stage=VK_SHADER_STAGE_COMPUTE_BIT;
	cp.stage.module=module;
	cp.stage.pName="main";
	cp.layout=f.layout;
	VkPipeline pipeline{};
	check(vkCreateComputePipelines(f.device,VK_NULL_HANDLE,1,&cp,nullptr,&pipeline));
	vkDestroyShaderModule(f.device,module,nullptr);
	return pipeline;
}

static uint32_t paired_dispatch_groups(uint32_t groups){
	return (groups/32)*4+(std::min(groups%32,16u)+3)/4;
}

static Times run_vector(Fixture& f,VkPipeline vector,VkPipeline paired,uint32_t groups,int arm,uint64_t& exact){
	const bool active=arm!=0 && groups>=256 && groups<=512;
	const uint32_t count=groups*64;
	const VkDeviceSize bytes=VkDeviceSize(count+2*guard)*4;
	const auto start=Clock::now();
	f.begin();
	vkCmdResetQueryPool(f.cmd,f.queries,0,2);
	vkCmdFillBuffer(f.cmd,f.dst.buffer,0,bytes,sentinel);
	f.barrier(f.dst.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_SHADER_WRITE_BIT,
		VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,bytes);
	vkCmdWriteTimestamp(f.cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,f.queries,0);
	const Params p{count,1024,0};
	vkCmdBindPipeline(f.cmd,VK_PIPELINE_BIND_POINT_COMPUTE,active?(arm==2?paired:vector):f.pipeline[2]);
	vkCmdBindDescriptorSets(f.cmd,VK_PIPELINE_BIND_POINT_COMPUTE,f.layout,0,1,&f.set,0,nullptr);
	vkCmdPushConstants(f.cmd,f.layout,VK_SHADER_STAGE_COMPUTE_BIT,0,sizeof(p),&p);
	vkCmdDispatch(f.cmd,active?(arm==2?paired_dispatch_groups(groups):(groups+3)/4):groups,1,1);
	vkCmdWriteTimestamp(f.cmd,VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,f.queries,1);
	f.barrier(f.dst.buffer,VK_ACCESS_SHADER_WRITE_BIT,VK_ACCESS_TRANSFER_READ_BIT,
		VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,bytes);
	f.copy(f.dst.buffer,f.staging.buffer,0,0,bytes);
	f.barrier(f.staging.buffer,VK_ACCESS_TRANSFER_WRITE_BIT,VK_ACCESS_HOST_READ_BIT,
		VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_HOST_BIT,bytes);
	const auto recorded=Clock::now();
	f.finish();
	const auto completed=Clock::now();
	uint64_t ts[2]{};
	check(vkGetQueryPoolResults(f.device,f.queries,0,2,sizeof(ts),ts,sizeof(uint64_t),
		VK_QUERY_RESULT_64_BIT|VK_QUERY_RESULT_WAIT_BIT));
	const uint64_t mask=f.timestamp_bits==64?UINT64_MAX:((uint64_t(1)<<f.timestamp_bits)-1);
	const double gpu=double((ts[1]-ts[0])&mask)*f.props.limits.timestampPeriod/1000.0;
	const auto end=Clock::now();
	for(uint32_t i=0;i<count+guard*2;++i){
		const uint32_t expected=i>=guard && i<guard+count?
			(source_word((i-guard)%1024)^f.source_mask):sentinel;
		require(f.mapped[i]==expected,"vector readback or guard mismatch");
		++exact;
	}
	return {us(start,end),us(start,recorded),us(recorded,completed),gpu};
}

int main(int argc,char** argv){
	require(argc==6 || argc==7,"usage: vector-oracle scalar.spv vector.spv paired.spv block baseline [--amd]");
	const int block=atoi(argv[4]);
	require(block>=0 && block<3,"block");
	const int baseline=atoi(argv[5]);
	require(baseline==0 || baseline==1,"baseline");
	Fixture f(argv[1],argc==7 && std::strcmp(argv[6],"--amd")==0);
	const auto pipeline=make_vector(f,argv[2]);
	const auto paired=make_vector(f,argv[3]);
	uint64_t exact=0;
	uint32_t passed=0;
	for(uint32_t groups:{255u,256u,257u,260u,264u,272u,273u,288u,511u,512u}){
		for(int j=0;j<3;++j){
			run_vector(f,pipeline,paired,groups,baseline,exact);
			run_vector(f,pipeline,paired,groups,2,exact);
		}
		std::vector<double> record,total,gpu;
		for(int j=0;j<24;++j){
			// Change the source between independent paired halves, never between A/B.
			if(j==12) f.mutate_source();
			Times a{},b{};
			if((j+block)%2){
				b=run_vector(f,pipeline,paired,groups,2,exact);
				a=run_vector(f,pipeline,paired,groups,baseline,exact);
			}else{
				a=run_vector(f,pipeline,paired,groups,baseline,exact);
				b=run_vector(f,pipeline,paired,groups,2,exact);
			}
			record.push_back((b.record/a.record-1)*100);
			total.push_back((b.total/a.total-1)*100);
			gpu.push_back(b.gpu-a.gpu);
			std::printf("DR48_VECTOR_PAIR block=%d groups=%u pair=%d record_us=%.6f,%.6f total_us=%.6f,%.6f gpu_us=%.6f,%.6f\n",
				block,groups,j,a.record,b.record,a.total,b.total,a.gpu,b.gpu);
		}
		const auto r=median(record),t=median(total),g=median(gpu);
		const bool pass=r<=0 && t<=0 && g<=0;
		passed+=pass;
		std::printf("DR48_VECTOR_GATE block=%d groups=%u active=%d dispatch_groups=%u record_pct=%.6f total_pct=%.6f gpu_delta_us=%.6f strict=%s\n",
			block,groups,groups>=256,groups>=256?paired_dispatch_groups(groups):groups,r,t,g,pass?"PASS":"FAIL");
	}
	vkDestroyPipeline(f.device,pipeline,nullptr);
	vkDestroyPipeline(f.device,paired,nullptr);
	std::printf("DR48_VECTOR_EXACT block=%d words=%llu cases=10 passed=%u physical_amd=%s\n",
		block,(unsigned long long)exact,passed,f.props.vendorID==0x1002 && f.props.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU?"true":"false");
	return 0; // the caller retains all blocks and separately enforces strict gates
}
