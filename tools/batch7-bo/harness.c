#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <pthread.h>
#define MAX2(a,b) ((a)>(b)?(a):(b))
#define p_atomic_read(p) __atomic_load_n(p,__ATOMIC_SEQ_CST)
#define p_atomic_set(p,v) __atomic_store_n(p,v,__ATOMIC_SEQ_CST)
#define u_rwlock_wrlock pthread_rwlock_wrlock
#define u_rwlock_wrunlock pthread_rwlock_unlock
typedef int VkResult;
#define VK_SUCCESS 0
#define VK_ERROR_OUT_OF_HOST_MEMORY -1
struct radv_amdgpu_um;
struct radv_amdgpu_winsys{struct radv_amdgpu_um *um;void *dev;};
struct radv_amdgpu_winsys_bo{struct {bool is_local;} base;bool um_listed;struct radv_amdgpu_winsys *um_ws;uint32_t bo_handle,priority;};
struct radv_amdgpu_um{pthread_rwlock_t bo_lock;struct radv_amdgpu_winsys_bo **bos;uint32_t bo_count,bo_capacity;struct radv_amdgpu_winsys *bo_owner;};
struct drm_amdgpu_bo_list_entry{uint32_t bo_handle,bo_priority;};
#include "extracted.inc"
#define CHECK(c) do{if(!(c)){fprintf(stderr,"oracle failed %d %s\n",__LINE__,#c);abort();}}while(0)
static uint64_t now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return (uint64_t)t.tv_sec*1000000000+t.tv_nsec;}
static uint64_t hash(uint64_t a,uint64_t b){return(a^b)*1099511628211ull;}
static uint64_t measure(unsigned n,unsigned mode,unsigned block,uint64_t *ns,uint64_t *mutation_ns){
    struct radv_amdgpu_um um={0};
    pthread_rwlock_init(&um.bo_lock,NULL);
    struct radv_amdgpu_winsys w[3]={{&um,(void*)1},{&um,(void*)1},{&um,(void*)2}};
    struct radv_amdgpu_winsys_bo *bos=calloc(n,sizeof(*bos));
    struct drm_amdgpu_bo_list_entry *out=calloc(n+2,sizeof(*out)),*expected=calloc(n+2,sizeof(*expected));
    CHECK(bos&&out&&expected);
    uint64_t h=0;
    uint64_t start=now();
    for(unsigned i=0;i<n;i++){
        unsigned owner=mode==0?0:mode==1?i%3:mode==2?1:0;
        bos[i].bo_handle=i+1;bos[i].priority=i%8;bos[i].base.is_local=(i%2==0);
        CHECK(radv_amdgpu_um_list_bo(&w[owner],&um,&bos[i])==VK_SUCCESS);
        CHECK(radv_amdgpu_um_list_bo(&w[owner],&um,&bos[i])==VK_SUCCESS);
    }
    if(mode==3&&n>1){
        radv_amdgpu_um_unlist_bo(&um,&bos[n-1]);
        CHECK(radv_amdgpu_um_list_bo(&w[2],&um,&bos[n-1])==VK_SUCCESS);
        for(unsigned i=n;i>1;i--)radv_amdgpu_um_unlist_bo(&um,&bos[i-1]);
    }
    *mutation_ns+=now()-start;
    CHECK(um.bo_count==(mode==3&&n>1?1:n));
    for(unsigned rep=0;rep<128;rep++){
        unsigned owner=mode==0||mode==3?0:(rep+block)%3;
        unsigned limit=rep%4==0?2:n+1;
        unsigned count=0,used=1;
        expected[0]=(struct drm_amdgpu_bo_list_entry){0xdead,0xbeef};
        out[0]=expected[0];
        for(unsigned i=0;i<um.bo_count;i++){
            struct radv_amdgpu_winsys_bo *bo=um.bos[i];
            CHECK(bo->um_listed);
            if(bo->um_ws==&w[owner]||(bo->base.is_local&&bo->um_ws->dev==w[owner].dev))continue;
            count++;
            if(used<limit)expected[used++]=(struct drm_amdgpu_bo_list_entry){bo->bo_handle,bo->priority};
        }
        start=now();
        pthread_rwlock_rdlock(&um.bo_lock);
        unsigned got=radv_amdgpu_um_count_bos(&w[owner]);
        unsigned copied=radv_amdgpu_um_copy_bos(&w[owner],out,1,limit);
        pthread_rwlock_unlock(&um.bo_lock);
        *ns+=now()-start;
        CHECK(got==count&&copied==used&&!memcmp(out,expected,used*sizeof(*out)));
        h=hash(hash(h,got),copied);
        for(unsigned i=0;i<used;i++)h=hash(hash(h,out[i].bo_handle),out[i].bo_priority);
    }
    start=now();
    for(unsigned i=n;i>0;i--)radv_amdgpu_um_unlist_bo(&um,&bos[i-1]);
    *mutation_ns+=now()-start;
    CHECK(um.bo_count==0&&radv_amdgpu_um_count_bos(&w[0])==0);
    for(unsigned i=0;i<n;i++)CHECK(!bos[i].um_listed);
    free(bos);free(out);free(expected);free(um.bos);pthread_rwlock_destroy(&um.bo_lock);
    return h;
}
int main(int argc,char **argv){
    CHECK(argc==3);unsigned block=atoi(argv[2]);
    for(unsigned n=128;n<=2048;n*=4)for(unsigned mode=0;mode<4;mode++){
        uint64_t ns=0,mut=0,h=0;
        for(unsigned i=0;i<16;i++)h=hash(h,measure(n,mode,block,&ns,&mut));
        printf("BATCH7_BO arm=%s block=%u n=%u mode=%u scan_ns=%llu mutation_ns=%llu hash=%016llx exact\n",argv[1],block,n,mode,(unsigned long long)ns,(unsigned long long)mut,(unsigned long long)h);
    }
}
