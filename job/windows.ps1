$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
fixture="$(cygpath -u "$GITHUB_WORKSPACE")/job"
export VICTORY_D3D12_WARP=1 VICTORY_WARP=1
for arm in base candidate; do
  if [[ "$arm" == base ]]; then pin=cad7816b3b59a0384f4d52e27651b2ad04e09a7a; else pin=0ef551b24e1a413edb9437ce14f26f1712b71fe9; fi
  git init -q "$RUNNER_TEMP/whole-controls-$arm"
  cd "$RUNNER_TEMP/whole-controls-$arm"
  git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git "$pin"
  git checkout --detach FETCH_HEAD
  test "$(git rev-parse HEAD)" = "$pin"
  git rev-parse HEAD > "$out/$arm.source.txt"
  sha256sum crates/victory-gpu/src/{draw.rs,pipeline/host.rs} > "$out/$arm.source.sha256"
  python "$fixture/b9-whole-inject.py" . "$arm"
  git diff --binary > "$out/$arm.fixture.patch"
  cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json > "$out/$arm.build.json"
  exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/$arm.build.json")"
  cp "$exe" "$out/$arm.exe"
  "$out/$arm.exe" --list | tr -d '\r' > "$out/$arm.test-list.txt"
  grep -Fx 'pipeline::host::tests::b9_whole_mask_controls: test' "$out/$arm.test-list.txt"
done
rustc -Vv > "$out/toolchain.txt"
python "$fixture/b9-whole-compare.py" "$out" | tee "$out/controls.log"
grep -q 'B9_WHOLE_STRICT_PASS True' "$out/controls.log"
rm "$out/"*.exe
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Current-main CPU selector controls failed: $LASTEXITCODE" }
