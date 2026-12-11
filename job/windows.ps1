$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=4f9b507a4e8ef0441034e5f5f215efb965d1845b
git init -q "$RUNNER_TEMP/dev2-dstorage-ab"
cd "$RUNNER_TEMP/dev2-dstorage-ab"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "$pin"
git rev-parse HEAD > "$out/source.txt"
sha256sum crates/victory-hle/src/modules/dstorage.rs > "$out/source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-hle --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_hle"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/dstorage.exe"
for arm in 0 1; do
  VICTORY_DSTORAGE_UNSTAGED_ADMISSION="$arm" "$out/dstorage.exe" dstorage::tests --nocapture --test-threads=1 > "$out/windows-$arm.log"
  test "$(grep -c 'DSTORAGE_REAL_WORKER constrained=' "$out/windows-$arm.log")" -eq 8
  grep -F 'DSTORAGE_REAL_WORKER_COMPLETE cases=8' "$out/windows-$arm.log"
  if [[ "$arm" == 0 ]]; then expected=false; else expected=true; fi
  grep -F "DSTORAGE_UNSTAGED_CONTROLS enabled=$expected cases=16" "$out/windows-$arm.log"
  grep -F '24 passed; 0 failed' "$out/windows-$arm.log"
done
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
