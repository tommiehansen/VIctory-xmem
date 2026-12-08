import pathlib,re,sys
before,after=(pathlib.Path(x).read_text() for x in sys.argv[1:])
def expr(s):
 m=re.search(r'new_size = (MAX2\(min_needed[^;]+\));',s)
 n=re.search(r'if \(([^\n]+ > cmd_buffer->upload.size)\) \{\n\s+if \(!radv_cmd_buffer_resize_upload_buf\(cmd_buffer, size\)\)',s)
 assert m and n
 return m.group(1),n.group(1)
b0,b1=expr(before)
a0,a1=expr(after)
assert b0=='MAX2(min_needed, 64 * 1024)' and b1=='offset + size > cmd_buffer->upload.size'
assert a0=='MAX2(min_needed + RADV_UPLOAD_TAIL_SLACK, 64 * 1024)'
assert a1=='(uint64_t)offset + size + RADV_UPLOAD_TAIL_SLACK > cmd_buffer->upload.size'
slack=re.search(r'^#define RADV_UPLOAD_TAIL_SLACK (\d+)$',after,re.M).group(1)
assert slack=='256'
src=r'''
#include <stdint.h>
#include <stdio.h>
#include <assert.h>
#include <stdbool.h>
#define MAX2(a,b) ((a)>(b)?(a):(b))
#define RADV_UPLOAD_TAIL_SLACK SLACK
struct mock { struct { uint64_t size; } upload; };
static uint64_t resize_old(uint64_t min_needed) {return OLD_RESIZE;}
static uint64_t resize_new(uint64_t min_needed) {return NEW_RESIZE;}
static bool needs_old(struct mock *cmd_buffer, unsigned offset,unsigned size){return OLD_CHECK;}
static bool needs_new(struct mock *cmd_buffer, unsigned offset,unsigned size){return NEW_CHECK;}
int main(void){
 uint64_t cases=0,unsafe_old=0,allocs=0,old_growth=0,new_growth=0;
 for(unsigned cap=65536;cap<=1048576;cap*=2){
  struct mock cb={.upload.size=cap};
  for(unsigned align=4;align<=256;align*=2){
   for(unsigned tail=0;tail<=1024;tail+=4){
    unsigned offset=(cap-tail+align-1)&~(align-1);
    for(unsigned size=4;size<=1024;size+=4){
     bool old=needs_old(&cb,offset,size),new=needs_new(&cb,offset,size);
     assert(new==((uint64_t)offset+size+256>cap));
     if(!old && (uint64_t)offset+size+28>cap)unsafe_old++;
     if(!new)assert((uint64_t)offset+size+256<=cap);
     if(new)assert(resize_new(size)>=size+256);
     if(old==false && new==true)assert((uint64_t)offset+size+256>cap);
     cases++;
    }
   }
  }
 }
 for(uint64_t size=0;size<=2*1024*1024;size+=4){
  assert(resize_new(size)>=size+256);
  assert(resize_new(size)>=65536);
  assert(resize_old(size)>=65536);
  if(size<=65536-256)assert(resize_new(size)==resize_old(size));
  cases++;
 }
 struct mock huge={.upload.size=UINT32_MAX};
 assert(needs_new(&huge,UINT32_MAX-31,64));
 for(unsigned pattern=0;pattern<4;pattern++){
  uint64_t cap0=65536,cap1=65536; unsigned off0=0,off1=0;
  for(unsigned i=0;i<100000;i++){
   unsigned size=pattern==0?4:pattern==1?256:pattern==2?4096:((i*2654435761u)%4096+1)*4;
   unsigned alignment=1u<<(2+(i%7));
   off0=(off0+alignment-1)&~(alignment-1);off1=(off1+alignment-1)&~(alignment-1);
   struct mock a={.upload.size=cap0},b={.upload.size=cap1};
   if(needs_old(&a,off0,size)){cap0=MAX2(resize_old(size),cap0*2);off0=0;old_growth++;}
   if(needs_new(&b,off1,size)){cap1=MAX2(resize_new(size),cap1*2);off1=0;new_growth++;}
   assert((uint64_t)off1+size+256<=cap1);
   off0+=size;off1+=size;allocs++;
  }
 }
 assert(unsafe_old>0);
 printf("TAIL_SLACK_PASS boundary_cases=%llu unsafe_baseline=%llu sequence_allocations=%llu old_growth=%llu new_growth=%llu\n",(unsigned long long)cases,(unsigned long long)unsafe_old,(unsigned long long)allocs,(unsigned long long)old_growth,(unsigned long long)new_growth);
 return 0;
}
'''
for key,value in [('SLACK',slack),('OLD_RESIZE',b0),('NEW_RESIZE',a0),('OLD_CHECK',b1),('NEW_CHECK',a1)]:
 src=src.replace(key,value) if key!='SLACK' else src.replace('SLACK\n','256\n')
pathlib.Path('tail_slack.c').write_text(src)
