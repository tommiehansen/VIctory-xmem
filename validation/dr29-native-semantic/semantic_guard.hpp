#pragma once
#include <cstdint>
#include <vector>

// isolated proof contract; reference bytes must come from a separately validated artifact,
// never from the untrusted guest shader being inspected.
enum class NativeRoute { Original, Fill, Copy, Replicate };
struct ShaderProof {
	std::vector<uint32_t> verified_module;
	uint64_t translation_version;
	uint32_t specialization_mode;
	bool complete_effect_proof;
};
struct View {
	uint64_t allocation, generation, offset, size, allocation_size;
	bool raw_dword, gpu_owned, retained_until_fence, current_mapping;
};
struct Dispatch {
	uint64_t translation_version;
	uint32_t mode, count, period, groups_x, groups_y, groups_z, threads_x;
	bool exact_layout, no_predication, no_other_effects, no_pending_alias_or_producer;
	bool direct_dispatch, no_observer_boundary;
	View source, destination;
};
static bool valid_view(const View& v,uint64_t bytes){
	return v.allocation!=0 && v.generation!=0 && v.raw_dword && v.gpu_owned &&
		v.retained_until_fence && v.current_mapping && v.offset%4==0 &&
		bytes<=v.size && v.offset<=v.allocation_size && v.size<=v.allocation_size-v.offset;
}
static NativeRoute recognize(const ShaderProof& p,const std::vector<uint32_t>& guest,const Dispatch& d){
	if(!p.complete_effect_proof || p.verified_module.empty() || guest!=p.verified_module ||
		p.translation_version!=d.translation_version || p.specialization_mode!=d.mode ||
		d.mode>2 || !d.count || d.count>262143 || !d.period || d.period>262143 ||
		d.threads_x!=64 || d.groups_y!=1 || d.groups_z!=1 ||
		d.groups_x!=(uint64_t(d.count)+63)/64 || !d.exact_layout || !d.no_predication ||
		!d.no_other_effects || !d.no_pending_alias_or_producer || !d.direct_dispatch || !d.no_observer_boundary)
		return NativeRoute::Original;
	uint64_t bytes=uint64_t(d.count)*4;
	if(!valid_view(d.destination,bytes)) return NativeRoute::Original;
	if(d.mode==0) return NativeRoute::Fill;
	uint64_t source_bytes=uint64_t(d.mode==1?d.count:(d.count<d.period?d.count:d.period))*4;
	if(!valid_view(d.source,source_bytes)) return NativeRoute::Original;
	// allocation identity, not merely buffer handle identity; same allocation is conservatively rejected
	if(d.source.allocation==d.destination.allocation) return NativeRoute::Original;
	if(d.mode==1) return NativeRoute::Copy;
	// replication remains disallowed until strict GPU and full-path gates qualify a concrete method.
	return NativeRoute::Original;
}
