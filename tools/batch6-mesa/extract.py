import pathlib,re,sys
src=pathlib.Path(sys.argv[1]).read_text()
hdr=pathlib.Path(sys.argv[2]).read_text()
pr=sys.argv[3]
def fn(name):
    m=re.search(r'^static [^\n]+\n'+name+r'\(',src,re.M)
    assert m,name
    end=re.search(r'^\}',src[m.end():],re.M)
    assert end,name
    return src[m.start():m.end()+end.end()]
def structure(source,name):
    return re.search(r'^struct '+name+r' \{[\s\S]*?^\};',source,re.M).group()
if pr=='217':
    print(structure(src,'radv_amdgpu_um_alias'))
    print('struct radv_amdgpu_um { struct rb_tree shown; uint64_t counts[16]; };')
    print('static int radv_amdgpu_um_mirrors_update(struct radv_amdgpu_winsys *ws,struct radv_amdgpu_um *um,uint64_t start,uint64_t size,struct radv_amdgpu_winsys_bo *bo,uint64_t offset) { (void)ws;(void)um; ++writes; if(reject&&((start/4096)%7)==0)return -1; for(uint64_t a=start;a<start+size;a+=4096) mapped[a/4096]=((uint64_t)bo->id<<48)|(offset+a-start); return 0; }')
    names=['radv_amdgpu_um_alias_cmp_key','radv_amdgpu_um_alias_cmp','radv_amdgpu_um_offset_cmp_key','radv_amdgpu_um_offset_cmp','radv_amdgpu_um_tree_first','radv_amdgpu_um_next_overlap','radv_amdgpu_um_shown_link','radv_amdgpu_um_shown_unlink','radv_amdgpu_um_shown_drop','radv_amdgpu_um_show']
    for name in names:
        f=fn(name)
        if name=='radv_amdgpu_um_tree_first':
            f=f.replace('{\n','{\n#ifdef CENSUS\n   ++lookups;\n#endif\n',1)
        print(f)
else:
    print(structure(hdr,'radv_amdgpu_um_range'))
    print('struct radv_amdgpu_um { struct radv_amdgpu_um_range *dirty; uint32_t dirty_count,dirty_capacity; };')
    print(fn('radv_amdgpu_um_dirty'))
    print(fn('radv_amdgpu_um_range_cmp'))
    a=src.index('      uint32_t merged = count;',src.index('uint32_t prev_left'))
    b=src.index('      /* Snapshot up to',a)
    block=src[a:b]
    assert 'qsort(' in block and 'prev_left' in block
    block=block.replace('qsort(um->dirty, count, sizeof(*um->dirty), radv_amdgpu_um_range_cmp);','#ifdef CENSUS\n         ++sorts;\n#endif\n         qsort(um->dirty, count, sizeof(*um->dirty), radv_amdgpu_um_range_cmp);')
    print('static uint32_t merge_actual(struct radv_amdgpu_um *um,uint32_t count,uint32_t prev_left){')
    print(block)
    print('return merged; }')
