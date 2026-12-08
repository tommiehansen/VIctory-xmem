
#[cfg(all(test,windows))]
pub(crate) fn batch7_test_host_texture(tex:windows::Win32::Graphics::Direct3D12::ID3D12Resource)->HostTexture{
    HostTexture::new(tex,0x400)
}
