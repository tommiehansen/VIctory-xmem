RaytracingAccelerationStructure scene : register(t0);
RWByteAddressBuffer result : register(u0);

cbuffer Replay : register(b0) { uint instances; uint rays; };

[RootSignature("SRV(t0), UAV(u0), RootConstants(num32BitConstants=2,b0)")]
[numthreads(64,1,1)]
void main(uint3 tid : SV_DispatchThreadID) {
    if(tid.x>=rays) return;
    bool miss=tid.x>=instances;
    uint i=miss ? (tid.x-instances)*4 : tid.x;
    RayDesc ray;
    ray.Origin=float3(float(i)*4.0,miss ? 3.0 : 0.0,0);
    ray.Direction=float3(0,0,1);
    ray.TMin=0.1;
    ray.TMax=10.0;
    RayQuery<RAY_FLAG_FORCE_OPAQUE> q;
    q.TraceRayInline(scene,RAY_FLAG_NONE,0xff,ray);
    while(q.Proceed()) {}
    if(q.CommittedStatus()==COMMITTED_TRIANGLE_HIT) {
        result.Store3(tid.x*12,uint3(1,q.CommittedInstanceID(),asuint(q.CommittedRayT())));
    } else {
        result.Store3(tid.x*12,uint3(0,0xffffffffu,0));
    }
}
