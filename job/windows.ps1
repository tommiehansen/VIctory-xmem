$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/guest-um-direct-paired"
cd "$RUNNER_TEMP/guest-um-direct-paired"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git f26502cfe63f77e9159853c8a919d528cb3d576e
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "f26502cfe63f77e9159853c8a919d528cb3d576e"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{resource.rs,host.rs,host/place.rs,list.rs,um.rs,shadow.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
name=resource::tests::b10_guest_um_source_admission
grep -Fx "$name: test" "$out/test-list.txt"
grep -Fx "resource::tests::b10_guest_um_source_paired: test" "$out/test-list.txt"
VICTORY_TEXTURE_DIRECT_SOURCE=0 VICTORY_D3D12_WARP=1 "$out/candidate.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/lease.warp.log"
grep -F 'DEV2_724_GUEST_UM_TOTAL physical=false direct=false exact=8' "$out/lease.warp.log"
test "$(grep -c 'DEV2_724_GUEST_UM_EXACT physical=false placed=false' "$out/lease.warp.log")" -eq 8
grep -F '1 passed; 0 failed' "$out/lease.warp.log"
VICTORY_TEXTURE_DIRECT_SOURCE=1 VICTORY_D3D12_WARP=1 "$out/candidate.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/direct.warp.log"
grep -F 'DEV2_724_GUEST_UM_TOTAL physical=false direct=true exact=8' "$out/direct.warp.log"
test "$(grep -c 'DEV2_724_GUEST_UM_EXACT physical=false placed=false' "$out/direct.warp.log")" -eq 8
grep -F '1 passed; 0 failed' "$out/direct.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows guest UM common-baseline proof failed: $LASTEXITCODE" }
