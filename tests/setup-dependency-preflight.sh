#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
deps=$(mktemp -d)
trap 'rm -rf "$deps"' EXIT
mkdir -p "$deps/venv/bin"
printf '#!/bin/sh\nexit 0\n' > "$deps/venv/bin/meson"
chmod +x "$deps/venv/bin/meson"

# load preflight only; never run installer
source <(sed -n '/^step_tools() {$/,/^}$/p' "$root/setup.sh")
PROTON_DIR=mock
widl_name=widl
bad_pc=0
clang_available=1

find_clang_cl() { [ "$clang_available" = 1 ]; }
command() {
  if [ "$1" = -v ]; then
    case "$2" in
      widl|widl-stable|x86_64-w64-mingw32-widl) [ "$2" = "$widl_name" ];;
      *) return 0;;
    esac
  else
    builtin command "$@"
  fi
}
pkg-config() {
  case "$1:$2" in
    '--exists:wayland-protocols >= 1.49'|'--exists:xcb-dri3 >= 1.13') [ "$bad_pc" = 0 ];;
    '--modversion:wayland-protocols') echo 1.47;;
    '--modversion:xcb-dri3') return 1;;
    *) return 0;;
  esac
}
for widl_name in widl widl-stable x86_64-w64-mingw32-widl; do
  (step_tools mesa)
done
widl_name=missing
if output=$(step_tools mesa 2>&1); then
  echo "missing WIDL incorrectly accepted" >&2
  exit 1
fi
grep -q 'install first: widl' <<<"$output"
grep -q 'executable names' <<<"$output"
widl_name=x86_64-w64-mingw32-widl
bad_pc=1
if output=$(step_tools mesa 2>&1); then
  echo "missing/outdated packages incorrectly accepted" >&2
  exit 1
fi
grep -q 'wayland-protocols >= 1.49 (installed: 1.47; does not satisfy requirement)' <<<"$output"
grep -q 'xcb-dri3 >= 1.13 (not found by pkg-config)' <<<"$output"
grep -q 'libxcb-dri3-dev' <<<"$output"
(step_tools sdk)
clang_available=0
if output=$(step_tools sdk 2>&1); then
  echo "missing clang-cl incorrectly accepted" >&2
  exit 1
fi
grep -q 'install first: clang-cl' <<<"$output"
echo 'SETUP_DEPENDENCY_PREFLIGHT_PASS'
