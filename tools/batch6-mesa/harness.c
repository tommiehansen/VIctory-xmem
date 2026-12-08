#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include "util/rb_tree.h"
#ifndef MIN2
#define MIN2(a,b) ((a)<(b)?(a):(b))
#define MAX2(a,b) ((a)>(b)?(a):(b))
#endif
#ifndef p_atomic_set
#define p_atomic_set(p,v) __atomic_store_n((p),(v),__ATOMIC_SEQ_CST)
#endif
#define CHECK(c) do{if(!(c)){fprintf(stderr,"oracle failed %d %s\n",__LINE__,#c);abort();}}while(0)
static uint64_t now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return (uint64_t)t.tv_sec*1000000000+t.tv_nsec;}
static uint32_t rng(uint32_t *x){*x^=*x<<13;*x^=*x>>17;*x^=*x<<5;return *x;}
static uint64_t hash(uint64_t h,uint64_t v){return (h^v)*1099511628211ull;}
static uint64_t mapped[16384],lookups,writes,sorts;static bool reject;
struct radv_amdgpu_winsys { int unused; };
struct radv_amdgpu_winsys_bo { uint64_t um_shown,um_shown_longest; struct rb_tree um_shown_by_offset; bool um_paged; unsigned id; };
#include "extracted.inc"
#if PR==217
static uint64_t one(unsigned n,unsigned mode,unsigned seed,uint64_t *ns){
    struct radv_amdgpu_um um={0};
    struct radv_amdgpu_winsys_bo bo[2]={{.id=1},{.id=2,.um_paged=true}};
    memset(mapped,0,sizeof(mapped));reject=false;
    for(unsigned p=0;p<n;p++){
        struct radv_amdgpu_um_alias *a=calloc(1,sizeof(*a));CHECK(a);
        unsigned id=(mode==1&&p%7==0)||(mode>=2&&(rng(&seed)%4==0));
        a->start=(uint64_t)p*4096;a->size=4096;a->bo_offset=(uint64_t)p*4096;a->bo=&bo[id];
        radv_amdgpu_um_shown_link(&um,a);mapped[p]=((uint64_t)bo[id].id<<48)|a->bo_offset;
    }
    if(mode==2){radv_amdgpu_um_shown_drop(&um,3*4096,17*4096);for(unsigned p=3;p<17;p++)mapped[p]=0;}
    reject=mode==3;lookups=writes=0;
    uint64_t begin=now();
    for(unsigned i=0;i<8;i++){
        unsigned a=mode>=2?rng(&seed)%(n/4):0;
        unsigned b=mode>=2?n-rng(&seed)%(n/4):n;
        radv_amdgpu_um_show(NULL,&um,(uint64_t)a*4096,(uint64_t)b*4096,&bo[0],(uint64_t)a*4096);
    }
    *ns+=now()-begin;
    uint64_t h=1469598103934665603ull,prev=0;
    uint64_t counts[2]={0};
    for(struct rb_node *node=rb_tree_first(&um.shown);node;node=rb_node_next(node)){
        struct radv_amdgpu_um_alias *a=(void*)node;
        CHECK(a->start>=prev&&a->size&&a->bo>=bo&&a->bo<=bo+1);
        prev=a->start+a->size;counts[a->bo-bo]++;
        for(uint64_t p=a->start;p<prev;p+=4096)CHECK(mapped[p/4096]==(((uint64_t)a->bo->id<<48)|(a->bo_offset+p-a->start)));
        h=hash(hash(hash(hash(h,a->start),a->size),a->bo_offset),a->bo->id);
    }
    for(unsigned i=0;i<2;i++){
        CHECK(counts[i]==bo[i].um_shown);
        unsigned count=0;uint64_t offset=0;
        for(struct rb_node *node=rb_tree_first(&bo[i].um_shown_by_offset);node;node=rb_node_next(node)){
            struct radv_amdgpu_um_alias *a=rb_node_data(struct radv_amdgpu_um_alias,node,by_offset);
            CHECK(a->bo==&bo[i]&&a->bo_offset>=offset);
            offset=a->bo_offset;count++;
        }
        CHECK(count==counts[i]);h=hash(h,count);
    }
    for(unsigned p=0;p<n;p++)h=hash(h,mapped[p]);
    h=hash(hash(h,um.counts[0]),um.counts[1]);
    if(mode==0){CHECK(writes==0);CHECK(um.counts[1]==8ull*n);}
    if(mode==1){for(unsigned p=0;p<n;p++)CHECK(mapped[p]==((1ull<<48)|(uint64_t)p*4096));}
    while(rb_tree_first(&um.shown))radv_amdgpu_um_shown_unlink(&um,(void*)rb_tree_first(&um.shown));
    CHECK(!bo[0].um_shown&&!bo[1].um_shown);
    return h;
}
#else
static uint64_t one(unsigned n,unsigned mode,unsigned seed,uint64_t *ns){
    struct radv_amdgpu_um um={0};
    bool expected[16384]={0},seen[16384]={0};
    uint64_t start[2048],end[2048];
    CHECK(n<=2048);
    for(unsigned i=0;i<n;i++){
        unsigned at=mode==0?i*4:mode==1?(n-i)*4:mode==2?(rng(&seed)%(n*4)):i*2;
        start[i]=at;end[i]=at+(mode==3?3:1);
        for(unsigned j=at;j<end[i];j++)expected[j]=true;
    }
    uint64_t begin=now();
    for(unsigned i=0;i<n;i++)CHECK(radv_amdgpu_um_dirty(&um,start[i],end[i]));
    unsigned count=merge_actual(&um,um.dirty_count,0);
    *ns+=now()-begin;
    uint64_t h=1469598103934665603ull;
    for(unsigned i=0;i<count;i++){
        CHECK(um.dirty[i].start<um.dirty[i].end);
        if(i)CHECK(um.dirty[i-1].end<um.dirty[i].start);
        for(unsigned j=um.dirty[i].start;j<um.dirty[i].end;j++){CHECK(!seen[j]);seen[j]=true;}
        h=hash(hash(h,um.dirty[i].start),um.dirty[i].end);
    }
    CHECK(!memcmp(expected,seen,sizeof(expected)));
    CHECK(merge_actual(&um,count,count)==count);
    free(um.dirty);return h;
}
#endif
int main(int argc,char **argv){
    CHECK(argc==4);
    unsigned block=atoi(argv[3]);
    for(unsigned n=256;n<=1024;n*=4)for(unsigned mode=0;mode<4;mode++){
        uint64_t ns=0,h=1469598103934665603ull;
        for(unsigned i=0;i<32;i++)h=hash(h,one(n,mode,0x71a60000u+block*127+i,&ns));
        printf("MESA_NEW pr=%s arm=%s block=%u n=%u mode=%u ns=%llu hash=%016llx exact\n",argv[1],argv[2],block,n,mode,(unsigned long long)ns,(unsigned long long)h);
    }
}
