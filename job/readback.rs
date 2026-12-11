pub fn benchmark_batch9_readback(at: usize, len: usize) -> Vec<u8> {
    use windows::core::Interface;
    use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
    let host = crate::host::host().expect("the D3D12 host");
    let (mirror, offset) = mirror_at(at as u64, len as u64).expect("a mirror over the pages");
    let back = host
        .read_back_buffer(len as u64)
        .expect("a read-back buffer");
    // SAFETY: plain object creation and one copy between buffers that
    // outlive the wait for it.
    unsafe {
        let device = &host.device;
        let queue: ID3D12CommandQueue = device
            .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..Default::default()
            })
            .unwrap();
        let allocator: ID3D12CommandAllocator = device
            .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)
            .unwrap();
        let list: ID3D12GraphicsCommandList = device
            .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
            .unwrap();
        list.CopyBufferRegion(&back, 0, &mirror, offset, len as u64);
        list.Close().unwrap();
        queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let event = CreateEventW(None, false, false, None).unwrap();
        queue.Signal(&fence, 1).unwrap();
        fence.SetEventOnCompletion(1, event).unwrap();
        assert_eq!(WaitForSingleObject(event, 15000), windows::Win32::Foundation::WAIT_OBJECT_0);
        windows::Win32::Foundation::CloseHandle(event).unwrap();
        let mut data = std::ptr::null_mut();
        back.Map(0, None, Some(&mut data)).unwrap();
        let bytes = std::slice::from_raw_parts(data.cast::<u8>(), len).to_vec();
        back.Unmap(0, None);
        bytes
    }
}

