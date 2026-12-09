#!/bin/bash
# Modified by STS Studio - 2026
# Gala Bedrock macOS launch wrapper. Run by `xodus-cli run <game_dir> <this script> <NT path of the exe>`
# after xodus decrypted the game files into unnamed files and published them as WINE_DLL_FILE_MAP="<fd>:\??\Z:\<path>|...".
# The game folder is mirrored into a private RAM disk: every entry is a symlink to the real file except decrypted
# files, which are copied there. Wine runs the exe from the mirror (its app dir), finding its DLLs and data.
# The D3D12 stub, WinRT/PSM shims, and DXMT Metal DX11 libraries go directly into the stage next to Minecraft.Windows.exe.
# bash 3.2 compatible (the system bash).
GALA_LOG="${GALA_LAUNCH_LOG:-${FLARIAL_LAUNCH_LOG:-}}"
ts() { [ -n "$GALA_LOG" ] && echo "$(date +%FT%T)                   wrapper: $1" >> "$GALA_LOG"; }
lower() { printf '%s' "$1" | tr '[:upper:]' '[:lower:]'; }
ts "started (xodus decrypt + licence check done)"
exe="${GALA_EXE_NAME:-${FLARIAL_EXE_NAME:-Minecraft.Windows.exe}}"
game="$(pwd -P)"

# ---- decrypted files: fd -> path relative to the game dir
fds=(); rels=(); bytes=0
IFS='|' read -ra entries <<< "${WINE_DLL_FILE_MAP:-}"
for e in "${entries[@]}"; do
  fd="${e%%:*}"; nt="${e#*:}"
  [[ "$fd" =~ ^[0-9]+$ && -n "$nt" ]] || continue
  unix="${nt#\\??\\Z:}"; unix="${unix//\\//}"
  rel="${unix#"$game"/}"
  [ "$rel" != "$unix" ] || { echo "gala: $unix is outside the game folder $game" >&2; exit 1; }
  fds+=("$fd"); rels+=("$rel")
  bytes=$(( bytes + $(stat -f %z "/dev/fd/$fd") ))
done
[ ${#fds[@]} -gt 0 ] || { echo "gala: xodus-cli passed no decrypted files" >&2; exit 1; }

# ---- private RAM disk (falls back to a 0700 folder in /tmp or launcher run directory)
dev=""; stage=""
sectors=$(( (bytes + 64 * 1024 * 1024) / 512 ))
if dev=$(/usr/bin/hdiutil attach -nomount "ram://$sectors" 2>/dev/null | tr -d '[:space:]') && [ -n "$dev" ] \
   && /sbin/newfs_hfs -v GalaStage "$dev" >/dev/null 2>&1 && stage=$(mktemp -d "${TMPDIR:-/tmp}/gala-stage.XXXXXX") \
   && /sbin/mount -t hfs -o nobrowse,nodev,nosuid "$dev" "$stage" 2>/dev/null; then
  ts "RAM disk $dev mounted"
else
  [ -n "$dev" ] && /usr/bin/hdiutil detach -force "$dev" >/dev/null 2>&1
  dev=""; fallback_root="${GALA_STAGE_FALLBACK:-${FLARIAL_STAGE_FALLBACK:-/tmp}}"
  stage="$fallback_root/gala-stage.$$"; rm -rf "$stage"; mkdir -p -m 700 "$stage" || exit 1
  ts "no RAM disk, staging in $stage"
fi
chmod 700 "$stage"
cleanup() {
  cd /
  if [ -n "$dev" ]; then /sbin/umount -f "$stage" >/dev/null 2>&1; /usr/bin/hdiutil detach -force "$dev" >/dev/null 2>&1; rmdir "$stage" 2>/dev/null
  else rm -rf "$stage"; fi
}
trap cleanup EXIT
trap 'kill -INT "$wine_pid" 2>/dev/null' INT TERM

# ---- mirror: one symlink per top-level entry; a folder holding a decrypted file becomes a real folder of symlinks
for f in "$game"/* "$game"/.[!.]*; do
  [ -e "$f" ] || [ -L "$f" ] || continue
  ln -s "$f" "$stage/${f##*/}"
done
materialize() { # $1 = folder relative to the game dir
  local d="$1" parent="${1%/*}"
  [ "$parent" != "$d" ] && materialize "$parent"
  if [ -L "$stage/$d" ]; then
    rm "$stage/$d"; mkdir -m 700 "$stage/$d"
    for f in "$game/$d"/* "$game/$d"/.[!.]*; do [ -e "$f" ] || [ -L "$f" ] || continue; ln -s "$f" "$stage/$d/${f##*/}"; done
  fi
}
target=""
for i in "${!fds[@]}"; do
  rel="${rels[$i]}"; dir="${rel%/*}"
  [ "$dir" != "$rel" ] && materialize "$dir"
  rm -f "$stage/$rel"
  ( umask 077; /usr/bin/perl -e 'open(my $in, "<&=", $ARGV[0]) or die "fd $ARGV[0]: $!"; binmode $in; sysseek($in, 0, 0) or die "seek: $!";
      open(my $out, ">", $ARGV[1]) or die "$ARGV[1]: $!"; binmode $out; my $buf;
      while (my $n = sysread($in, $buf, 1 << 20)) { print $out $buf or die "write: $!" } close $out or die "close: $!"' \
      "${fds[$i]}" "$stage/$rel" ) || { echo "gala: cannot stage $rel" >&2; exit 1; }
  [ "$(stat -f %z "$stage/$rel")" = "$(stat -f %z "/dev/fd/${fds[$i]}")" ] || { echo "gala: staged $rel is incomplete" >&2; exit 1; }
  if [ "$(lower "${rel##*/}")" = "$(lower "$exe")" ]; then
    target="$stage/$rel"
    # raise the PE stack reserve to 16 MiB (eliminates Wine stack overflow crashes)
    lfanew=$(od -An -tu4 -j60 -N4 "$target" | tr -d ' ')
    if [ "$(head -c2 "$target")" = "MZ" ] && [ "$(od -An -tx2 -j$((lfanew + 24)) -N2 "$target" | tr -d ' ')" = "020b" ]; then
      off=$((lfanew + 24 + 72))
      cur=$(od -An -tu8 -j"$off" -N8 "$target" | tr -d ' ')
      [ "$cur" -lt 16777216 ] && printf '\000\000\000\001\000\000\000\000' | dd of="$target" bs=1 seek="$off" conv=notrunc 2>/dev/null
    fi
  fi
done
[ -n "$target" ] || { echo "gala: $exe was not among the decrypted files" >&2; exit 1; }

# ---- Shims and Native DXMT Metal DirectX 11 Libraries
tools_dir="$(cd "$(dirname "$0")" && pwd)"
wine_bin="${GALA_WINE:-${FLARIAL_WINE:-wine64}}"
export WINEPREFIX="${GALA_WINEPREFIX:-${FLARIAL_WINEPREFIX:-$WINEPREFIX}}"
d3d12_stub="${GALA_D3D12_STUB:-${FLARIAL_D3D12_STUB:-$tools_dir/d3d12.dll}}"
[ -f "$d3d12_stub" ] && { rm -f "$stage/d3d12.dll"; cp -f "$d3d12_stub" "$stage/d3d12.dll"; }
[ -f "$tools_dir/mcwinrt.dll" ] && cp -f "$tools_dir/mcwinrt.dll" "$stage/mcwinrt.dll"
if [ -n "$WINEPREFIX" ] && [ -d "$WINEPREFIX/drive_c/windows/system32" ]; then
  for shim in "mcwinrt.dll" "gala_vault.dll" "flarial_vault.dll" "GameInputRedist.dll"; do
    [ -f "$tools_dir/$shim" ] && cp -f "$tools_dir/$shim" "$WINEPREFIX/drive_c/windows/system32/$shim"
  done
  rm -f "$WINEPREFIX/drive_c/windows/system32/api-ms-win-core-psm-appnotify-l1-1-0.dll"
  wine_base="$(cd "$(dirname "$wine_bin")/.." 2>/dev/null && pwd)"
  wine_x64="$wine_base/lib/wine/x86_64-windows"
  for sysdll in "twinapi.appcore.dll" "windows.ui.core.textinput.dll" "windows.ui.dll" "windows.storage.dll" "windows.web.dll"; do
    [ -f "$wine_x64/$sysdll" ] && cp -f "$wine_x64/$sysdll" "$WINEPREFIX/drive_c/windows/system32/$sysdll"
  done
fi
[ -f "$tools_dir/xgameruntime.dll" ] && cp -f "$tools_dir/xgameruntime.dll" "$stage/xgameruntime.dll"
[ -f "$tools_dir/GameInputRedist.dll" ] && cp -f "$tools_dir/GameInputRedist.dll" "$stage/GameInputRedist.dll"
[ -f "$tools_dir/gala_vault.dll" ] && cp -f "$tools_dir/gala_vault.dll" "$stage/gala_vault.dll"
[ -f "$tools_dir/flarial_vault.dll" ] && cp -f "$tools_dir/flarial_vault.dll" "$stage/flarial_vault.dll"

# Copy DXMT libraries into stage if present (also installed in Wine prefix system32)
if [ -d "$tools_dir/dxmt" ]; then
  for dll in "$tools_dir/dxmt"/*.dll; do
    [ -f "$dll" ] && cp -f "$dll" "$stage/${dll##*/}"
  done
fi

# Ensure valid Xbox Bedrock xgr/auth.json (never overwrite or inject incompatible Xodus MSA tokens)
real_home="${GALA_REAL_HOME:-${FLARIAL_REAL_HOME:-$HOME}}"
default_bedrock_root="$real_home/Library/Application Support/GalaClient/bedrock-wine"
case "${WINEPREFIX:-}" in
    *"/GalaClient/Dev/bedrock-wine"*)
        default_bedrock_root="$real_home/Library/Application Support/GalaClient/Dev/bedrock-wine"
        ;;
esac
bedrock_root="${GALA_BEDROCK_ROOT:-$default_bedrock_root}"
xgr_backup="$bedrock_root/xgr_auth.json"
if [ -n "$WINEPREFIX" ] && [ -d "$WINEPREFIX/drive_c/users" ]; then
  /usr/bin/python3 - "$WINEPREFIX" "$real_home" "$xgr_backup" "${GALA_MSA_TOKEN_FILE:-}" << 'PYEOF' 2>/dev/null
import json, sys, os, glob

prefix, real_home, backup_path, tok_env = sys.argv[1:5]

def is_valid_xgr(data):
    return (
        isinstance(data, dict)
        and data.get("client_id") == "0000000048183522"
        and isinstance(data.get("msa_refresh_token"), str)
        and len(data.get("msa_refresh_token", "").strip()) > 0
    )

def load_valid(path):
    try:
        with open(path, "r") as f:
            d = json.load(f)
        if is_valid_xgr(d):
            return d
    except Exception:
        pass
    return None

candidates = []
for p in glob.glob(os.path.join(prefix, "drive_c", "users", "*", "AppData", "Roaming", "xgr", "auth.json")):
    if os.path.basename(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(p))))).lower() == "public":
        continue
    candidates.append(p)
candidates.append(backup_path)
for p in glob.glob(os.path.join(real_home, "Library", "Application Support", "Flarial", "macOS", "prefix", "drive_c", "users", "*", "AppData", "Roaming", "xgr", "auth.json")):
    candidates.append(p)
if tok_env:
    candidates.append(tok_env)

best_data = None
best_mtime = -1.0
for c in candidates:
    if c and os.path.isfile(c):
        d = load_valid(c)
        if d is not None:
            mt = os.path.getmtime(c)
            if mt > best_mtime:
                best_mtime = mt
                best_data = d

if best_data is not None:
    os.makedirs(os.path.dirname(backup_path), exist_ok=True)
    with open(backup_path, "w") as f:
        json.dump(best_data, f, indent=2)
    for udir in glob.glob(os.path.join(prefix, "drive_c", "users", "*")):
        if not os.path.isdir(udir) or os.path.basename(udir).lower() == "public":
            continue
        af = os.path.join(udir, "AppData", "Roaming", "xgr", "auth.json")
        if load_valid(af) is None:
            os.makedirs(os.path.dirname(af), exist_ok=True)
            with open(af, "w") as f:
                json.dump(best_data, f, indent=2)
PYEOF
fi

# Ensure Bedrock client assets use Gala purple glyph and logos
if [ -n "$WINEPREFIX" ] && [ -d "$WINEPREFIX/drive_c/users" ]; then
  for udir in "$WINEPREFIX/drive_c/users"/*; do
    [ -d "$udir" ] || continue
    for c_assets in "$udir/AppData/Local/Flarial/Client/assets" "$udir/AppData/Local/Gala/Client/assets"; do
      if [ -d "$c_assets" ]; then
        [ -f "$tools_dir/gala-glyph-4096.png" ] && cp -f "$tools_dir/gala-glyph-4096.png" "$c_assets/flarial-glyph_FF.png"
        if [ -f "$tools_dir/gala-logo-128.png" ]; then
          for l in "red-logo.png" "white-logo.png" "dev-logo.png" "supporter-logo.png" "gamer-logo.png" "partner-logo.png" "media-logo.png" "booster-logo.png"; do
            cp -f "$tools_dir/gala-logo-128.png" "$c_assets/$l"
          done
        fi
      fi
    done
  done
fi

unset WINE_DLL_FILE_MAP
ts "staged ${#fds[@]} decrypted file(s), $((bytes / 1048576)) MiB"

go_file="${GALA_GO_FILE:-${FLARIAL_GO_FILE:-}}"
if [ -n "$go_file" ]; then
  for ((i=0; i<18000; i++)); do [ -e "$go_file" ] && break; sleep 0.02; done
  [ -e "$go_file" ] || { echo "gala: launcher never signalled go" >&2; exit 1; }
  # shellcheck disable=SC1090
  . "$go_file"; rm -f "$go_file"
  ts "go received"
fi

export HOME="${GALA_REAL_HOME:-${FLARIAL_REAL_HOME:-$HOME}}"
unset GALA_REAL_HOME FLARIAL_REAL_HOME

# Enforce Whisky/Flarial macOS DirectX 11 / Metal DXMT + msync/esync + Wine prefix environment
export WINEPREFIX="${GALA_WINEPREFIX:-${FLARIAL_WINEPREFIX:-$WINEPREFIX}}"
export WINEARCH="win64"
export WINEDEBUG="${WINEDEBUG:--all}"
export WINEDLLOVERRIDES="d3d10core=n,b;d3d11=n,b;d3d12=n;dxgi=n,b;winemetal=b;mcwinrt=n,b;nvapi64=n;nvngx=n;winemenubuilder.exe=d"
export WINE_ENABLE_POSIX_SIGNALS="1"
export WINEMSYNC="1"
export WINEESYNC="1"
export WINEFSYNC="0"
export MTL_DEBUG_LAYER="0"
export DXMT_ENABLE_CAPTURE="0"
export DXMT_CONFIG="${DXMT_CONFIG:-d3d11.preferredMaxFrameRate=120;d3d11.ignoreMapFlagNoWait=1}"
export MVK_CONFIG_USE_METAL_ARGUMENT_BUFFERS="1"
export XGR_MODS="0"
export FLARIAL_WINE_NO_GAMEPAD="1"
export MICROSOFT_WINDOWSAPPRUNTIME_BOOTSTRAP_INITIALIZE_SHOWUI="0"
export MICROSOFT_WINDOWSAPPRUNTIME_BOOTSTRAP_INITIALIZE_FAILFAST="0"
export MICROSOFT_WINDOWSAPPRUNTIME_DEPLOYMENT_INITIALIZE_ONERRORSHOWUI="0"

wine_bin="${GALA_WINE:-${FLARIAL_WINE:-wine64}}"
cd "$stage" || exit 1
if [ -n "$GALA_LOG" ]; then
  "$wine_bin" "Z:${target//\//\\}" >> "$GALA_LOG" 2>&1 &
else
  "$wine_bin" "Z:${target//\//\\}" &
fi
wine_pid=$!
wait "$wine_pid"; code=$?
ts "wine exited ($code)"
# Flush wineserver cleanly (bounded to 5s so helper daemons never hang launcher exit)
if [ -x "${wine_bin%/*}/wineserver" ]; then
  "${wine_bin%/*}/wineserver" -w 2>/dev/null &
  ws_pid=$!
  for ((i=0; i<25; i++)); do kill -0 "$ws_pid" 2>/dev/null || break; sleep 0.2; done
  kill "$ws_pid" 2>/dev/null || true
else
  sleep 1
fi
# Persist any fresh valid Xbox xgr/auth.json from Wine prefix back to backup
if [ -n "$WINEPREFIX" ] && [ -d "$WINEPREFIX/drive_c/users" ] && [ -n "${xgr_backup:-}" ]; then
  /usr/bin/python3 - "$WINEPREFIX" "$xgr_backup" << 'PYEOF' 2>/dev/null
import json, sys, os, glob
prefix, backup_path = sys.argv[1:3]
best_data, best_mtime = None, -1.0
for p in glob.glob(os.path.join(prefix, "drive_c", "users", "*", "AppData", "Roaming", "xgr", "auth.json")):
    try:
        with open(p, "r") as f:
            d = json.load(f)
        if d.get("client_id") == "0000000048183522" and isinstance(d.get("msa_refresh_token"), str) and d["msa_refresh_token"].strip():
            mt = os.path.getmtime(p)
            if mt > best_mtime:
                best_mtime, best_data = mt, d
    except Exception:
        pass
if best_data is not None:
    os.makedirs(os.path.dirname(backup_path), exist_ok=True)
    with open(backup_path, "w") as f:
        json.dump(best_data, f, indent=2)
PYEOF
fi
ts "wine cleanup complete ($code)"
exit "$code"
