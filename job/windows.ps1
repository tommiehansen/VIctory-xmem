$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
fixture="$PWD/job/fixture.rs"
timestamp_patch="$PWD/job/gpu-timestamps.py"
mkdir -p "$out"
export VICTORY_D3D12_WARP=1
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/clear-target}")"
for arm in base candidate; do
  if [[ "$arm" == base ]]; then pin=4642b0028e8e519aa407f69984f9315472faecd0; else pin=141fdf56c3092953dd1537f573b1960f7fe6b77a; fi
  dir="$(cygpath -u "$RUNNER_TEMP")/clear-$arm"
  git init -q "$dir"
  git -C "$dir" config core.autocrlf false
  git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
  git -C "$dir" checkout --detach FETCH_HEAD
  test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
  (cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/$arm.source"; sha256sum crates/victory-gpu/src/{host,resource,list}.rs > "$out/$arm.sha256")
  python "$timestamp_patch" "$dir"
  python - "$dir" "$fixture" "$arm" <<'PY'
import pathlib,sys
p=pathlib.Path(sys.argv[1])/'crates/victory-gpu/src/resource.rs'
s=p.read_text(encoding='utf-8')
a='    #[cfg(windows)]\n    #[test]\n    fn a_depth_texture_and_its_twin_copy_into_each_other()'
assert s.count(a)==1
candidate=sys.argv[3]=='candidate'
fixture=pathlib.Path(sys.argv[2]).read_text(encoding='utf-8').replace('ARM_FLAG','true' if candidate else 'false')
p.write_text(s.replace(a,fixture+a),encoding='utf-8')
PY
  status=0
  (cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/$arm.build.json") || status=$?
  python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/$arm.build.json"
  test "$status" -eq 0
  exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/$arm.build.json")"
  cp "$exe" "$out/$arm.exe"
  "$out/$arm.exe" dev838_array_clear --nocapture --test-threads=1 | tee "$out/$arm.warp.log"
  test "$(grep -c 'ARRAY_EXACT pair=' "$out/$arm.warp.log")" -eq 35
  test "$(grep -c 'ARRAY_PRIOR pair=' "$out/$arm.warp.log")" -eq 10
  grep -q 'ARRAY_ADAPTER .*physical=false' "$out/$arm.warp.log"
done
rustc -Vv > "$out/toolchain.txt"
sha256sum "$fixture" > "$out/fixture.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
