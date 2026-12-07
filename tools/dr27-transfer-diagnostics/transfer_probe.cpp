#include <windows.h>
#include <d3d12.h>
#include <dxgi1_6.h>
#include <wrl/client.h>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdexcept>
#include <string>
using Microsoft::WRL::ComPtr;
using clock_type = std::chrono::steady_clock;

static void check(HRESULT hr) {
    if (FAILED(hr)) { std::fprintf(stderr, "HRESULT 0x%08lx\n", (unsigned long)hr); throw std::runtime_error("D3D12 failure"); }
}
static uint64_t ns(clock_type::time_point start) {
    return std::chrono::duration_cast<std::chrono::nanoseconds>(clock_type::now()-start).count();
}
struct Queue {
    ComPtr<ID3D12CommandQueue> queue;
    ComPtr<ID3D12Fence> fence;
    D3D12_COMMAND_LIST_TYPE type;
    uint64_t value=0, frequency=0;
    bool timestamps=false;
    Queue(ID3D12Device* device, D3D12_COMMAND_LIST_TYPE kind, bool allow_timestamp):type(kind) {
        D3D12_COMMAND_QUEUE_DESC desc{}; desc.Type=type;
        check(device->CreateCommandQueue(&desc,IID_PPV_ARGS(&queue)));
        check(device->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&fence)));
        timestamps=allow_timestamp && SUCCEEDED(queue->GetTimestampFrequency(&frequency)) && frequency;
    }
    uint64_t signal() { check(queue->Signal(fence.Get(),++value)); return value; }
    void finish(uint64_t target) {
        auto event=CreateEventW(nullptr,FALSE,FALSE,nullptr);
        if (!event) throw std::runtime_error("CreateEvent failed");
        auto hr=fence->SetEventOnCompletion(target,event);
        auto result=SUCCEEDED(hr)?WaitForSingleObject(event,30000):WAIT_FAILED;
        CloseHandle(event);
        check(hr);
        if (result!=WAIT_OBJECT_0 || fence->GetCompletedValue()==UINT64_MAX || fence->GetCompletedValue()<target)
            throw std::runtime_error("fence not completed");
    }
};
static ComPtr<ID3D12Resource> buffer(ID3D12Device* d,uint64_t size,D3D12_HEAP_TYPE heap,D3D12_RESOURCE_STATES state) {
    D3D12_HEAP_PROPERTIES h{}; h.Type=heap; h.CreationNodeMask=h.VisibleNodeMask=1;
    D3D12_RESOURCE_DESC desc{}; desc.Dimension=D3D12_RESOURCE_DIMENSION_BUFFER;
    desc.Width=size; desc.Height=1; desc.DepthOrArraySize=1; desc.MipLevels=1;
    desc.SampleDesc.Count=1; desc.Layout=D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
    ComPtr<ID3D12Resource> r; check(d->CreateCommittedResource(&h,D3D12_HEAP_FLAG_NONE,&desc,state,nullptr,IID_PPV_ARGS(&r))); return r;
}
struct List {
    ComPtr<ID3D12CommandAllocator> allocator;
    ComPtr<ID3D12GraphicsCommandList> list;
    List(ID3D12Device* d, Queue& q) {
        check(d->CreateCommandAllocator(q.type,IID_PPV_ARGS(&allocator)));
        check(d->CreateCommandList(0,q.type,allocator.Get(),nullptr,IID_PPV_ARGS(&list)));
    }
    void submit(Queue& q) {
        check(list->Close()); ID3D12CommandList* ptr=list.Get(); q.queue->ExecuteCommandLists(1,&ptr);
    }
};
struct Timestamps {
    Queue& q; ComPtr<ID3D12QueryHeap> heap; ComPtr<ID3D12Resource> data;
    Timestamps(ID3D12Device* d,Queue& queue,unsigned count):q(queue) {
        if (!q.timestamps) return;
        D3D12_QUERY_HEAP_DESC desc{}; desc.Count=count; desc.Type=q.type==D3D12_COMMAND_LIST_TYPE_COPY?
            D3D12_QUERY_HEAP_TYPE_COPY_QUEUE_TIMESTAMP:D3D12_QUERY_HEAP_TYPE_TIMESTAMP;
        check(d->CreateQueryHeap(&desc,IID_PPV_ARGS(&heap)));
        data=buffer(d,8ull*count,D3D12_HEAP_TYPE_READBACK,D3D12_RESOURCE_STATE_COPY_DEST);
    }
    void mark(List& l,unsigned i) { if(heap) l.list->EndQuery(heap.Get(),D3D12_QUERY_TYPE_TIMESTAMP,i); }
    void resolve(List& l,unsigned count) { if(heap) l.list->ResolveQueryData(heap.Get(),D3D12_QUERY_TYPE_TIMESTAMP,0,count,data.Get(),0); }
    std::string interval(unsigned a,unsigned b) {
        if(!heap) return "null";
        D3D12_RANGE range{0,(b+1)*8ull}; void* ptr=nullptr; check(data->Map(0,&range,&ptr));
        auto values=static_cast<uint64_t*>(ptr); auto first=values[a],last=values[b];
        D3D12_RANGE none{0,0}; data->Unmap(0,&none);
        if(last<first) throw std::runtime_error("timestamp wrap or order violation");
        return std::to_string((uint64_t)((long double)(last-first)*1000000000.0L/q.frequency));
    }
};
static void sample(ID3D12Device* d,Queue& direct,Queue& route,bool upload,uint64_t bytes,int pair) {
    auto src=buffer(d,bytes,D3D12_HEAP_TYPE_UPLOAD,D3D12_RESOURCE_STATE_GENERIC_READ);
    auto local=buffer(d,bytes,D3D12_HEAP_TYPE_DEFAULT,D3D12_RESOURCE_STATE_COMMON);
    auto dst=buffer(d,bytes,D3D12_HEAP_TYPE_READBACK,D3D12_RESOURCE_STATE_COPY_DEST);
    void* ptr=nullptr; D3D12_RANGE none{0,0}; check(src->Map(0,&none,&ptr));
    auto pattern=[pair](uint64_t i){return (unsigned char)((i*131u+(i>>8)+pair*17u)&255u);};
    for(uint64_t i=0;i<bytes;i++) static_cast<unsigned char*>(ptr)[i]=pattern(i);
    D3D12_RANGE written{0,(SIZE_T)bytes}; src->Unmap(0,&written);
    if(!upload) {
        List init(d,direct); init.list->CopyBufferRegion(local.Get(),0,src.Get(),0,bytes);
        init.submit(direct); direct.finish(direct.signal());
    }
    Timestamps copy_ts(d,route,2), dependency(d,direct,3);
    List copy(d,route), marker(d,direct), consumer(d,direct);
    copy_ts.mark(copy,0);
    if(upload) copy.list->CopyBufferRegion(local.Get(),0,src.Get(),0,bytes);
    else copy.list->CopyBufferRegion(dst.Get(),0,local.Get(),0,bytes);
    copy_ts.mark(copy,1); copy_ts.resolve(copy,2);
    if(upload) {
        dependency.mark(marker,0); dependency.mark(consumer,1);
        consumer.list->CopyBufferRegion(dst.Get(),0,local.Get(),0,bytes);
        dependency.mark(consumer,2); dependency.resolve(consumer,3);
    }
    auto start=clock_type::now();
    if(upload) marker.submit(direct);
    copy.submit(route); auto produced=route.signal();
    auto submitted=ns(start);
    if(upload) {
        check(direct.queue->Wait(route.fence.Get(),produced));
        consumer.submit(direct);
    }
    auto done=upload?direct.signal():produced;
    auto wait_start=clock_type::now();
    (upload?direct:route).finish(done);
    auto wait_ns=ns(wait_start), total=ns(start);
    check(d->GetDeviceRemovedReason());
    D3D12_RANGE read{0,(SIZE_T)bytes}; check(dst->Map(0,&read,&ptr));
    for(uint64_t i=0;i<bytes;i++) if(static_cast<unsigned char*>(ptr)[i]!=pattern(i)) throw std::runtime_error("copy mismatch");
    dst->Unmap(0,&none);
    auto gpu=copy_ts.interval(0,1);
    auto dep=upload?dependency.interval(0,1):"null";
    auto consume=upload?dependency.interval(1,2):"null";
    std::printf("{\"direction\":\"%s\",\"route\":\"%s\",\"bytes\":%llu,\"jobs\":1,\"pair\":%d,\"copy_gpu_ns\":%s,\"dependency_interval_ns\":%s,\"consumer_gpu_ns\":%s,\"submit_ns\":%llu,\"cpu_fence_wait_ns\":%llu,\"total_ns\":%llu,\"exact\":true}\n",
        upload?"upload":"readback",route.type==D3D12_COMMAND_LIST_TYPE_COPY?"copy":"direct",
        (unsigned long long)bytes,pair,gpu.c_str(),dep.c_str(),consume.c_str(),
        (unsigned long long)submitted,(unsigned long long)wait_ns,(unsigned long long)total);
}
int main(int argc,char** argv) {
    try {
        bool warp=argc==2 && std::strcmp(argv[1],"--warp")==0;
        if(argc>1&&!warp) throw std::runtime_error("usage: transfer_probe [--warp]");
        ComPtr<IDXGIFactory4> factory; check(CreateDXGIFactory1(IID_PPV_ARGS(&factory)));
        ComPtr<IDXGIAdapter1> adapter;
        if(warp) check(factory->EnumWarpAdapter(IID_PPV_ARGS(&adapter)));
        else {
            for(UINT i=0;factory->EnumAdapters1(i,&adapter)==S_OK;i++) {
                DXGI_ADAPTER_DESC1 desc{}; check(adapter->GetDesc1(&desc));
                if(!(desc.Flags&DXGI_ADAPTER_FLAG_SOFTWARE)&&desc.VendorId==0x1002) break;
                adapter.Reset();
            }
            if(!adapter) throw std::runtime_error("no AMD hardware adapter");
        }
        DXGI_ADAPTER_DESC1 desc{}; check(adapter->GetDesc1(&desc));
        ComPtr<ID3D12Device> device; check(D3D12CreateDevice(adapter.Get(),D3D_FEATURE_LEVEL_11_0,IID_PPV_ARGS(&device)));
        D3D12_FEATURE_DATA_D3D12_OPTIONS3 options{};
        bool copy_timestamps=SUCCEEDED(device->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS3,&options,sizeof(options)))&&options.CopyQueueTimestampQueriesSupported;
        Queue direct(device.Get(),D3D12_COMMAND_LIST_TYPE_DIRECT,true),copy(device.Get(),D3D12_COMMAND_LIST_TYPE_COPY,copy_timestamps);
        std::printf("{\"vendor\":%u,\"device\":%u,\"warp\":%s,\"copy_timestamp_supported\":%s,\"copy_frequency\":%llu,\"direct_frequency\":%llu}\n",
            desc.VendorId,desc.DeviceId,warp?"true":"false",copy.timestamps?"true":"false",
            (unsigned long long)copy.frequency,(unsigned long long)direct.frequency);
        for(bool upload:{false,true}) for(uint64_t bytes:{4096ull,4194304ull}) {
            sample(device.Get(),direct,direct,upload,bytes,-1);
            sample(device.Get(),direct,copy,upload,bytes,-1);
            for(int pair=0;pair<16;pair++) {
                sample(device.Get(),direct,pair%2?copy:direct,upload,bytes,pair);
                sample(device.Get(),direct,pair%2?direct:copy,upload,bytes,pair);
            }
        }
        return 0;
    } catch(const std::exception& e) {std::fprintf(stderr,"%s\n",e.what());return 1;}
}
