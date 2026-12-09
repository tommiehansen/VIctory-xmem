    #[test]
    fn batch12_catalog_production_exact() {
        let hashes: [[u8; 32]; 8] = REVISION_HASHES_PLACEHOLDER;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("known-pipelines.bin");
        let mut bytes = Vec::new();
        let mut expected = Vec::new();
        let mut revised = HashSet::new();
        for i in 0..88481usize {
            let id = ((if i > 0 && i % 997 == 0 { i - 1 } else { i }) as u128)
                .wrapping_mul(0x0123456789abcdef0123456789abcdef);
            let mut entry = id.to_le_bytes().to_vec();
            if i % 101 == 0 {
                entry.truncate(i % 16);
                expected.push(String::new());
            } else {
                expected.push(entry.iter().map(|b| format!("{b:02x}")).collect::<String>());
                if i % 103 == 0 {
                    entry.extend([3,5,1,2,3,4]);
                } else {
                    entry.push(1);
                    entry.push(5);
                    if i % 13 == 0 {
                        entry.extend(hashes[(i / 13) % 8]);
                        revised.insert(i);
                    } else {
                        entry.extend([0u8;32]);
                    }
                    entry.push(0);
                }
            }
            bytes.extend((entry.len() as u32).to_le_bytes());
            bytes.extend(entry);
        }
        bytes.extend(100u32.to_le_bytes());
        bytes.extend([1,2,3]);
        std::fs::write(&file, bytes).unwrap();
        let (actual, actual_revised) = known::warm_catalog(dir.path());
        assert_eq!(actual, expected);
        assert_eq!(actual_revised, revised);
        println!("BATCH12_CATALOG_EXACT records={} revised={}",actual.len(),actual_revised.len());
        std::fs::write(&file, []).unwrap();
        assert_eq!(known::warm_catalog(dir.path()), (Vec::new(),HashSet::new()));
    }

    #[test]
    fn batch12_sort_production_exact() {
        let mut keys: Vec<String> = (0..88481u128).map(|i|
            format!("{:032x}",i.wrapping_mul(0x0123456789abcdef0123456789abcdef))).collect();
        for i in (997..keys.len()).step_by(997) { keys[i]=keys[i-1].clone(); }
        for early_count in [0usize,2337,88481] {
            let early: HashSet<&str>=(0..early_count).map(|i|keys[(i*37)%keys.len()].as_str()).collect();
            for used in [false,true] {
                for cached in [false,true] {
                    let mut all: Vec<usize>=requested_keys(&keys,&early,used).into_iter()
                        .filter(|&(i,_)| !cached || i%10==0)
                        .map(|(i,_)|i).collect();
                    let mut expected=all.clone();
                    expected.sort_by_key(|&n| (!early.contains(keys[n].as_str()), &keys[n]));
                    sort_requested(&mut all,&keys,&early,used);
                    assert_eq!(all,expected);
                    println!("BATCH12_SORT_EXACT early={early_count} used={used} cached={cached} count={}",all.len());
                }
            }
        }
    }

