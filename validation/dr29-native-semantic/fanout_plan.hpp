#pragma once
#include <array>
#include <cstdint>

namespace replication {
struct FanoutPlan {
	std::array<uint32_t,4> limits{};
	uint32_t commands=0;
	uint32_t regions=0;
};

// Minimum commands for a 32-region limit, then minimum total regions.
// First factor copies from source; following factors include the valid prefix.
constexpr FanoutPlan balanced_fanout(uint32_t periods){
	FanoutPlan plan{};
	if(!periods || periods>262143) return plan;
	uint64_t capacity=32;
	uint32_t n=1;
	while(capacity<periods){ capacity*=33; ++n; }
	plan.commands=n;
	if(n==1){ plan.limits[0]=plan.regions=periods; return plan; }
	auto product=[n](uint32_t sum){
		uint32_t base=sum/n, extra=sum%n;
		uint64_t value=1;
		for(uint32_t i=0;i<n;++i) value*=base+(i>=n-extra);
		return value;
	};
	uint32_t lo=2*n, hi=33*n-1;
	while(lo<hi){
		uint32_t mid=lo+(hi-lo)/2;
		if(product(mid)>=periods) hi=mid;
		else lo=mid+1;
	}
	const uint32_t base=lo/n, extra=lo%n;
	for(uint32_t i=0;i<n;++i){
		plan.limits[i]=base+(i>=n-extra)-(i!=0);
		plan.regions+=plan.limits[i];
	}
	return plan;
}
}
