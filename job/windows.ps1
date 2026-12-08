$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
name=host::place::b10_direct_source_independent
for arm in baseline candidate; do
  if [[ "$arm" == baseline ]]; then pin=8d81d46bed17f1a4748da5e0d36ae0be825bb4fa; expected=0; else pin=569e4aa9a5f06738eca26acd116ba3cb8dd9d709; expected=2; fi
  git init -q "$RUNNER_TEMP/direct-source-independent-$arm"
  cd "$RUNNER_TEMP/direct-source-independent-$arm"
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
  VICTORY_D3D12_WARP=1 "$out/$arm.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$arm.warp.log"
  grep -F 'physical=false' "$out/$arm.warp.log"
  test "$(grep -c 'B10_INDEPENDENT seed=' "$out/$arm.warp.log")" = 18
  count="$(grep -c 'B10_INDEPENDENT seed=.*activated=true exact=1' "$out/$arm.warp.log" || true)"
  test "$count" = "$expected"
  grep -F '1 passed; 0 failed' "$out/$arm.warp.log"
done
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows independent direct-source preflight failed: $LASTEXITCODE" }
