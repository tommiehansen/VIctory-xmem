// isolated WARP experiment; independent Kyty-inspired work, no production changes
#define NOMINMAX
#include <windows.h>
#include <d3d12.h>
#include <dxgi1_4.h>
#include <d3dcompiler.h>
#include <wrl/client.h>
#include <algorithm>
#include <array>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
using Microsoft::WRL::ComPtr;

static void check(HRESULT hr){
	if(FAILED(hr)){ std::fprintf(stderr,"HRESULT %08lx\n",(unsigned long)hr); std::exit(1); }
}
static void require(bool ok,const char* msg){
	if(!ok){ std::fprintf(stderr,"%s\n",msg); std::exit(2); }
}
static ComPtr<ID3DBlob> compile(const char* src,const char* entry,const char* target){
	ComPtr<ID3DBlob> code,errors;
	auto hr=D3DCompile(src,strlen(src),nullptr,nullptr,nullptr,entry,target,D3DCOMPILE_OPTIMIZATION_LEVEL3,0,&code,&errors);
	if(errors) std::fprintf(stderr,"%s\n",(const char*)errors->GetBufferPointer());
	check(hr); return code;
}
static constexpr UINT width=64,height=64,n=130,cap=64;
using Clock=std::chrono::steady_clock;
static double micros(Clock::time_point start,Clock::time_point end){
	return std::chrono::duration<double,std::micro>(end-start).count();
}
struct Timing {
	double total,record,close_enqueue,wait,readback,gpu;
};
static const char* shader=R"(
struct Out { float4 pos:SV_Position; nointerpolation uint4 color:COLOR; };
Out vs(uint vertex_data:DATA0,uint instance_data:DATA1,uint v:SV_VertexID,uint local_instance:SV_InstanceID){
	uint i=instance_data;
	float2 corners[6]={float2(0,0),float2(1,0),float2(0,1),float2(0,1),float2(1,0),float2(1,1)};
	float2 p=float2(i%8,(i/8)%8)+corners[vertex_data%6];
	Out o; o.pos=float4(p.x/4-1,1-p.y/4,0,1);
	o.color=uint4(i+1,vertex_data/6+1,165+v/6,255-local_instance); return o;
}
uint4 ps(Out i):SV_Target { return i.color; }
)";
struct Fixture{
	ComPtr<ID3D12Device> dev;
	ComPtr<ID3D12CommandQueue> queue;
	ComPtr<ID3D12CommandAllocator> alloc;
	ComPtr<ID3D12GraphicsCommandList> list;
	ComPtr<ID3D12Fence> fence;
	ComPtr<ID3D12RootSignature> root;
	ComPtr<ID3D12PipelineState> pso;
	ComPtr<ID3D12DescriptorHeap> rtv;
	ComPtr<ID3D12Resource> target,readback,args[2],indices,predicate,vertices,instances;
	ComPtr<ID3D12CommandSignature> sig[2];
	ComPtr<ID3D12QueryHeap> stamps;
	ComPtr<ID3D12Resource> stamp_readback;
	UINT64 frequency=0;
	HANDLE event=nullptr;
	UINT64 serial=0;
	D3D12_PLACED_SUBRESOURCE_FOOTPRINT footprint{};
	UINT64 bytes=0;
	ComPtr<ID3D12Resource> buffer(UINT64 size,D3D12_HEAP_TYPE type,D3D12_RESOURCE_STATES state){
		D3D12_HEAP_PROPERTIES heap{}; heap.Type=type; heap.CreationNodeMask=heap.VisibleNodeMask=1;
		D3D12_RESOURCE_DESC d{}; d.Dimension=D3D12_RESOURCE_DIMENSION_BUFFER; d.Width=size; d.Height=1; d.DepthOrArraySize=1; d.MipLevels=1; d.SampleDesc.Count=1; d.Layout=D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
		ComPtr<ID3D12Resource> r; check(dev->CreateCommittedResource(&heap,D3D12_HEAP_FLAG_NONE,&d,state,nullptr,IID_PPV_ARGS(&r))); return r;
	}
	ComPtr<ID3D12Resource> upload(const void* data,UINT64 size){
		auto r=buffer(size,D3D12_HEAP_TYPE_UPLOAD,D3D12_RESOURCE_STATE_GENERIC_READ);
		void* p=nullptr; D3D12_RANGE empty{0,0}; check(r->Map(0,&empty,&p)); memcpy(p,data,size); r->Unmap(0,nullptr); return r;
	}
	std::array<double,2> submit(){
		auto start=Clock::now();
		check(list->Close()); ID3D12CommandList* lists[]={list.Get()}; queue->ExecuteCommandLists(1,lists);
		check(queue->Signal(fence.Get(),++serial)); check(fence->SetEventOnCompletion(serial,event));
		auto enqueued=Clock::now();
		require(WaitForSingleObject(event,60000)==WAIT_OBJECT_0,"fence timeout"); check(dev->GetDeviceRemovedReason());
		return {micros(start,enqueued),micros(enqueued,Clock::now())};
	}
	void transition(ID3D12Resource* resource,D3D12_RESOURCE_STATES before,D3D12_RESOURCE_STATES after){
		D3D12_RESOURCE_BARRIER b{}; b.Type=D3D12_RESOURCE_BARRIER_TYPE_TRANSITION; b.Transition.pResource=resource; b.Transition.Subresource=D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES; b.Transition.StateBefore=before; b.Transition.StateAfter=after; list->ResourceBarrier(1,&b);
	}
	Fixture(){
		ComPtr<IDXGIFactory4> factory; check(CreateDXGIFactory1(IID_PPV_ARGS(&factory)));
		ComPtr<IDXGIAdapter> warp; check(factory->EnumWarpAdapter(IID_PPV_ARGS(&warp)));
		check(D3D12CreateDevice(warp.Get(),D3D_FEATURE_LEVEL_11_0,IID_PPV_ARGS(&dev)));
		D3D12_COMMAND_QUEUE_DESC q{}; q.Type=D3D12_COMMAND_LIST_TYPE_DIRECT; check(dev->CreateCommandQueue(&q,IID_PPV_ARGS(&queue)));
		check(dev->CreateCommandAllocator(q.Type,IID_PPV_ARGS(&alloc)));
		check(dev->CreateCommandList(0,q.Type,alloc.Get(),nullptr,IID_PPV_ARGS(&list)));
		check(dev->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&fence)));
		event=CreateEventW(nullptr,FALSE,FALSE,nullptr); require(event!=nullptr,"event");
		D3D12_ROOT_SIGNATURE_DESC rd{}; rd.Flags=D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT;
		ComPtr<ID3DBlob> blob,errors; check(D3D12SerializeRootSignature(&rd,D3D_ROOT_SIGNATURE_VERSION_1,&blob,&errors));
		check(dev->CreateRootSignature(0,blob->GetBufferPointer(),blob->GetBufferSize(),IID_PPV_ARGS(&root)));
		auto vs=compile(shader,"vs","vs_5_0"),ps=compile(shader,"ps","ps_5_0");
		D3D12_GRAPHICS_PIPELINE_STATE_DESC p{}; p.pRootSignature=root.Get(); p.VS={vs->GetBufferPointer(),vs->GetBufferSize()}; p.PS={ps->GetBufferPointer(),ps->GetBufferSize()};
		p.BlendState.RenderTarget[0].SrcBlend=D3D12_BLEND_ONE; p.BlendState.RenderTarget[0].DestBlend=D3D12_BLEND_ZERO;
		p.BlendState.RenderTarget[0].BlendOp=D3D12_BLEND_OP_ADD; p.BlendState.RenderTarget[0].SrcBlendAlpha=D3D12_BLEND_ONE; p.BlendState.RenderTarget[0].DestBlendAlpha=D3D12_BLEND_ZERO; p.BlendState.RenderTarget[0].BlendOpAlpha=D3D12_BLEND_OP_ADD; p.BlendState.RenderTarget[0].LogicOp=D3D12_LOGIC_OP_NOOP; p.BlendState.RenderTarget[0].RenderTargetWriteMask=D3D12_COLOR_WRITE_ENABLE_ALL;
		p.SampleMask=UINT_MAX; p.RasterizerState.FillMode=D3D12_FILL_MODE_SOLID; p.RasterizerState.CullMode=D3D12_CULL_MODE_NONE; p.RasterizerState.DepthClipEnable=TRUE;
		p.DepthStencilState.DepthWriteMask=D3D12_DEPTH_WRITE_MASK_ZERO; p.DepthStencilState.DepthFunc=D3D12_COMPARISON_FUNC_ALWAYS;
		p.DepthStencilState.FrontFace={D3D12_STENCIL_OP_KEEP,D3D12_STENCIL_OP_KEEP,D3D12_STENCIL_OP_KEEP,D3D12_COMPARISON_FUNC_ALWAYS}; p.DepthStencilState.BackFace=p.DepthStencilState.FrontFace;
		D3D12_INPUT_ELEMENT_DESC layout[]={{"DATA",0,DXGI_FORMAT_R32_UINT,0,0,D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,0},{"DATA",1,DXGI_FORMAT_R32_UINT,1,0,D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA,1}};
		p.InputLayout={layout,2}; p.PrimitiveTopologyType=D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE; p.NumRenderTargets=1; p.RTVFormats[0]=DXGI_FORMAT_R8G8B8A8_UINT; p.SampleDesc.Count=1;
		check(dev->CreateGraphicsPipelineState(&p,IID_PPV_ARGS(&pso)));
		D3D12_DESCRIPTOR_HEAP_DESC hd{}; hd.Type=D3D12_DESCRIPTOR_HEAP_TYPE_RTV; hd.NumDescriptors=1; check(dev->CreateDescriptorHeap(&hd,IID_PPV_ARGS(&rtv)));
		D3D12_HEAP_PROPERTIES heap{}; heap.Type=D3D12_HEAP_TYPE_DEFAULT; heap.CreationNodeMask=heap.VisibleNodeMask=1;
		D3D12_RESOURCE_DESC t{}; t.Dimension=D3D12_RESOURCE_DIMENSION_TEXTURE2D; t.Width=width; t.Height=height; t.DepthOrArraySize=1; t.MipLevels=1; t.Format=p.RTVFormats[0]; t.SampleDesc.Count=1; t.Flags=D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
		check(dev->CreateCommittedResource(&heap,D3D12_HEAP_FLAG_NONE,&t,D3D12_RESOURCE_STATE_RENDER_TARGET,nullptr,IID_PPV_ARGS(&target)));
		dev->CreateRenderTargetView(target.Get(),nullptr,rtv->GetCPUDescriptorHandleForHeapStart());
		dev->GetCopyableFootprints(&t,0,1,0,&footprint,nullptr,nullptr,&bytes);
		readback=buffer(bytes,D3D12_HEAP_TYPE_READBACK,D3D12_RESOURCE_STATE_COPY_DEST);
		D3D12_QUERY_HEAP_DESC qh{}; qh.Type=D3D12_QUERY_HEAP_TYPE_TIMESTAMP; qh.Count=2;
		if(SUCCEEDED(queue->GetTimestampFrequency(&frequency)) && frequency && SUCCEEDED(dev->CreateQueryHeap(&qh,IID_PPV_ARGS(&stamps)))){
			stamp_readback=buffer(16,D3D12_HEAP_TYPE_READBACK,D3D12_RESOURCE_STATE_COPY_DEST);
		}else{ frequency=0; stamps.Reset(); }
		std::printf("DR28_TIMESTAMP_FREQUENCY %llu\n",(unsigned long long)frequency);
		std::array<D3D12_DRAW_ARGUMENTS,n> draws{};
		std::array<D3D12_DRAW_INDEXED_ARGUMENTS,n> indexed{};
		for(UINT i=0;i<n;++i){ draws[i]={6,1,6*(i%4),i}; indexed[i]={6,1,6*(i%2),INT(6*(i%4)),i}; }
		args[0]=upload(draws.data(),sizeof(draws)); args[1]=upload(indexed.data(),sizeof(indexed));
		std::array<uint32_t,30> vertex_data{}; for(UINT i=0;i<vertex_data.size();++i) vertex_data[i]=i;
		std::array<uint32_t,n> instance_data{}; for(UINT i=0;i<n;++i) instance_data[i]=i;
		vertices=upload(vertex_data.data(),sizeof(vertex_data)); instances=upload(instance_data.data(),sizeof(instance_data));
		uint16_t ix[12]={0,1,2,3,4,5,6,7,8,9,10,11}; indices=upload(ix,sizeof(ix));
		UINT64 zero=0; auto init=upload(&zero,sizeof(zero)); predicate=buffer(sizeof(zero),D3D12_HEAP_TYPE_DEFAULT,D3D12_RESOURCE_STATE_COPY_DEST);
		list->CopyBufferRegion(predicate.Get(),0,init.Get(),0,sizeof(zero)); transition(predicate.Get(),D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_PREDICATION); submit();
		for(UINT i=0;i<2;++i){
			D3D12_INDIRECT_ARGUMENT_DESC a{}; a.Type=i?D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED:D3D12_INDIRECT_ARGUMENT_TYPE_DRAW;
			D3D12_COMMAND_SIGNATURE_DESC s{}; s.ByteStride=i?sizeof(D3D12_DRAW_INDEXED_ARGUMENTS):sizeof(D3D12_DRAW_ARGUMENTS); s.NumArgumentDescs=1; s.pArgumentDescs=&a;
			check(dev->CreateCommandSignature(&s,nullptr,IID_PPV_ARGS(&sig[i])));
		}
	}
	~Fixture(){ if(event) CloseHandle(event); }
	Timing run(bool indexed,bool predicated,UINT batch_cap){
		require(batch_cap>=1 && batch_cap<=cap,"invalid cap"); const bool batched=batch_cap>1;
		const auto start=Clock::now();
		check(alloc->Reset()); check(list->Reset(alloc.Get(),pso.Get()));
		list->SetGraphicsRootSignature(root.Get()); list->IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
		D3D12_VIEWPORT vp{0,0,float(width),float(height),0,1}; D3D12_RECT rect{0,0,LONG(width),LONG(height)};
		list->RSSetViewports(1,&vp); list->RSSetScissorRects(1,&rect);
		auto handle=rtv->GetCPUDescriptorHandleForHeapStart(); list->OMSetRenderTargets(1,&handle,FALSE,nullptr);
		float black[4]={0,0,0,0}; list->ClearRenderTargetView(handle,black,0,nullptr);
		D3D12_VERTEX_BUFFER_VIEW views[]={{vertices->GetGPUVirtualAddress(),120,4},{instances->GetGPUVirtualAddress(),n*4,4}}; list->IASetVertexBuffers(0,2,views);
		if(indexed){ D3D12_INDEX_BUFFER_VIEW view{indices->GetGPUVirtualAddress(),24,DXGI_FORMAT_R16_UINT}; list->IASetIndexBuffer(&view); }
		UINT stride=indexed?sizeof(D3D12_DRAW_INDEXED_ARGUMENTS):sizeof(D3D12_DRAW_ARGUMENTS),calls=0;
		auto emit=[&](UINT first,UINT end){
			while(first<end){ UINT count=std::min(batch_cap,end-first);
				// only contiguous same-state records from this immutable argument buffer
				require(UINT64(first+count)*stride<=args[indexed]->GetDesc().Width,"argument bounds");
				list->ExecuteIndirect(sig[indexed].Get(),count,args[indexed].Get(),UINT64(first)*stride,nullptr,0);
				++calls; first+=count;
			}
		};
		if(stamps) list->EndQuery(stamps.Get(),D3D12_QUERY_TYPE_TIMESTAMP,0);
		if(predicated){ emit(0,98); list->SetPredication(predicate.Get(),0,D3D12_PREDICATION_OP_EQUAL_ZERO); emit(98,n); list->SetPredication(nullptr,0,D3D12_PREDICATION_OP_EQUAL_ZERO); }
		else emit(0,n);
		auto blocks=[&](UINT size){ return (size+batch_cap-1)/batch_cap; };
		require(calls==(predicated?blocks(98)+blocks(n-98):blocks(n)),"actual call count");
		if(stamps){ list->EndQuery(stamps.Get(),D3D12_QUERY_TYPE_TIMESTAMP,1); list->ResolveQueryData(stamps.Get(),D3D12_QUERY_TYPE_TIMESTAMP,0,2,stamp_readback.Get(),0); }
		transition(target.Get(),D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_COPY_SOURCE);
		D3D12_TEXTURE_COPY_LOCATION dst{},src{}; dst.pResource=readback.Get(); dst.Type=D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT; dst.PlacedFootprint=footprint; src.pResource=target.Get(); src.Type=D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX;
		list->CopyTextureRegion(&dst,0,0,0,&src,nullptr);
		transition(target.Get(),D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_RENDER_TARGET);
		const auto recorded=Clock::now(); auto submission=submit(); const auto completed=Clock::now();
		void* data=nullptr; D3D12_RANGE range{0,SIZE_T(bytes)}; check(readback->Map(0,&range,&data));
		std::array<uint8_t,width*height*4> pixels{};
		for(UINT y=0;y<height;++y) memcpy(pixels.data()+y*width*4,static_cast<uint8_t*>(data)+footprint.Offset+y*footprint.Footprint.RowPitch,width*4);
		D3D12_RANGE empty{0,0}; readback->Unmap(0,&empty);
		double gpu=-1;
		if(stamps){ void* stamp_data=nullptr; D3D12_RANGE stamp_range{0,16}; check(stamp_readback->Map(0,&stamp_range,&stamp_data));
			UINT64 ticks[2]; memcpy(ticks,stamp_data,sizeof(ticks)); stamp_readback->Unmap(0,&empty);
			require(ticks[1]>=ticks[0],"timestamp order"); gpu=double(ticks[1]-ticks[0])*1e6/double(frequency);
		}
		const auto finished=Clock::now();
		Timing timing{micros(start,finished),micros(start,recorded),submission[0],submission[1],micros(completed,finished),gpu};
		// independent pixel oracle: last unpredicated instance wins each tile
		const UINT visible=predicated?98:n;
		for(UINT y=0;y<height;++y) for(UINT x=0;x<width;++x){
			UINT i=(y/8)*8+x/8; while(i+64<visible)i+=64;
			UINT group=i%4+(indexed?i%2:0);
			const uint8_t expected[4]={uint8_t(i+1),uint8_t(group+1),uint8_t(165+(indexed?i%2:0)),255};
			if(memcmp(pixels.data()+(y*width+x)*4,expected,4)!=0){
				std::fprintf(stderr,"pixel mismatch indexed=%d predicated=%d batched=%d x=%u y=%u instance=%u got=%u,%u,%u,%u\n",indexed,predicated,batched,x,y,i,pixels[(y*width+x)*4],pixels[(y*width+x)*4+1],pixels[(y*width+x)*4+2],pixels[(y*width+x)*4+3]); std::exit(3);
			}
		}
		return timing;
	}
};
static double median(std::vector<double> data){
	std::sort(data.begin(),data.end()); return (data[data.size()/2-1]+data[data.size()/2])/2;
}
int main(int argc,char** argv){
	int block=argc>1?std::atoi(argv[1]):0; require(block>=0 && block<3,"block");
	Fixture f;
	for(int ci=0;ci<4;++ci){
		int id=(ci+block)%4, indexed=id/2,predicated=id%2;
		for(int j=0;j<4;++j){ f.run(indexed,predicated,1); f.run(indexed,predicated,16); f.run(indexed,predicated,64); }
		// separate AA, medium batch and large batch; rotate order across independent runner blocks
		for(int vi=0;vi<3;++vi){
			UINT caps[3]={1,16,64}; UINT batch=caps[(vi+block+ci)%3];
			std::vector<double> total,record,close_enqueue,wait,readback,gpu;
			for(int j=0;j<24;++j){
				Timing a{},b{};
				if((j+block)%2){ b=f.run(indexed,predicated,batch); a=f.run(indexed,predicated,1); }
				else{ a=f.run(indexed,predicated,1); b=f.run(indexed,predicated,batch); }
				total.push_back((b.total/a.total-1)*100); record.push_back(b.record-a.record);
				close_enqueue.push_back(b.close_enqueue-a.close_enqueue); wait.push_back(b.wait-a.wait);
				readback.push_back(b.readback-a.readback); gpu.push_back(a.gpu>=0 && b.gpu>=0?b.gpu-a.gpu:-1);
				std::printf("DR28_CAUSAL_PAIR block=%d case=%d cap=%u pair=%d total_us=%.3f,%.3f record_us=%.3f,%.3f close_enqueue_us=%.3f,%.3f wait_us=%.3f,%.3f readback_us=%.3f,%.3f gpu_us=%.3f,%.3f\n",block,id,batch,j,a.total,b.total,a.record,b.record,a.close_enqueue,b.close_enqueue,a.wait,b.wait,a.readback,b.readback,a.gpu,b.gpu);
			}
			std::printf("DR28_CAUSAL_EXACT block=%d case=%d cap=%u checks=%u median_total_pct=%.6f median_record_delta_us=%.3f median_close_enqueue_delta_us=%.3f median_wait_delta_us=%.3f median_readback_delta_us=%.3f median_gpu_delta_us=%.3f\n",block,id,batch,width*height*48,median(total),median(record),median(close_enqueue),median(wait),median(readback),median(gpu));
		}
	}
	std::printf("DR28_CAUSAL_DIAGNOSTIC_ONLY PASS no_qualification=true\n");
	return 0;
}
