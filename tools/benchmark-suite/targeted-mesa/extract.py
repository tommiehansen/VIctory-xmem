import pathlib,re,sys
src=pathlib.Path(sys.argv[1]).read_text()
hdr=pathlib.Path(sys.argv[2]).read_text()
pr,arm=sys.argv[3:]
def fn(name):
    m=re.search(r'^static [^\n]+\n'+name+r'\(',src,re.M)
    assert m,name
    end=re.search(r'^\}',src[m.end():],re.M)
    assert end,name
    return src[m.start():m.end()+end.end()]
def structure(source,name):
    return re.search(r'^struct '+name+r' \{[\s\S]*?^\};',source,re.M).group()
print(structure(src,'radv_amdgpu_um_alias'))
print(structure(hdr,'radv_amdgpu_um_range'))
print('struct radv_amdgpu_um { struct rb_tree aliases,shown; struct radv_amdgpu_um_range *dirty; uint32_t dirty_count,dirty_capacity; bool dirty_unsorted,keep,audit; uint64_t counts[5]; };')
print('static uint64_t lookups,writes,copied_pages,emitted,sort_calls,sort_ns; static uint64_t mapped[16384],expected[16384],touched[16384]; static struct radv_amdgpu_um_range intervals[16384];')
print('static int radv_amdgpu_um_mirrors_update(struct radv_amdgpu_winsys *ws,struct radv_amdgpu_um *um,uint64_t start,uint64_t size,struct radv_amdgpu_winsys_bo *bo,uint64_t offset) { (void)ws;(void)um; ++writes; copied_pages+=size/4096; for(uint64_t a=start;a<start+size;a+=4096) mapped[a/4096]=bo?((uint64_t)bo->id<<48)|(offset+a-start):0; return 0; }')
names=['radv_amdgpu_um_alias_cmp_key','radv_amdgpu_um_alias_cmp','radv_amdgpu_um_tree_first','radv_amdgpu_um_first_overlap','radv_amdgpu_um_next_overlap','radv_amdgpu_um_dirty','radv_amdgpu_um_range_cmp','radv_amdgpu_um_shown_drop']
if 'radv_amdgpu_um_assert_disjoint(' in src: names+=['radv_amdgpu_um_assert_disjoint']
names+=['radv_amdgpu_um_show']
for name in names:
    f=fn(name)
    if name=='radv_amdgpu_um_tree_first': f=f.replace('{\n','{\n#ifdef CENSUS\n   ++lookups;\n#endif\n',1)
    if name=='radv_amdgpu_um_assert_disjoint': f='#ifndef NDEBUG\n'+f+'\n#endif'
    print(f)
print('static void radv_amdgpu_um_blank(struct radv_amdgpu_winsys *ws,struct radv_amdgpu_um *um,uint64_t start,uint64_t end) {')
if pr=='217' and arm=='candidate': print('radv_amdgpu_um_shown_drop(um,radv_amdgpu_um_tree_first(&um->shown,start,end),start,end);')
else: print('radv_amdgpu_um_shown_drop(um,start,end);')
print('radv_amdgpu_um_mirrors_update(ws,um,start,end-start,NULL,0); }')
print(fn('radv_amdgpu_um_sync_range'))
print(fn('radv_amdgpu_um_flush_range').replace('radv_amdgpu_um_flush_range(', 'actual_flush_range(',1))
print('static void radv_amdgpu_um_flush_range(struct radv_amdgpu_winsys *ws,struct radv_amdgpu_um *um,uint64_t start,uint64_t end) {')
print('#ifdef CENSUS\n intervals[emitted++]=(struct radv_amdgpu_um_range){start,end};\n#endif')
print('actual_flush_range(ws,um,start,end); }')
print('''
#ifdef CENSUS
static void measured_sort(void *base,size_t count,size_t size,int (*cmp)(const void *,const void *)){
    struct timespec a,b;clock_gettime(CLOCK_MONOTONIC,&a);
    qsort(base,count,size,cmp);
    clock_gettime(CLOCK_MONOTONIC,&b);
    sort_calls++;sort_ns+=(uint64_t)(b.tv_sec-a.tv_sec)*1000000000+b.tv_nsec-a.tv_nsec;
}
#define qsort measured_sort
#endif
''')
print(fn('radv_amdgpu_um_flush_locked'))
print('#ifdef CENSUS\n#undef qsort\n#endif')
