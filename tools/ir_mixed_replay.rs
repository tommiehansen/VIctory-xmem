// Test-only replay. Injected identically into the three pinned revisions.
#[cfg(test)]
mod audit_mixed_corpus {
    use super::*;
    use std::{fs, hint::black_box, time::Instant};

    #[test]
    #[ignore = "explicit audit replay only"]
    fn replay() {
        let root = std::env::var_os("AUDIT_CORPUS").expect("corpus");
        let mode = std::env::var("AUDIT_MODE").expect("mode");
        assert!(mode == "mixed" || mode == "large_only");
        let large_ids = std::env::var("AUDIT_LARGE_IDS").expect("large ids");
        let large_ids: Vec<&str> = large_ids.split(',').collect();
        assert_eq!(large_ids.len(), 2);
        let mut paths: Vec<_> = fs::read_dir(root)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        paths.sort();
        let mut inputs = Vec::new();
        for path in paths {
            let id = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let large = large_ids.contains(&id.as_str());
            if mode == "large_only" && !large {
                continue;
            }
            let bytes = fs::read(path).unwrap();
            assert!(bytes.len() > 3 && bytes[0] <= 1);
            let wave64 = bytes[0] == 1;
            let vgprs = u16::from_le_bytes([bytes[1], bytes[2]]);
            inputs.push((id, bytes, wave64, vgprs, large));
        }
        assert_eq!(inputs.iter().filter(|input| input.4).count(), 2);
        if mode == "mixed" {
            assert!(inputs.len() > 100);
        }
        // Keep all inputs resident and warm the same sequence before timing.
        for (_, bytes, wave64, vgprs, _) in &inputs {
            let _ = black_box(build(black_box(&bytes[3..]), *wave64, *vgprs));
        }
        let mut times = Vec::with_capacity(inputs.len());
        // Small programs first, then the large CFGs, while the full corpus is resident.
        // Avoid formatting or hashing in the timed pass.
        for large in [false, true] {
            for (index, (_, bytes, wave64, vgprs, is_large)) in inputs.iter().enumerate() {
                if *is_large != large {
                    continue;
                }
                let start = Instant::now();
                let result = black_box(build(black_box(&bytes[3..]), *wave64, *vgprs));
                let elapsed = start.elapsed().as_nanos();
                drop(result);
                times.push((index, elapsed));
            }
        }
        // Check full Debug representation (including errors) in an untimed pass.
        for (index, elapsed) in times {
            let (id, bytes, wave64, vgprs, _) = &inputs[index];
            let result = build(&bytes[3..], *wave64, *vgprs);
            let digest = blake3::hash(format!("{result:?}").as_bytes());
            println!("AUDIT_RESULT\t{id}\t{elapsed}\t{digest}");
        }
    }
}
