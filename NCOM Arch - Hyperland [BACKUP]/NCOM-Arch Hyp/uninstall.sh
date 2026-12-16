#!/usr/bin/env bash
# NCOM Arch — Clean, safe uninstaller.
# Removes ONLY NCOM Arch's managed lines and files. Preserves all user edits to
# hyprland.lua, preserves Noctalia, and NEVER deletes existing backup files.

set -euo pipefail

ASSUME_YES=0
NO_RELOAD=0
DRY_RUN=0

# --- Warm NCOM Arch Palette (ZERO blue, purple, or indigo) ---
USE_COLOR=0
TRUECOLOR=0
if [[ -t 1 && -z "${NO_COLOR:-}" && "${TERM:-dumb}" != "dumb" ]]; then
    USE_COLOR=1
    if [[ "${COLORTERM:-}" == "truecolor" || "${COLORTERM:-}" == "24bit" ]]; then
        TRUECOLOR=1
    fi
fi

if [[ "$USE_COLOR" -eq 1 && "$TRUECOLOR" -eq 1 ]]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_ACCENT=$'\033[38;2;232;80;2m'
    C_BADGE=$'\033[48;2;232;80;2m\033[38;2;17;17;17m\033[1m'
    C_INK=$'\033[38;2;242;237;230m'
    C_MUTED=$'\033[38;2;168;160;150m'
    C_OK=$'\033[38;2;126;178;126m'
    C_WARN=$'\033[38;2;224;164;68m'
    C_ERR=$'\033[38;2;214;84;68m'
elif [[ "$USE_COLOR" -eq 1 ]]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_ACCENT=$'\033[33m'
    C_BADGE=$'\033[43;30;1m'
    C_INK=$'\033[37m'
    C_MUTED=$'\033[90m'
    C_OK=$'\033[32m'
    C_WARN=$'\033[33m'
    C_ERR=$'\033[31m'
else
    C_RESET=""
    C_BOLD=""
    C_ACCENT=""
    C_BADGE=""
    C_INK=""
    C_MUTED=""
    C_OK=""
    C_WARN=""
    C_ERR=""
fi

usage() {
    cat <<'USAGE'
NCOM Arch Uninstaller

Usage:
  ./uninstall.sh [OPTIONS]

Options:
  -y, --yes       Non-interactive uninstall
  --no-reload     Remove NCOM Arch files and disable services without reloading Hyprland
  --dry-run       Show what would be removed/restored without changing any files
  -h, --help      Show this help message
USAGE
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -y|--yes)
            ASSUME_YES=1
            shift
            ;;
        --no-reload)
            NO_RELOAD=1
            shift
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            printf '%sError:%s unknown option: %s\n' "$C_ERR" "$C_RESET" "$1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    printf '%sError:%s run uninstall.sh as your normal user (no sudo required)\n' "$C_ERR" "$C_RESET" >&2
    exit 1
fi

step()  { printf '\n%s▸%s %s%s%s\n' "$C_ACCENT" "$C_RESET" "$C_BOLD" "$*" "$C_RESET"; }
ok()    { printf '  %s[OK]%s   %s\n' "$C_OK" "$C_RESET" "$*"; }
warn()  { printf '  %s[WARN]%s %s\n' "$C_WARN" "$C_RESET" "$*"; }
info()  { printf '  %s[INFO]%s %s\n' "$C_MUTED" "$C_RESET" "$*"; }
err()   { printf '  %s[ERR]%s  %s\n' "$C_ERR" "$C_RESET" "$*" >&2; }

printf '\n'
printf '  %s NCOM ARCH %s  %sClean Uninstaller%s\n' "$C_BADGE" "$C_RESET" "$C_INK" "$C_RESET"
printf '  %s────────────────────────────────────────────────────────────────%s\n\n' "$C_MUTED" "$C_RESET"

CONFIG_HOME="${XDG_CONFIG_HOME:-${HOME}/.config}"
STATE_HOME="${XDG_STATE_HOME:-${HOME}/.local/state}"
HYPR_DIR="${CONFIG_HOME}/hypr"
HYPR_CONF="${HYPR_DIR}/hyprland.lua"
HYPR_MODULE_DST="${HYPR_DIR}/ncom-arch.lua"
SYSTEMD_USER_DIR="${CONFIG_HOME}/systemd/user"
STATE_DIR="${STATE_HOME}/ncom-arch"
MANIFEST_PATH="${STATE_DIR}/install-manifest.json"
LOCK_FILE="${STATE_DIR}/installer.lock"
DEFAULT_BIN_DIR="${HOME}/.local/bin"

BIN_MODE="user"
BIN_DIR="$DEFAULT_BIN_DIR"
if [[ -f "$MANIFEST_PATH" ]]; then
    read_meta="$(python3 - "$MANIFEST_PATH" <<'PY'
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    m = json.load(f)
print(m.get("bin_mode", "user"))
print(m.get("bin_dir", ""))
PY
)"
    BIN_MODE="$(sed -n '1p' <<< "$read_meta")"
    manifest_bin_dir="$(sed -n '2p' <<< "$read_meta")"
    if [[ -n "$manifest_bin_dir" ]]; then
        BIN_DIR="$manifest_bin_dir"
    fi
fi

step "Uninstall plan"
info "Hyprland config: strip ONLY the NCOM-ARCH managed block from ${HYPR_CONF}"
info "Hyprland module: remove (or restore pre-existing) ${HYPR_MODULE_DST}"
info "Systemd units:   stop, disable, and remove user units in ${SYSTEMD_USER_DIR}"
if [[ "$BIN_MODE" == "user" && "$BIN_DIR" != "/usr/bin" ]]; then
    info "User binaries:   remove (or restore pre-existing) in ${BIN_DIR}"
else
    info "System binaries: /usr/bin managed by pacman (left intact; remove via pacman -R ncom-arch-hyprland)"
fi
info "Preserved:       all user edits in hyprland.lua, Noctalia, and all backup files"

if [[ "$DRY_RUN" -eq 1 ]]; then
    step "Dry run complete"
    ok "No files or services were modified."
    exit 0
fi

if [[ "$ASSUME_YES" -ne 1 ]]; then
    printf '\n  Proceed with removing NCOM Arch? [y/N] '
    read -r reply || reply=""
    case "$reply" in
        y|Y|yes|YES) ;;
        *)
            info "Cancelled by user. Nothing was modified."
            exit 0
            ;;
    esac
fi

mkdir -p "$STATE_DIR"
exec 9>"$LOCK_FILE"
if ! flock -w 10 9; then
    err "Another NCOM Arch install/uninstall is already running (${LOCK_FILE})."
    exit 1
fi

step "Stopping and disabling user services"
if command -v systemctl >/dev/null 2>&1; then
    systemctl --user stop ncom-overlay.service ncom-hyprland.service >/dev/null 2>&1 || true
    systemctl --user disable ncom-overlay.service ncom-hyprland.service >/dev/null 2>&1 || true
    ok "Stopped and disabled ncom-overlay.service and ncom-hyprland.service"
else
    info "systemctl not available; skipping service stop/disable"
fi

step "Removing managed block from hyprland.lua"
if [[ -f "$HYPR_CONF" ]]; then
    removed_flag="$(python3 - "$HYPR_CONF" <<'PY'
import os, re, stat, sys, tempfile

conf_path = sys.argv[1]
START = "-- >>> NCOM-ARCH MANAGED START >>>"
END = "-- <<< NCOM-ARCH MANAGED END <<<"

mode = stat.S_IMODE(os.stat(conf_path).st_mode)
with open(conf_path, "r", encoding="utf-8") as f:
    text = f.read()

pattern = re.compile(
    r'\n?' + re.escape(START) + r'.*?' + re.escape(END) + r'\n?',
    re.DOTALL,
)
new_text, count = pattern.subn("\n", text)
if count > 0:
    new_text = re.sub(r'\n{3,}', '\n\n', new_text)
    if new_text.strip() == "":
        new_text = ""
    elif not new_text.endswith("\n"):
        new_text += "\n"
    fd, tmp = tempfile.mkstemp(prefix=".ncom-uninst.", dir=os.path.dirname(conf_path))
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            f.write(new_text)
        os.chmod(tmp, mode)
        os.replace(tmp, conf_path)
    except Exception:
        if os.path.exists(tmp):
            os.unlink(tmp)
        raise
    print("removed")
else:
    print("absent")
PY
)"
    if [[ "$removed_flag" == "removed" ]]; then
        ok "Removed NCOM-ARCH managed block from ${HYPR_CONF} (all user edits preserved)"
    else
        info "No NCOM-ARCH managed block found in ${HYPR_CONF}"
    fi
else
    info "${HYPR_CONF} does not exist"
fi

step "Removing or restoring managed files"
python3 - "$MANIFEST_PATH" "$HYPR_CONF" "$HYPR_MODULE_DST" "$SYSTEMD_USER_DIR" "$BIN_MODE" "$BIN_DIR" <<'PY'
import json, os, shutil, sys, tempfile

manifest_path, hypr_conf, hypr_mod, systemd_dir, bin_mode, bin_dir = sys.argv[1:7]

snap_dir = None
snap_by_target = {}
if os.path.isfile(manifest_path):
    with open(manifest_path, "r", encoding="utf-8") as f:
        m = json.load(f)
    snap_dir = m.get("origin_snapshot_dir") or m.get("snapshot_dir")
    for entry in m.get("origin_snapshot_files") or m.get("snapshot_files", []):
        snap_by_target[entry["target"]] = entry

targets = [
    hypr_mod,
    os.path.join(systemd_dir, "ncom-hyprland.service"),
    os.path.join(systemd_dir, "ncom-overlay.service"),
]
if bin_mode == "user" and os.path.normpath(bin_dir) != "/usr/bin":
    targets.extend([
        os.path.join(bin_dir, "ncom-hyprland"),
        os.path.join(bin_dir, "ncom-overlay"),
        os.path.join(bin_dir, "ncom-arch-session-start"),
    ])

for target in targets:
    # Never overwrite hyprland.lua from snapshot during uninstall (user edits must survive!).
    if os.path.normpath(target) == os.path.normpath(hypr_conf):
        continue
    entry = snap_by_target.get(target)
    if entry and entry.get("existed") and entry.get("snapshot_rel") and snap_dir:
        src = os.path.join(snap_dir, entry["snapshot_rel"])
        if os.path.isfile(src):
            os.makedirs(os.path.dirname(target), exist_ok=True)
            fd, tmp = tempfile.mkstemp(prefix=".ncom-restore.", dir=os.path.dirname(target))
            os.close(fd)
            shutil.copy2(src, tmp)
            os.replace(tmp, target)
            print(f"RESTORED\t{target}")
            continue
    if os.path.lexists(target):
        os.unlink(target)
        print(f"REMOVED\t{target}")
PY

rm -f "$MANIFEST_PATH"

if command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload >/dev/null 2>&1 || true
    ok "Reloaded systemd user manager"
fi

if [[ "$NO_RELOAD" -eq 0 ]] && command -v hyprctl >/dev/null 2>&1; then
    runtime_dir="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
    his="${HYPRLAND_INSTANCE_SIGNATURE:-}"
    if [[ -z "$his" && -d "${runtime_dir}/hypr" ]]; then
        his="$(XDG_RUNTIME_DIR="$runtime_dir" python3 - <<'PY' 2>/dev/null || true
import json, os, subprocess
try:
    p = subprocess.run(["hyprctl", "instances", "-j"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, timeout=3, check=False)
    if p.returncode == 0 and p.stdout.strip():
        arr = json.loads(p.stdout)
        if isinstance(arr, list) and arr:
            arr.sort(key=lambda x: int(x.get("time", 0)), reverse=True)
            print(arr[0].get("instance", ""))
except Exception:
    pass
PY
)"
    fi
    if [[ -n "$his" && -d "${runtime_dir}/hypr/${his}" ]]; then
        step "Reloading Hyprland"
        if XDG_RUNTIME_DIR="$runtime_dir" HYPRLAND_INSTANCE_SIGNATURE="$his" hyprctl reload config-only >/dev/null 2>&1; then
            cfg_err="$(XDG_RUNTIME_DIR="$runtime_dir" HYPRLAND_INSTANCE_SIGNATURE="$his" hyprctl configerrors 2>&1 || true)"
            if [[ -z "$(printf '%s' "$cfg_err" | tr -d '[:space:]')" ]]; then
                ok "Hyprland reloaded cleanly with 0 config errors"
            else
                warn "Hyprland reported config errors after reload:"
                printf '%s\n' "$cfg_err" >&2
            fi
        else
            warn "hyprctl reload failed (you may reload manually with: hyprctl reload config-only)"
        fi
    else
        info "No active Hyprland session detected; skipping reload"
    fi
elif [[ "$NO_RELOAD" -eq 1 ]]; then
    info "Skipped Hyprland reload (--no-reload)"
fi

step "Uninstall complete"
ok "NCOM Arch has been removed cleanly."
ok "Noctalia and all backup files (.backup, .ncom-backup, .pre-ncom-installer.bak, ${STATE_DIR}/backups/) were preserved."
if [[ "$BIN_MODE" == "system" ]]; then
    info "If installed via pacman, remove the system package with: sudo pacman -R ncom-arch-hyprland"
fi
printf '\n'
