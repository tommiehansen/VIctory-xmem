import pathlib,re,sys
s=pathlib.Path(sys.argv[1]).read_text()
h=pathlib.Path(sys.argv[2]).read_text()
for name in ['radv_amdgpu_um_list_bo','radv_amdgpu_um_unlist_bo','radv_amdgpu_um_bo_already_valid','radv_amdgpu_um_count_bos','radv_amdgpu_um_copy_bos']:
    m=re.search(r'^(?:static [^\n]+|unsigned)\n'+name+r'\(',s,re.M)
    assert m,name
    end=re.search(r'^\}',s[m.end():],re.M)
    assert end,name
    print(s[m.start():m.end()+end.end()])
