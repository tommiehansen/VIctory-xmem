$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
name=resource::tests::b10_guest_copy_fallback
for arm in baseline candidate; do
  if [[ "$arm" == baseline ]]; then pin=c6d39312dfa7f1e89d3c5041fe66a5d437320658; else pin=c0668915e678399fbadd76e86c2543248e5f2352; fi
  git init -q "$RUNNER_TEMP/guest-copy-fallback-$arm"
  cd "$RUNNER_TEMP/guest-copy-fallback-$arm"
  git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git "$pin"
  git checkout --detach FETCH_HEAD
  test "$(git rev-parse HEAD)" = "$pin"
  git rev-parse HEAD > "$out/$arm.source.txt"
  sha256sum crates/victory-gpu/src/{host/place.rs,list.rs,resource.rs,shadow.rs} > "$out/$arm.source.sha256"
  rustc -Vv > "$out/toolchain.txt"
  cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json > "$out/$arm.build.json"
  exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/$arm.build.json")"
  cp "$exe" "$out/$arm.exe"
  "$out/$arm.exe" --list | tr -d '\r' > "$out/$arm.test-list.txt"
  grep -Fx "$name: test" "$out/$arm.test-list.txt"
  VICTORY_D3D12_WARP=1 VICTORY_TEXTURE_DIRECT_SOURCE=1 "$out/$arm.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$arm.warp.log"
  test "$(grep -c 'B10_GUEST_FALLBACK_EXACT seed=' "$out/$arm.warp.log")" = 48
  grep -F '1 passed; 0 failed' "$out/$arm.warp.log"
done
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows guest copy fallback preflight failed: $LASTEXITCODE" }
