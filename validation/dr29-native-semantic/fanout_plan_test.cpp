#include "fanout_plan.hpp"
#include <algorithm>
#include <cassert>
#include <cstdio>
#include <cstdint>
int main(){
	uint64_t before_total=0, after_total=0, exact=0;
	for(uint32_t periods=1;periods<=262143;++periods){
		auto plan=replication::balanced_fanout(periods);
		uint32_t before=0, before_commands=0, written=0;
		while(written<periods){
			uint32_t prefix=written?written:1;
			uint32_t used=std::min(32u,(periods-written+prefix-1)/prefix);
			written=std::min(periods,written+used*prefix);
			before+=used; ++before_commands;
		}
		assert(plan.commands==before_commands);
		assert(plan.regions<=before);
		uint32_t actual=0;
		written=0;
		for(uint32_t i=0;i<plan.commands;++i){
			assert(written<periods);
			uint32_t prefix=written?written:1;
			uint32_t limit=plan.limits[i];
			assert(limit>0 && limit<=32);
			uint32_t used=std::min(limit,(periods-written+prefix-1)/prefix);
			written=std::min(periods,written+used*prefix);
			actual+=used;
		}
		assert(written==periods && actual==plan.regions);
		before_total+=before; after_total+=actual; ++exact;
		if(periods==5462) std::printf("16385/3: %u->%u regions, %u commands\n",before,actual,plan.commands);
	}
	assert(replication::balanced_fanout(0).commands==0);
	assert(replication::balanced_fanout(262144).commands==0);
	std::printf("DR43_FANOUT_PLAN_EXACT cases=%llu old_regions=%llu new_regions=%llu\n",(unsigned long long)exact,(unsigned long long)before_total,(unsigned long long)after_total);
}
