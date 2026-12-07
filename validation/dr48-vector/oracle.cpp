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

static Times run_vector(Fixture& f,VkPipeline vector,uint32_t groups,bool requested,bool paired,uint64_t& exact){
	const bool active=requested && groups>=256 && groups<=512;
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
	vkCmdBindPipeline(f.cmd,VK_PIPELINE_BIND_POINT_COMPUTE,active?vector:f.pipeline[2]);
	vkCmdBindDescriptorSets(f.cmd,VK_PIPELINE_BIND_POINT_COMPUTE,f.layout,0,1,&f.set,0,nullptr);
	vkCmdPushConstants(f.cmd,f.layout,VK_SHADER_STAGE_COMPUTE_BIT,0,sizeof(p),&p);
	const uint32_t vectors=groups*16;
	const uint32_t threads=(vectors/512)*256+std::min(vectors%512,256u);
	vkCmdDispatch(f.cmd,active?(paired?(threads+63)/64:(groups+3)/4):groups,1,1);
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
	require(argc==5 || argc==6,"usage: vector-oracle scalar.spv single.spv paired.spv block [--amd]");
	const int block=atoi(argv[4]);
	require(block>=0 && block<3,"block");
	Fixture f(argv[1],argc==6 && std::strcmp(argv[5],"--amd")==0);
	const auto single=make_vector(f,argv[2]);
	const auto paired=make_vector(f,argv[3]);
	uint64_t exact=0;
	uint32_t passed=0;
	constexpr int orders[6][3]={{0,1,2},{0,2,1},{1,0,2},{1,2,0},{2,0,1},{2,1,0}};
	for(uint32_t groups:{255u,256u,257u,512u}){
		auto run=[&](int arm){return run_vector(f,arm==2?paired:single,groups,arm!=0,arm==2,exact);};
		for(int j=0;j<3;++j) for(int arm:orders[(j+block)%6]) run(arm);
		std::vector<double> record[2],total[2],gpu[2];
		for(int j=0;j<24;++j){
			if(j==12) f.mutate_source();
			Times result[3]{};
			for(int arm:orders[(j+block)%6]) result[arm]=run(arm);
			for(int base=0;base<2;++base){
				record[base].push_back((result[2].record/result[base].record-1)*100);
				total[base].push_back((result[2].total/result[base].total-1)*100);
				gpu[base].push_back(result[2].gpu-result[base].gpu);
			}
			std::printf("DR48_PAIRED_PAIR block=%d groups=%u pair=%d record_us=%.6f,%.6f,%.6f total_us=%.6f,%.6f,%.6f gpu_us=%.6f,%.6f,%.6f\n",
				block,groups,j,result[0].record,result[1].record,result[2].record,result[0].total,result[1].total,result[2].total,result[0].gpu,result[1].gpu,result[2].gpu);
		}
		for(int base=0;base<2;++base){
			const auto r=median(record[base]),t=median(total[base]),g=median(gpu[base]);
			const bool pass=r<=0 && t<=0 && g<=0;
			passed+=pass;
			std::printf("DR48_PAIRED_GATE block=%d groups=%u base=%s active=%d record_pct=%.6f total_pct=%.6f gpu_delta_us=%.6f strict=%s\n",
				block,groups,base==0?"scalar":"single",groups>=256,r,t,g,pass?"PASS":"FAIL");
		}
	}
	vkDestroyPipeline(f.device,paired,nullptr);
	vkDestroyPipeline(f.device,single,nullptr);
	std::printf("DR48_PAIRED_EXACT block=%d words=%llu cases=4 passed=%u physical_amd=%s\n",
		block,(unsigned long long)exact,passed,f.props.vendorID==0x1002 && f.props.deviceType!=VK_PHYSICAL_DEVICE_TYPE_CPU?"true":"false");
	return 0;
}
