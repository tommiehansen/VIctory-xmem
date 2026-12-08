from pathlib import Path
import sys
p=Path(sys.argv[1])
s=p.read_text()
old='let bytes = crate::host::compile(DETILE_CS_HLSL, s!("main"), s!("cs_5_1"))?;'
assert s.count(old)==1
s=s.replace(old,'''#[cfg(not(test))]
        let bytes = crate::host::compile(DETILE_CS_HLSL, s!("main"), s!("cs_5_1"))?;
        #[cfg(test)]
        let bytes = if let Some(path)=std::env::var_os("DEV2_DETILE_DXBC") {
            std::fs::read(path).expect("sealed FXC bytecode")
        } else { crate::host::compile(DETILE_CS_HLSL, s!("main"), s!("cs_5_1"))? };''')
s+='''
#[cfg(test)]
#[test]
fn dev2_detile_export() {
    let path=std::env::var_os("DEV2_DETILE_EXPORT").expect("export path");
    let bytes=crate::host::compile(DETILE_CS_HLSL, s!("main"), s!("cs_5_1")).expect("FXC");
    assert!(bytes.starts_with(b"DXBC"));
    std::fs::write(path,bytes).unwrap();
    println!("DEV2_DETILE_EXPORT exact source");
}
'''
p.write_text(s)
