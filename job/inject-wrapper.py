from pathlib import Path
import sys
root=Path(sys.argv[1])
candidate=sys.argv[2]=='candidate'
p=root/'crates/victory-gpu/src/texture.rs'
s=Path(sys.argv[3]).read_text()
s=s.replace('CANDIDATE_STAGING','gpu_detile:Default::default(),' if candidate else '')
s=s.replace('CANDIDATE_UPLOAD','gpu_detile:None' if candidate else '')
s=s.replace('CANDIDATE_KEEP','x.upload.keep_gpu_detile(&list);' if candidate else '')
s=s.replace('CANDIDATE_ACTIVATION','let on=x.upload.gpu_detile.is_some(); assert_eq!(on,physical && x.width>=1024); activated+=u32::from(on);' if candidate else '')
p.write_text(p.read_text()+'\n'+s)
p=root/'crates/victory-gpu/src/resource.rs'
p.write_text(p.read_text()+'''
#[cfg(test)]
impl HostTexture {
    pub(crate) fn b10_test_texture(tex:windows::Win32::Graphics::Direct3D12::ID3D12Resource)->Self {
        Self::new(tex,windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATE_COPY_DEST.0 as u32)
    }
}
''')
p=root/'crates/victory-gpu/src/host.rs'
s=p.read_text()
if 'fn b10_detile_frequency_and_completion' not in s:
    s+='''
#[cfg(test)]
impl Host {
    pub(crate) fn b10_detile_frequency_and_completion(&self)->u64 {
        let target=*self.submitted.lock().unwrap();
        let completed=unsafe{self.fence.GetCompletedValue()};
        assert_ne!(completed,u64::MAX);
        assert!(completed>=target);
        let hz=unsafe{self.queue.GetTimestampFrequency().unwrap()};
        assert!(hz>0);hz
    }
}
'''
p.write_text(s)
