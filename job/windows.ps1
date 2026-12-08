$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/atomic-elected-pilot"
cd "$RUNNER_TEMP/atomic-elected-pilot"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 9ed3aa559ce829c3a9c6a6920be463f50c0389e7
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "9ed3aa559ce829c3a9c6a6920be463f50c0389e7"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{lower.rs,atomic_census.rs,counted.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
for name in decoded_atomic_screen_controls decoded_atomic_counted_loop_controls; do
  full="emit::lower::atomic_census::$name"
  grep -Fx "$full: test" "$out/test-list.txt"
  "$exe" --exact "$full" --nocapture --test-threads=1 2>&1 | tee "$out/$name.log"
  grep -F '1 passed; 0 failed' "$out/$name.log"
done
grep -F 'DEV2_ATOMIC_CONTROL_PASS cases=5 external_proof=0' "$out/decoded_atomic_screen_controls.log"
grep -F 'DEV2_ATOMIC_LOOP_CONTROL_PASS cases=4 external_proof=0' "$out/decoded_atomic_counted_loop_controls.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Elected atomic pilot failed: $LASTEXITCODE" }
