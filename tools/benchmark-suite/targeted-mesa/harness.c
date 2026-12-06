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
struct radv_amdgpu_winsys { int unused; };
struct radv_amdgpu_winsys_bo { uint64_t um_shown; unsigned id; };
#include "extracted.inc"
#define CHECK(c) do {if(!(c)){fprintf(stderr,"oracle failed: %s:%d %s\n",__FILE__,__LINE__,#c);abort();}}while(0)
static uint64_t now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return (uint64_t)t.tv_sec*1000000000+t.tv_nsec;}
static uint32_t rng(uint32_t *x){*x^=*x<<13;*x^=*x>>17;*x^=*x<<5;return *x;}
static void insert(struct rb_tree *t,struct radv_amdgpu_winsys_bo *b,unsigned page,unsigned len,uint64_t off,bool shown){
    struct radv_amdgpu_um_alias *a=calloc(1,sizeof(*a));CHECK(a);
    a->start=(uint64_t)page*4096;a->size=(uint64_t)len*4096;a->bo=b;a->bo_offset=off;a->card=true;
    if(shown)b->um_shown++;
    rb_tree_insert(t,&a->node,radv_amdgpu_um_alias_cmp);
}
static void clear(struct rb_tree *t,bool shown){while(rb_tree_first(t)){struct radv_amdgpu_um_alias *a=(void*)rb_tree_first(t);if(shown)a->bo->um_shown--;rb_tree_remove(t,&a->node);free(a);}}
static void oracle(struct radv_amdgpu_um *u,unsigned pages,struct radv_amdgpu_winsys_bo *a,struct radv_amdgpu_winsys_bo *b){
    uint64_t seen[16384]={0},counts[3]={0},end=0;
    for(struct rb_node *node=rb_tree_first(&u->shown);node;node=rb_node_next(node)){
        struct radv_amdgpu_um_alias *v=(void*)node;CHECK(v->start>=end&&v->size);end=v->start+v->size;
        CHECK(end/4096<=pages);counts[v->bo->id]++;
        for(uint64_t p=v->start;p<end;p+=4096)seen[p/4096]=((uint64_t)v->bo->id<<48)|(v->bo_offset+p-v->start);
    }
    CHECK(a->um_shown==counts[a->id]&&b->um_shown==counts[b->id]);
    for(unsigned p=0;p<pages;p++){CHECK(mapped[p]==expected[p]);CHECK(seen[p]==expected[p]);}
}
static void init(struct radv_amdgpu_um *u,struct radv_amdgpu_winsys_bo *a,unsigned n){
    memset(mapped,0,sizeof(mapped));memset(expected,0,sizeof(expected));memset(touched,0,sizeof(touched));
    rb_tree_init(&u->shown);rb_tree_init(&u->aliases);u->keep=true;u->audit=true;
    for(unsigned p=0;p<n;p++){
        insert(&u->shown,a,p,1,(uint64_t)p*4096,true);
        mapped[p]=expected[p]=((uint64_t)a->id<<48)|((uint64_t)p*4096);
    }
}
int main(int argc,char **argv){
    CHECK(argc==4);
    unsigned pr=atoi(argv[1]);const char *arm=argv[2];unsigned block=atoi(argv[3]);
    const unsigned sizes[]={16,256,1024};
    const char *map_cases[]={"cached","sequential","random","partial_replace","invalidate"};
    const char *sort_cases[]={"ordered","reversed","random","overlap","partial"};
    for(unsigned si=0;si<3;si++)for(unsigned c=0;c<5;c++){
        unsigned n=sizes[si],reps=pr==217?64:32;uint64_t elapsed=0,ingest=0,flush=0,total_lookups=0,total_writes=0,total_pages=0,total_ranges=0,total_sort_calls=0,total_sort_ns=0;
        for(unsigned rep=0;rep<reps;rep++){
            struct radv_amdgpu_um u={0};struct radv_amdgpu_winsys ws={0};struct radv_amdgpu_winsys_bo a={.id=1},b={.id=2};
            unsigned pages=pr==222?2*n:n;
            init(&u,&a,pages);
            lookups=writes=copied_pages=emitted=sort_calls=sort_ns=0;
            uint32_t seed=0x9e3779b9u+rep;
            unsigned order[1024];for(unsigned i=0;i<n;i++)order[i]=i;
            if(c==2)for(unsigned i=n-1;i;i--){unsigned j=rng(&seed)%(i+1),tmp=order[i];order[i]=order[j];order[j]=tmp;}
            if(pr==217){
                uint64_t t=now();
                if(c==0)radv_amdgpu_um_show(&ws,&u,0,(uint64_t)n*4096,&a,0);
                if(c==1||c==2)for(unsigned i=0;i<n;i++){unsigned p=order[i];radv_amdgpu_um_show(&ws,&u,(uint64_t)p*4096,(uint64_t)(p+1)*4096,&a,(uint64_t)p*4096);}
                if(c==3){for(unsigned p=1;p<n;p+=4)radv_amdgpu_um_show(&ws,&u,(uint64_t)p*4096,(uint64_t)(p+1)*4096,&b,(uint64_t)p*4096);radv_amdgpu_um_show(&ws,&u,0,(uint64_t)n*4096,&a,0);}
                if(c==4){radv_amdgpu_um_blank(&ws,&u,4096,(uint64_t)(n-1)*4096);radv_amdgpu_um_show(&ws,&u,0,(uint64_t)n*4096,&a,0);}
                elapsed+=now()-t;
            }else{
                for(unsigned p=0;p<pages;p++)insert(&u.aliases,&b,p,1,(uint64_t)p*4096,false);
                struct radv_amdgpu_um_range input[1024];
                for(unsigned i=0;i<n;i++){
                    unsigned p=c==1?n-1-i:order[i];if(c==4&&i%8==7)p=i-3;
                    unsigned start=c==3?(p/4)*8+(p%4):p*2,end=start+(c==3?2:1);if(end>pages)end=pages;
                    input[i]=(struct radv_amdgpu_um_range){(uint64_t)start*4096,(uint64_t)end*4096};
                    for(unsigned k=start;k<end;k++){touched[k]=1;expected[k]=((uint64_t)b.id<<48)|((uint64_t)k*4096);}
                }
                u.dirty=calloc(n,sizeof(*u.dirty));CHECK(u.dirty);u.dirty_capacity=n;
                uint64_t t=now();for(unsigned i=0;i<n;i++)CHECK(radv_amdgpu_um_dirty(&u,input[i].start,input[i].end));uint64_t m=now();
                radv_amdgpu_um_flush_locked(&ws,&u);uint64_t e=now();
                ingest+=m-t;flush+=e-m;elapsed+=e-t;CHECK(!u.dirty_count);
#ifdef CENSUS
                unsigned p=0,j=0;while(p<pages){while(p<pages&&!touched[p])p++;if(p==pages)break;unsigned first=p;while(p<pages&&touched[p])p++;CHECK(j<emitted&&intervals[j].start==(uint64_t)first*4096&&intervals[j].end==(uint64_t)p*4096);j++;}CHECK(j==emitted);
#endif
            }
            oracle(&u,pages,&a,&b);
            total_lookups+=lookups;total_writes+=writes;total_pages+=copied_pages;total_ranges+=emitted;total_sort_calls+=sort_calls;total_sort_ns+=sort_ns;
            clear(&u.aliases,false);clear(&u.shown,true);free(u.dirty);CHECK(!a.um_shown&&!b.um_shown);
        }
#ifdef CENSUS
        printf("MESA_CENSUS pr=%u arm=%s n=%u case=%s reps=%u lookups=%lu writes=%lu pages=%lu ranges=%lu sort_calls=%lu sort_ns=%lu oracle=exact\n",pr,arm,n,pr==217?map_cases[c]:sort_cases[c],reps,total_lookups,total_writes,total_pages,total_ranges,total_sort_calls,total_sort_ns);
#else
        printf("MESA_TIMING pr=%u arm=%s n=%u case=%s block=%u reps=%u ns=%lu ingest_ns=%lu flush_ns=%lu oracle=exact\n",pr,arm,n,pr==217?map_cases[c]:sort_cases[c],block,reps,elapsed,ingest,flush);
#endif
    }
}
