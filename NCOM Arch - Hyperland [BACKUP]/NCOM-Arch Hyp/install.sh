#!/usr/bin/env bash
# NCOM Arch — Product-grade, reversible installer for Arch Linux + Hyprland + Noctalia.
# Preserves Noctalia, creates persistent backups, performs atomic writes, locks against
# concurrent runs, and automatically rolls back on any build, config, or service failure.

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

ASSUME_YES=0
NO_RELOAD=0
DRY_RUN=0
USE_SYSTEM=0
SKIP_BUILD=0
CUSTOM_BIN_DIR=""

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
NCOM Arch Installer (Arch Linux · Hyprland 0.57+ · Noctalia)

Usage:
  ./install.sh [OPTIONS]

Options:
  -y, --yes         Non-interactive install (skip confirmation prompt)
  --no-reload       Install files and enable user services for next login/reboot,
                    without reloading Hyprland or restarting running services now
  --dry-run         Run preflight checks and print the exact install plan without
                    building or modifying any files, config, or services
  --use-system      Use system-packaged binaries in /usr/bin (from ncom-arch-hyprland
                    Arch package) instead of building with cargo into ~/.local/bin
  --skip-build      Install pre-built target/release binaries without invoking cargo
  --bin-dir <dir>   Override user binary install directory (default: ~/.local/bin)
  -h, --help        Show this help message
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
        --use-system)
            USE_SYSTEM=1
            shift
            ;;
        --skip-build)
            SKIP_BUILD=1
            shift
            ;;
        --bin-dir)
            if [[ $# -lt 2 ]]; then
                printf '%sError:%s --bin-dir requires a path\n' "$C_ERR" "$C_RESET" >&2
                exit 2
            fi
            CUSTOM_BIN_DIR="$2"
            shift 2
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

if [[ "$USE_SYSTEM" -eq 1 && -n "$CUSTOM_BIN_DIR" ]]; then
    printf '%sError:%s --use-system and --bin-dir cannot be combined\n' "$C_ERR" "$C_RESET" >&2
    exit 2
fi

if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    printf '%sError:%s run install.sh as your normal user (no sudo required)\n' "$C_ERR" "$C_RESET" >&2
    exit 1
fi

step()  { printf '\n%s▸%s %s%s%s\n' "$C_ACCENT" "$C_RESET" "$C_BOLD" "$*" "$C_RESET"; }
ok()    { printf '  %s[OK]%s   %s\n' "$C_OK" "$C_RESET" "$*"; }
warn()  { printf '  %s[WARN]%s %s\n' "$C_WARN" "$C_RESET" "$*"; }
info()  { printf '  %s[INFO]%s %s\n' "$C_MUTED" "$C_RESET" "$*"; }
err()   { printf '  %s[ERR]%s  %s\n' "$C_ERR" "$C_RESET" "$*" >&2; }

print_banner() {
    printf '\n'
    printf '  %s NCOM ARCH %s  %sAdaptive Glass Window System for Hyprland + Noctalia%s\n' \
        "$C_BADGE" "$C_RESET" "$C_INK" "$C_RESET"
    printf '  %s────────────────────────────────────────────────────────────────%s\n' \
        "$C_MUTED" "$C_RESET"
    printf '  %s24px Glass · Hover Resize Arc · Native Liquid Glass · Reversible%s\n\n' \
        "$C_MUTED" "$C_RESET"
}

# --- Paths ---
CONFIG_HOME="${XDG_CONFIG_HOME:-${HOME}/.config}"
STATE_HOME="${XDG_STATE_HOME:-${HOME}/.local/state}"
HYPR_DIR="${CONFIG_HOME}/hypr"
HYPR_CONF="${HYPR_DIR}/hyprland.lua"
HYPR_MODULE_DST="${HYPR_DIR}/ncom-arch.lua"
HYPR_PRE_BAK="${HYPR_DIR}/hyprland.lua.pre-ncom-installer.bak"
SYSTEMD_USER_DIR="${CONFIG_HOME}/systemd/user"
STATE_DIR="${STATE_HOME}/ncom-arch"
MANIFEST_PATH="${STATE_DIR}/install-manifest.json"
LOCK_FILE="${STATE_DIR}/installer.lock"

if [[ "$USE_SYSTEM" -eq 1 ]]; then
    BIN_MODE="system"
    BIN_DIR="/usr/bin"
else
    BIN_MODE="user"
    BIN_DIR="${CUSTOM_BIN_DIR:-${HOME}/.local/bin}"
fi

# Locate source artifacts (supports both repo checkout and /usr/share/ncom-arch-hyprland)
LUA_SRC=""
if [[ -f "${SCRIPT_DIR}/linux/hyprland/ncom-arch.lua" ]]; then
    LUA_SRC="${SCRIPT_DIR}/linux/hyprland/ncom-arch.lua"
elif [[ -f "${SCRIPT_DIR}/hyprland/ncom-arch.lua" ]]; then
    LUA_SRC="${SCRIPT_DIR}/hyprland/ncom-arch.lua"
fi

UNIT_BRIDGE_SRC=""
if [[ -f "${SCRIPT_DIR}/linux/systemd/ncom-hyprland.service" ]]; then
    UNIT_BRIDGE_SRC="${SCRIPT_DIR}/linux/systemd/ncom-hyprland.service"
elif [[ -f "${SCRIPT_DIR}/systemd/ncom-hyprland.service" ]]; then
    UNIT_BRIDGE_SRC="${SCRIPT_DIR}/systemd/ncom-hyprland.service"
elif [[ -f "/usr/lib/systemd/user/ncom-hyprland.service" ]]; then
    UNIT_BRIDGE_SRC="/usr/lib/systemd/user/ncom-hyprland.service"
fi

UNIT_OVERLAY_SRC=""
if [[ -f "${SCRIPT_DIR}/linux/systemd/ncom-overlay.service" ]]; then
    UNIT_OVERLAY_SRC="${SCRIPT_DIR}/linux/systemd/ncom-overlay.service"
elif [[ -f "${SCRIPT_DIR}/systemd/ncom-overlay.service" ]]; then
    UNIT_OVERLAY_SRC="${SCRIPT_DIR}/systemd/ncom-overlay.service"
elif [[ -f "/usr/lib/systemd/user/ncom-overlay.service" ]]; then
    UNIT_OVERLAY_SRC="/usr/lib/systemd/user/ncom-overlay.service"
fi

HELPER_SRC=""
if [[ -f "${SCRIPT_DIR}/linux/bin/ncom-arch-session-start" ]]; then
    HELPER_SRC="${SCRIPT_DIR}/linux/bin/ncom-arch-session-start"
elif [[ -f "/usr/bin/ncom-arch-session-start" ]]; then
    HELPER_SRC="/usr/bin/ncom-arch-session-start"
fi

# --- Atomic file helpers ---
atomic_copy() {
    local src="$1"
    local dst="$2"
    local mode="$3"
    local dir tmp
    dir="$(dirname -- "$dst")"
    mkdir -p "$dir"
    tmp="$(mktemp "${dir}/.ncom-tmp.XXXXXX")"
    cp -p "$src" "$tmp"
    chmod "$mode" "$tmp"
    mv -f "$tmp" "$dst"
}

atomic_write_rendered_unit() {
    local src="$1"
    local dst="$2"
    local bindir="$3"
    local dir tmp
    dir="$(dirname -- "$dst")"
    mkdir -p "$dir"
    tmp="$(mktemp "${dir}/.ncom-unit.XXXXXX")"
    python3 - "$src" "$tmp" "$bindir" <<'PY'
import sys
src, dst, bindir = sys.argv[1], sys.argv[2], sys.argv[3].rstrip("/")
with open(src, "r", encoding="utf-8") as f:
    content = f.read()
for name in ("ncom-arch-session-start", "ncom-hyprland", "ncom-overlay"):
    content = content.replace(f"/usr/bin/{name}", f"{bindir}/{name}")
with open(dst, "w", encoding="utf-8") as f:
    f.write(content)
PY
    chmod 0644 "$tmp"
    mv -f "$tmp" "$dst"
}

# --- Rollback state ---
MUTATED=0
HYPR_RELOADED=0
SNAPSHOT_DIR=""
SNAPSHOT_META=""
LIVE_SESSION=0
SESSION_HIS=""
SESSION_WD=""
SESSION_RUNTIME="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
PRE_BRIDGE_ACTIVE=0
PRE_OVERLAY_ACTIVE=0

detect_live_session() {
    local helper_probe="${HELPER_SRC:-}"
    if [[ -n "$helper_probe" && -x "$helper_probe" ]]; then
        local out
        if out="$(NCOM_SESSION_WAIT_SECS=1 "$helper_probe" --check-env 2>/dev/null)"; then
            LIVE_SESSION=1
            SESSION_RUNTIME="$(awk -F= '$1=="XDG_RUNTIME_DIR"{print $2}' <<< "$out")"
            SESSION_HIS="$(awk -F= '$1=="HYPRLAND_INSTANCE_SIGNATURE"{print $2}' <<< "$out")"
            SESSION_WD="$(awk -F= '$1=="WAYLAND_DISPLAY"{print $2}' <<< "$out")"
            return 0
        fi
    fi
    LIVE_SESSION=0
    return 1
}

run_hyprctl() {
    XDG_RUNTIME_DIR="$SESSION_RUNTIME" \
    HYPRLAND_INSTANCE_SIGNATURE="$SESSION_HIS" \
    WAYLAND_DISPLAY="$SESSION_WD" \
    hyprctl "$@"
}

rollback_install() {
    local reason="${1:-unexpected failure}"
    if [[ "$MUTATED" -ne 1 ]]; then
        return 0
    fi
    MUTATED=0
    printf '\n' >&2
    err "Install failed (${reason}). Rolling back all changes cleanly..."

    if [[ -n "$SNAPSHOT_META" && -f "$SNAPSHOT_META" ]]; then
        python3 - "$SNAPSHOT_META" "$SNAPSHOT_DIR" <<'PY' || true
import json, os, shutil, sys, tempfile

meta_path, snap_dir = sys.argv[1], sys.argv[2]
with open(meta_path, "r", encoding="utf-8") as f:
    meta = json.load(f)

for entry in meta.get("files", []):
    target = entry["target"]
    existed = entry["existed"]
    snap_rel = entry.get("snapshot_rel")
    if existed and snap_rel:
        src = os.path.join(snap_dir, snap_rel)
        if os.path.exists(src):
            os.makedirs(os.path.dirname(target), exist_ok=True)
            fd, tmp = tempfile.mkstemp(prefix=".ncom-rb.", dir=os.path.dirname(target))
            os.close(fd)
            shutil.copy2(src, tmp)
            os.replace(tmp, target)
    elif not existed:
        if os.path.lexists(target):
            os.unlink(target)
PY
    fi

    if command -v systemctl >/dev/null 2>&1; then
        systemctl --user daemon-reload >/dev/null 2>&1 || true
        if [[ "$PRE_OVERLAY_ACTIVE" -eq 0 ]]; then
            systemctl --user stop ncom-overlay.service >/dev/null 2>&1 || true
            systemctl --user disable ncom-overlay.service >/dev/null 2>&1 || true
        fi
        if [[ "$PRE_BRIDGE_ACTIVE" -eq 0 ]]; then
            systemctl --user stop ncom-hyprland.service >/dev/null 2>&1 || true
            systemctl --user disable ncom-hyprland.service >/dev/null 2>&1 || true
        fi
    fi

    if [[ "$HYPR_RELOADED" -eq 1 && "$LIVE_SESSION" -eq 1 ]] && command -v hyprctl >/dev/null 2>&1; then
        run_hyprctl reload config-only >/dev/null 2>&1 || true
    fi

    err "Rollback complete. Your previous Hyprland and Noctalia setup has been restored."
    if [[ -n "$SNAPSHOT_DIR" ]]; then
        err "Snapshot preserved at: ${SNAPSHOT_DIR}"
    fi
}

on_error() {
    local line="$1"
    local code="$2"
    trap - ERR
    rollback_install "command exited with status ${code} at line ${line}"
    exit "$code"
}

print_banner

# --- Preflight Checks ---
step "Preflight checks"
PREFLIGHT_FAIL=0

for tool in python3 install; do
    if command -v "$tool" >/dev/null 2>&1; then
        ok "Found ${tool} ($(command -v "$tool"))"
    else
        err "Missing required tool: ${tool}"
        PREFLIGHT_FAIL=1
    fi
done

if command -v hyprctl >/dev/null 2>&1; then
    ok "Found hyprctl ($(command -v hyprctl))"
else
    warn "hyprctl not found in PATH (live Hyprland reload will be skipped)"
fi

if command -v systemctl >/dev/null 2>&1; then
    ok "Found systemctl ($(command -v systemctl))"
else
    warn "systemctl not found in PATH (systemd user units will be staged only)"
fi

if [[ -n "$LUA_SRC" ]]; then
    ok "Hyprland module source: ${LUA_SRC}"
else
    err "Missing linux/hyprland/ncom-arch.lua"
    PREFLIGHT_FAIL=1
fi

if [[ -n "$UNIT_BRIDGE_SRC" && -n "$UNIT_OVERLAY_SRC" ]]; then
    ok "Systemd unit templates found"
else
    err "Missing linux/systemd/ncom-{hyprland,overlay}.service"
    PREFLIGHT_FAIL=1
fi

if [[ -n "$HELPER_SRC" && -x "$HELPER_SRC" ]]; then
    ok "Session helper: ${HELPER_SRC}"
else
    err "Missing executable linux/bin/ncom-arch-session-start"
    PREFLIGHT_FAIL=1
fi

if [[ "$USE_SYSTEM" -eq 1 ]]; then
    for bin_name in ncom-hyprland ncom-overlay ncom-arch-session-start; do
        if [[ -x "/usr/bin/${bin_name}" ]]; then
            ok "System binary ready: /usr/bin/${bin_name}"
        else
            err "Missing packaged system binary: /usr/bin/${bin_name} (install ncom-arch-hyprland package first)"
            PREFLIGHT_FAIL=1
        fi
    done
elif [[ "$SKIP_BUILD" -eq 1 ]]; then
    for bin_name in ncom-hyprland ncom-overlay; do
        if [[ -x "${SCRIPT_DIR}/target/release/${bin_name}" ]]; then
            ok "Prebuilt binary ready: ${SCRIPT_DIR}/target/release/${bin_name}"
        else
            err "Missing prebuilt binary: ${SCRIPT_DIR}/target/release/${bin_name}"
            PREFLIGHT_FAIL=1
        fi
    done
else
    if [[ ! -f "${SCRIPT_DIR}/Cargo.toml" ]]; then
        err "Cargo.toml not found in ${SCRIPT_DIR} (use --use-system when running from an Arch package)"
        PREFLIGHT_FAIL=1
    elif ! command -v cargo >/dev/null 2>&1; then
        err "Missing cargo in PATH (install rust/cargo or use --use-system)"
        PREFLIGHT_FAIL=1
    else
        ok "Rust toolchain: $(cargo --version)"
    fi
fi

if [[ -f "$HYPR_CONF" ]]; then
    ok "Hyprland Lua config: ${HYPR_CONF}"
else
    warn "No existing ${HYPR_CONF}; installer will create a minimal config loading ncom-arch"
fi

if [[ -f "${HOME}/.local/state/noctalia/settings.toml" ]] || command -v noctalia >/dev/null 2>&1; then
    ok "Noctalia detected — preserved completely untouched"
fi

if detect_live_session; then
    ok "Active Hyprland session detected (${SESSION_WD})"
else
    info "No active Hyprland session detected (files and reboot units will still be staged cleanly)"
fi

if [[ "$PREFLIGHT_FAIL" -ne 0 ]]; then
    err "Preflight failed; nothing was modified."
    exit 1
fi

# --- Install Plan Summary ---
step "Install plan"
info "Binary mode:     ${BIN_MODE} (${BIN_DIR})"
info "Hyprland module: ${HYPR_MODULE_DST}"
info "Hyprland config: ${HYPR_CONF} (adds idempotent managed require(\"ncom-arch\") block)"
info "Systemd units:   ${SYSTEMD_USER_DIR}/ncom-{hyprland,overlay}.service"
info "Backup storage:  ${STATE_DIR}/backups/<timestamp>/ (+ one-time .pre-ncom-installer.bak)"
if [[ "$NO_RELOAD" -eq 1 ]]; then
    info "Live reload:     DISABLED (--no-reload; services enabled for future logins/reboots)"
elif [[ "$LIVE_SESSION" -eq 1 ]]; then
    info "Live reload:     ENABLED (hyprctl reload config-only + ordered bridge→overlay restart)"
else
    info "Live reload:     DEFERRED (no active Hyprland session; ready for next login/reboot)"
fi

if [[ "$DRY_RUN" -eq 1 ]]; then
    step "Dry run complete"
    ok "Preflight passed. No files, builds, Hyprland configs, or systemd units were changed."
    exit 0
fi

if [[ "$ASSUME_YES" -ne 1 ]]; then
    printf '\n  Proceed with NCOM Arch installation? [Y/n] '
    read -r reply || reply=""
    case "$reply" in
        ""|y|Y|yes|YES) ;;
        *)
            info "Cancelled by user. Nothing was modified."
            exit 0
            ;;
    esac
fi

# --- Acquire Lock ---
mkdir -p "$STATE_DIR"
exec 9>"$LOCK_FILE"
if ! flock -w 10 9; then
    err "Another NCOM Arch install/uninstall is already running (${LOCK_FILE})."
    exit 1
fi

# Capture pre-install service active states for accurate rollback
if command -v systemctl >/dev/null 2>&1; then
    systemctl --user is-active --quiet ncom-hyprland.service 2>/dev/null && PRE_BRIDGE_ACTIVE=1 || PRE_BRIDGE_ACTIVE=0
    systemctl --user is-active --quiet ncom-overlay.service 2>/dev/null && PRE_OVERLAY_ACTIVE=1 || PRE_OVERLAY_ACTIVE=0
fi

# --- Build Rust Workspace Binaries (before mutating user config) ---
if [[ "$USE_SYSTEM" -eq 0 && "$SKIP_BUILD" -eq 0 ]]; then
    step "Building ncom-hyprland and ncom-overlay (release)"
    (
        cd "$SCRIPT_DIR"
        cargo build --release -p ncom-hyprland -p ncom-overlay
    )
    for bin_name in ncom-hyprland ncom-overlay; do
        if [[ ! -x "${SCRIPT_DIR}/target/release/${bin_name}" ]]; then
            err "Build finished but target/release/${bin_name} was not produced"
            exit 1
        fi
    done
    ok "Compiled target/release/ncom-hyprland and target/release/ncom-overlay"
fi

# --- Create Persistent Backups ---
step "Creating persistent backups"
STAMP="$(date +%Y%m%d-%H%M%S)"
SNAPSHOT_DIR="${STATE_DIR}/backups/${STAMP}"
mkdir -p "$SNAPSHOT_DIR"
SNAPSHOT_META="${SNAPSHOT_DIR}/snapshot-meta.json"

# One-time .pre-ncom-installer.bak (NEVER overwrites existing backups!)
if [[ -f "$HYPR_CONF" ]]; then
    if [[ ! -e "$HYPR_PRE_BAK" ]]; then
        atomic_copy "$HYPR_CONF" "$HYPR_PRE_BAK" "$(stat -c '%a' "$HYPR_CONF")"
        ok "Created one-time backup: ${HYPR_PRE_BAK}"
    else
        info "Preserving existing ${HYPR_PRE_BAK} (never overwritten)"
    fi
fi

# Build snapshot of every path we may touch so rollback & uninstall are exact
MANAGED_PATHS=(
    "$HYPR_CONF"
    "$HYPR_MODULE_DST"
    "${SYSTEMD_USER_DIR}/ncom-hyprland.service"
    "${SYSTEMD_USER_DIR}/ncom-overlay.service"
    "$MANIFEST_PATH"
)
if [[ "$BIN_MODE" == "user" ]]; then
    MANAGED_PATHS+=(
        "${BIN_DIR}/ncom-hyprland"
        "${BIN_DIR}/ncom-overlay"
        "${BIN_DIR}/ncom-arch-session-start"
    )
fi

python3 - "$SNAPSHOT_DIR" "$SNAPSHOT_META" "${MANAGED_PATHS[@]}" <<'PY'
import json, os, shutil, sys

snap_dir = sys.argv[1]
meta_path = sys.argv[2]
targets = sys.argv[3:]

records = []
for idx, target in enumerate(targets):
    existed = os.path.lexists(target)
    snap_rel = None
    if existed and os.path.isfile(target):
        base = os.path.basename(target)
        snap_rel = f"{idx:02d}_{base}"
        shutil.copy2(target, os.path.join(snap_dir, snap_rel))
    records.append({
        "target": target,
        "existed": existed,
        "snapshot_rel": snap_rel,
    })

with open(meta_path, "w", encoding="utf-8") as f:
    json.dump({"files": records}, f, indent=2)
PY
ok "Persistent snapshot saved to ${SNAPSHOT_DIR}"

# Enable automatic rollback from this point forward
trap 'on_error "$LINENO" "$?"' ERR
MUTATED=1

# --- Install Managed Files Atomically ---
step "Installing NCOM Arch files"

if [[ "$BIN_MODE" == "user" ]]; then
    atomic_copy "${SCRIPT_DIR}/target/release/ncom-hyprland" "${BIN_DIR}/ncom-hyprland" 0755
    atomic_copy "${SCRIPT_DIR}/target/release/ncom-overlay" "${BIN_DIR}/ncom-overlay" 0755
    atomic_copy "$HELPER_SRC" "${BIN_DIR}/ncom-arch-session-start" 0755
    ok "Installed binaries into ${BIN_DIR}"
else
    ok "Using packaged binaries in /usr/bin"
fi

atomic_copy "$LUA_SRC" "$HYPR_MODULE_DST" 0644
ok "Installed Hyprland Liquid Glass module: ${HYPR_MODULE_DST}"

# Idempotently insert managed require("ncom-arch") block into hyprland.lua
mkdir -p "$HYPR_DIR"
python3 - "$HYPR_CONF" <<'PY'
import os, re, stat, sys, tempfile

conf_path = sys.argv[1]
START = "-- >>> NCOM-ARCH MANAGED START >>>"
END = "-- <<< NCOM-ARCH MANAGED END <<<"
BLOCK = f'{START}\nrequire("ncom-arch")\n{END}'

mode = 0o644
if os.path.exists(conf_path):
    mode = stat.S_IMODE(os.stat(conf_path).st_mode)
    with open(conf_path, "r", encoding="utf-8") as f:
        text = f.read()
else:
    text = ""

pattern = re.compile(
    re.escape(START) + r".*?" + re.escape(END),
    re.DOTALL,
)
unmarked_req = re.compile(
    r'^[ \t]*require\s*\(\s*["\']ncom-arch["\']\s*\)[ \t]*$',
    re.MULTILINE,
)

if pattern.search(text):
    new_text = pattern.sub(BLOCK, text, count=1)
elif unmarked_req.search(text):
    new_text = unmarked_req.sub(BLOCK, text, count=1)
else:
    if text and not text.endswith("\n"):
        text += "\n"
    if text and not text.endswith("\n\n"):
        text += "\n"
    new_text = text + BLOCK + "\n"

fd, tmp = tempfile.mkstemp(prefix=".ncom-hypr.", dir=os.path.dirname(conf_path))
try:
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        f.write(new_text)
    os.chmod(tmp, mode)
    os.replace(tmp, conf_path)
except Exception:
    if os.path.exists(tmp):
        os.unlink(tmp)
    raise
PY
ok "Wired idempotent require(\"ncom-arch\") block into ${HYPR_CONF}"

atomic_write_rendered_unit "$UNIT_BRIDGE_SRC" "${SYSTEMD_USER_DIR}/ncom-hyprland.service" "$BIN_DIR"
atomic_write_rendered_unit "$UNIT_OVERLAY_SRC" "${SYSTEMD_USER_DIR}/ncom-overlay.service" "$BIN_DIR"
ok "Installed user systemd units into ${SYSTEMD_USER_DIR}"

# Write persistent install manifest atomically
python3 - "$MANIFEST_PATH" "$SNAPSHOT_DIR" "$SNAPSHOT_META" "$BIN_MODE" "$BIN_DIR" "$HYPR_CONF" "$HYPR_MODULE_DST" "$SYSTEMD_USER_DIR" <<'PY'
import json, os, sys, tempfile, time

(
    manifest_path,
    snap_dir,
    snap_meta_path,
    bin_mode,
    bin_dir,
    hypr_conf,
    hypr_mod,
    systemd_dir,
) = sys.argv[1:9]

with open(snap_meta_path, "r", encoding="utf-8") as f:
    snap_meta = json.load(f)

origin_snap_dir = snap_dir
origin_snap_files = snap_meta.get("files", [])
if os.path.isfile(manifest_path):
    try:
        with open(manifest_path, "r", encoding="utf-8") as prev_f:
            prev = json.load(prev_f)
        if prev.get("origin_snapshot_dir") and os.path.isdir(prev["origin_snapshot_dir"]):
            origin_snap_dir = prev["origin_snapshot_dir"]
            origin_snap_files = prev.get("origin_snapshot_files", origin_snap_files)
    except Exception:
        pass

manifest = {
    "version": 1,
    "installed_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    "bin_mode": bin_mode,
    "bin_dir": bin_dir,
    "hyprland_conf": hypr_conf,
    "hyprland_module": hypr_mod,
    "systemd_user_dir": systemd_dir,
    "snapshot_dir": snap_dir,
    "snapshot_files": snap_meta.get("files", []),
    "origin_snapshot_dir": origin_snap_dir,
    "origin_snapshot_files": origin_snap_files,
}

os.makedirs(os.path.dirname(manifest_path), exist_ok=True)
fd, tmp = tempfile.mkstemp(prefix=".ncom-manifest.", dir=os.path.dirname(manifest_path))
with os.fdopen(fd, "w", encoding="utf-8") as f:
    json.dump(manifest, f, indent=2)
os.chmod(tmp, 0o644)
os.replace(tmp, manifest_path)
PY

# --- Enable Systemd User Units ---
step "Configuring reboot persistence (systemd user units)"
SYSTEMD_REACHABLE=0
if command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload >/dev/null 2>&1; then
    SYSTEMD_REACHABLE=1
    systemctl --user enable ncom-hyprland.service ncom-overlay.service >/dev/null 2>&1
    ok "Enabled ncom-hyprland.service and ncom-overlay.service for graphical-session.target"
else
    if [[ "$NO_RELOAD" -eq 1 || "$LIVE_SESSION" -eq 0 ]]; then
        warn "systemd --user bus unavailable right now; units staged (enable after login: systemctl --user enable ncom-hyprland.service ncom-overlay.service)"
    else
        err "systemd --user daemon-reload failed in an active session"
        rollback_install "systemd --user unreachable"
        exit 1
    fi
fi

# --- Live Reload & Verification (unless --no-reload or headless) ---
if [[ "$NO_RELOAD" -eq 1 ]]; then
    step "Staged (--no-reload)"
    ok "All files installed and reboot persistence configured without reloading the live desktop."
    info "To activate immediately whenever ready:"
    info "  hyprctl reload config-only"
    info "  ${BIN_DIR}/ncom-arch-session-start --restart"
elif [[ "$LIVE_SESSION" -eq 0 ]]; then
    step "Staged (no active Hyprland session)"
    ok "All files installed and configured for your next Hyprland/UWSM login."
    info "On next login, ncom-hyprland.service and ncom-overlay.service will start automatically."
else
    step "Reloading Hyprland and verifying live services"
    if ! command -v hyprctl >/dev/null 2>&1; then
        rollback_install "hyprctl missing during live reload"
        exit 1
    fi

    HYPR_RELOADED=1
    run_hyprctl reload config-only >/dev/null
    sleep 0.4

    cfg_errors="$(run_hyprctl configerrors 2>&1 || true)"
    cfg_trimmed="$(printf '%s' "$cfg_errors" | tr -d '[:space:]')"
    if [[ -n "$cfg_trimmed" ]]; then
        err "Hyprland reported config errors after reload:"
        printf '%s\n' "$cfg_errors" >&2
        rollback_install "hyprctl configerrors non-empty"
        exit 1
    fi
    ok "Hyprland reloaded with 0 config errors"

    # Restart bridge -> overlay in one ordered systemd job and verify socket
    XDG_RUNTIME_DIR="$SESSION_RUNTIME" \
    HYPRLAND_INSTANCE_SIGNATURE="$SESSION_HIS" \
    WAYLAND_DISPLAY="$SESSION_WD" \
    "${BIN_DIR}/ncom-arch-session-start" --restart
    ok "ncom-hyprland.service and ncom-overlay.service are active"

    # End-to-end IPC health check (skipped only if NCOM_SKIP_SOCK_CONNECT=1 in mock tests)
    if [[ "${NCOM_SKIP_SOCK_CONNECT:-0}" != "1" ]]; then
        sock_path="${NCOM_BRIDGE_SOCKET:-${SESSION_RUNTIME}/ncom-hyprland.sock}"
        python3 - "$sock_path" <<'PY'
import json, socket, sys

sock_path = sys.argv[1]
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.settimeout(3.0)
try:
    s.connect(sock_path)
    s.sendall(b'{"op":"GetState"}\n')
    chunks = []
    while True:
        chunk = s.recv(65536)
        if not chunk:
            break
        chunks.append(chunk)
        if b"\n" in chunk:
            break
    line = b"".join(chunks).split(b"\n", 1)[0].decode("utf-8", errors="replace").strip()
    data = json.loads(line)
    if data.get("ok") is not True:
        print(f"Bridge GetState returned non-ok: {data}", file=sys.stderr)
        sys.exit(1)
finally:
    s.close()
PY
        ok "Verified live IPC bridge health (GetState ok)"
    fi
fi

# Disarm rollback trap on success
trap - ERR
MUTATED=0

step "NCOM Arch is ready"
if [[ "$BIN_MODE" == "user" && ":${PATH}:" != *":${BIN_DIR}:"* ]]; then
    warn "${BIN_DIR} is not in your current PATH (systemd units use absolute paths, so autostart still works)"
fi
ok "Noctalia bar, dock, and settings preserved untouched."
ok "Backups saved in ${STATE_DIR}/backups/${STAMP}"
info "To remove cleanly anytime: ${SCRIPT_DIR}/uninstall.sh"
printf '\n'
