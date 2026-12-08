$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/lds-pilot"
cd "$RUNNER_TEMP/lds-pilot"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 5f4249db3b417da58918e95ea6735df47a1b410b
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "5f4249db3b417da58918e95ea6735df47a1b410b"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/lower.rs > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
for name in dev2_s6_elected_lds_lowering_pilot lds_append_and_consume_refuse_a_split_console_wave lds_append_and_consume_keep_console_wave_width_in_multiwave_groups; do
  full="emit::lower::tests::$name"
  grep -Fx "$full: test" "$out/test-list.txt"
  "$exe" --exact "$full" --nocapture --test-threads=1 2>&1 | tee "$out/$name.log"
  grep -F '1 passed; 0 failed' "$out/$name.log"
done
grep -F 'DEV2_S6_LOWERING_PILOT cases=14 eligible=8 shipping=0' "$out/dev2_s6_elected_lds_lowering_pilot.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Elected LDS lowering pilot failed: $LASTEXITCODE" }
