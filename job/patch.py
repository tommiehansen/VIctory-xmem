from pathlib import Path
import difflib,re,sys

root=Path(sys.argv[1])
wp=root/'apps/victory/src/warm.rs'
cp=root/'crates/victory-gpu/src/pipeline/known.rs'
job=Path(sys.argv[2])
payload=Path(sys.argv[3])
w=wp.read_text(encoding='utf-8')
c=cp.read_text(encoding='utf-8')
sort='all.sort_by_key(|&n| (!early.contains(keys[n].as_str()), &keys[n]));'
old='''entry
                .get(..16)
                .unwrap_or_default()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect()'''
new='''{
                const HEX: &[u8; 16] = b"0123456789abcdef";
                if let Some(id) = entry.get(..16) {
                    let mut bytes = [0u8; 32];
                    for (i, &b) in id.iter().enumerate() {
                        bytes[2 * i] = HEX[(b >> 4) as usize];
                        bytes[2 * i + 1] = HEX[(b & 15) as usize];
                    }
                    String::from_utf8(bytes.to_vec()).expect("ASCII hex")
                } else {
                    String::new()
                }
            }'''
helper='''fn sort_requested(all: &mut [usize], keys: &[String], early: &HashSet<&str>, used: bool) {
    if used {
        all.sort_by_key(|&n| &keys[n]);
    } else {
        all.sort_by_cached_key(|&n| (!early.contains(keys[n].as_str()), &keys[n]));
    }
}

'''
assert w.count(sort)==1 and c.count(old)==1
assert w.count('pub fn run(')==1
cw=w.replace(sort,'sort_requested(&mut all, &keys, &early, used);').replace('pub fn run(',helper+'pub fn run(')
cc=c.replace(old,new)
diff=''.join(difflib.unified_diff(w.splitlines(True),cw.splitlines(True),fromfile='a/apps/victory/src/warm.rs',tofile='b/apps/victory/src/warm.rs'))+''.join(difflib.unified_diff(c.splitlines(True),cc.splitlines(True),fromfile='a/crates/victory-gpu/src/pipeline/known.rs',tofile='b/crates/victory-gpu/src/pipeline/known.rs'))
(payload/'production-optimization.patch').write_text(diff,encoding='utf-8',newline='\n')
shadow=(root/'crates/victory-shader/src/emit/shadow_mask.rs').read_text(encoding='utf-8')
pages=(root/'crates/victory-shader/src/emit/write_pages.rs').read_text(encoding='utf-8')
def pred(s):
	start=s.index('pub fn applies_to_hash(')
	return s[start:s.index('\npub fn applies_to(',start)]
hashes=re.findall(r'0x[0-9a-f]{2}\b',pred(shadow)+pred(pages))
assert len(hashes)==8*32
rust='['+','.join('['+','.join(hashes[i:i+32])+']' for i in range(0,len(hashes),32))+']'
tests=(job/'warm-tests.rs').read_text(encoding='utf-8').replace('REVISION_HASHES_PLACEHOLDER',rust)
anchor='#[cfg(test)]\nmod tests {'
assert cw.count(anchor)==1
wp.write_text(cw.replace(anchor,anchor+'\n'+tests),encoding='utf-8',newline='\n')
cp.write_text(cc,encoding='utf-8',newline='\n')
