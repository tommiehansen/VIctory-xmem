
#[cfg(all(test,windows))]
#[test]
fn batch13_warp_device_proof() {
    let host=host::Host::new(true).expect("SM 6.6 WARP");
    let adapter=host.adapter_name().expect("adapter name");
    assert!(adapter.contains("Microsoft") || adapter.contains("WARP"),"{adapter}");
    assert!(host.runs_wave32(),"required wave32 support");
    println!("BATCH13_WARP_DEVICE {adapter}");
}
