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
	void submit(){
		check(list->Close()); ID3D12CommandList* lists[]={list.Get()}; queue->ExecuteCommandLists(1,lists);
		check(queue->Signal(fence.Get(),++serial)); check(fence->SetEventOnCompletion(serial,event));
		require(WaitForSingleObject(event,60000)==WAIT_OBJECT_0,"fence timeout"); check(dev->GetDeviceRemovedReason());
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
	double run(bool indexed,bool predicated,bool batched){
		using clock=std::chrono::steady_clock; const auto start=clock::now();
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
			while(first<end){ UINT count=batched?std::min(cap,end-first):1;
				// only contiguous same-state records from this immutable argument buffer
				require(UINT64(first+count)*stride<=args[indexed]->GetDesc().Width,"argument bounds");
				list->ExecuteIndirect(sig[indexed].Get(),count,args[indexed].Get(),UINT64(first)*stride,nullptr,0);
				++calls; first+=count;
			}
		};
		if(predicated){ emit(0,98); list->SetPredication(predicate.Get(),0,D3D12_PREDICATION_OP_EQUAL_ZERO); emit(98,n); list->SetPredication(nullptr,0,D3D12_PREDICATION_OP_EQUAL_ZERO); }
		else emit(0,n);
		require(calls==(batched?3:n),"actual call count");
		transition(target.Get(),D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_COPY_SOURCE);
		D3D12_TEXTURE_COPY_LOCATION dst{},src{}; dst.pResource=readback.Get(); dst.Type=D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT; dst.PlacedFootprint=footprint; src.pResource=target.Get(); src.Type=D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX;
		list->CopyTextureRegion(&dst,0,0,0,&src,nullptr);
		transition(target.Get(),D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_RENDER_TARGET); submit();
		void* data=nullptr; D3D12_RANGE range{0,SIZE_T(bytes)}; check(readback->Map(0,&range,&data));
		std::array<uint8_t,width*height*4> pixels{};
		for(UINT y=0;y<height;++y) memcpy(pixels.data()+y*width*4,static_cast<uint8_t*>(data)+footprint.Offset+y*footprint.Footprint.RowPitch,width*4);
		D3D12_RANGE empty{0,0}; readback->Unmap(0,&empty);
		const double elapsed=std::chrono::duration<double,std::micro>(clock::now()-start).count();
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
		return elapsed;
	}
};
int main(){
	Fixture f;
	bool timing_ok=true;
	for(int indexed=0;indexed<2;++indexed) for(int predicated=0;predicated<2;++predicated){
		for(int j=0;j<4;++j){ f.run(indexed,predicated,false); f.run(indexed,predicated,true); }
		std::vector<double> changes;
		for(int j=0;j<24;++j){
			double a,b;
			if(j%2){ b=f.run(indexed,predicated,true); a=f.run(indexed,predicated,false); }
			else{ a=f.run(indexed,predicated,false); b=f.run(indexed,predicated,true); }
			changes.push_back((b/a-1)*100);
			std::printf("DR28_PAIR indexed=%d predicated=%d pair=%d singleton_us=%.3f batch_us=%.3f\n",indexed,predicated,j,a,b);
		}
		std::sort(changes.begin(),changes.end()); double med=(changes[11]+changes[12])/2;
		timing_ok &= med<=0;
		std::printf("DR28_EXACT indexed=%d predicated=%d pixel_checks=%u calls=130->3 paired_median_pct=%.6f\n",indexed,predicated,width*height*56,med);
	}
	std::printf("DR28_TIMING_GATE %s\n",timing_ok?"PASS":"FAIL");
	return timing_ok?0:4;
}
