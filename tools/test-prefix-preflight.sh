#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
base=$1
candidate=$2
bash -n "$base"
bash -n "$candidate"
extract(){
  sed -n '/^has_lib32() {/,/^}/p; /^old_wow64() {/,/^}/p; /^step_tools() {/,/^}/p' "$1"
}
extract "$base" >"$tmp/base.sh"
extract "$candidate" >"$tmp/candidate.sh"
export deps="$tmp/deps" WINEPREFIX="$tmp/prefix" PROTON_DIR="$tmp/proton" WINE_BIN="$tmp/system/bin/wine"
mkdir -p "$deps/venv/bin" "$WINEPREFIX" "$PROTON_DIR/files" "$(dirname "$WINE_BIN")"
printf '#!/bin/sh\nexit 0\n' >"$deps/venv/bin/meson"
chmod +x "$deps/venv/bin/meson"
touch "$WINE_BIN"
run_case(){
  local version=$1 name=$2 layout=$3 libc=$4 ft=$5 prefix=$6 step=$7 expect=$8
  local output status
  rm -rf "$PROTON_DIR/files" "$tmp/system/lib" "$tmp/system/lib32" "$tmp/system/lib64"
  mkdir -p "$PROTON_DIR/files"
  rm -f "$WINEPREFIX/system.reg"
  if [[ $prefix == yes ]]; then touch "$WINEPREFIX/system.reg"; fi
  local proton="$PROTON_DIR"
  case "$layout" in
    new) ;;
    proton) mkdir -p "$PROTON_DIR/files/lib/wine/i386-unix"; touch "$PROTON_DIR/files/lib/wine/i386-unix/ntdll.so" ;;
    system) proton=""; mkdir -p "$tmp/system/lib/i386-linux-gnu/wine/i386-unix"; touch "$tmp/system/lib/i386-linux-gnu/wine/i386-unix/ntdll.so" ;;
    system32) proton=""; mkdir -p "$tmp/system/lib32/wine/i386-unix"; touch "$tmp/system/lib32/wine/i386-unix/ntdll.so" ;;
    *) exit 2 ;;
  esac
  output=$(
    export PROTON_DIR="$proton" LIBC_CLASS="$libc" FT_CLASS="$ft"
    source "$tmp/$version.sh"
    # Isolate host packages while running the original preflight function.
    command(){ if [[ $1 == -v ]]; then return 0; else builtin command "$@"; fi; }
    od(){
      case "${@: -1}" in
        */libc.so.6) [[ $LIBC_CLASS != missing ]] && printf ' %s\n' "$LIBC_CLASS" ;;
        */libfreetype.so.6) [[ $FT_CLASS != missing ]] && printf ' %s\n' "$FT_CLASS" ;;
        *) return 1 ;;
      esac
    }
    step_tools "$step"
  ) && status=0 || status=$?
  [[ $status == "$expect" ]] || { echo "FAIL $name expected=$expect actual=$status $output"; exit 1; }
  if [[ $expect == 1 ]]; then
    [[ $output == *'install first, before the prefix is made:'* ]]
    if [[ $libc != 01 ]]; then [[ $output == *'32-bit glibc'* ]]; fi
    if [[ $ft != 01 ]]; then [[ $output == *'32-bit FreeType'* ]]; fi
  fi
  echo "PASS $version $name"
}
run_case base baseline_corrupt_prefix proton 02 02 no prefix 0
run_case candidate old_missing_both proton missing missing no prefix 1
run_case candidate old_wrong_class proton 02 02 no prefix 1
run_case candidate old_missing_ft proton 01 missing no prefix 1
run_case candidate old_missing_libc proton missing 01 no prefix 1
run_case candidate old_has_both proton 01 01 no prefix 0
run_case candidate new_wow64 new missing missing no prefix 0
run_case candidate existing_prefix proton missing missing yes prefix 0
run_case candidate other_step proton missing missing no victory 0
run_case candidate system_old system missing missing no prefix 1
run_case candidate system_lib32 system32 01 01 no prefix 0
echo PREFIX_PREFLIGHT_PASS
