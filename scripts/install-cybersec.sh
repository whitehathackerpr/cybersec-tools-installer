#!/usr/bin/env bash
# CyberSec OS — one-command bootstrap installer (Linux / macOS)
#
# Remote:
#   curl -fsSL https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.sh | bash
#
# Local (from a clone):
#   ./scripts/install-cybersec.sh
#
# Env overrides:
#   CYBERSEC_REPO_URL   Git remote (default: GitHub repo above)
#   CYBERSEC_BRANCH     Branch to install (default: main)
#   CYBERSEC_HOME       Source checkout dir (default: ~/.cybersec-os/src)
#   CYBERSEC_BIN_DIR    Where to place the binary (default: ~/.local/bin)
#   CYBERSEC_SKIP_PATH  Set to 1 to skip shell PATH updates
#   CYBERSEC_KEEP_LOCAL Set to 1 to abort instead of resetting a diverged managed checkout

set -euo pipefail

REPO_URL="${CYBERSEC_REPO_URL:-https://github.com/whitehathackerpr/cybersec-tools-installer.git}"
BRANCH="${CYBERSEC_BRANCH:-main}"
INSTALL_HOME="${CYBERSEC_HOME:-${HOME}/.cybersec-os/src}"
BIN_DIR="${CYBERSEC_BIN_DIR:-${HOME}/.local/bin}"
SKIP_PATH="${CYBERSEC_SKIP_PATH:-0}"
KEEP_LOCAL="${CYBERSEC_KEEP_LOCAL:-0}"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

info()  { echo -e "${CYAN}[*]${NC} $*"; }
ok()    { echo -e "${GREEN}[+]${NC} $*"; }
warn()  { echo -e "${YELLOW}[!]${NC} $*"; }
fail()  { echo -e "${RED}[-]${NC} $*"; exit 1; }

banner() {
  echo -e "${GREEN}${BOLD}"
  cat << 'EOF'
 ============================================================
   ______      __              _____            ____  _____
  / ____/_  __/ /_  ___  _____/ ___/___  _____/ __ \/ ___/
 / /   / / / / __ \/ _ \/ ___/\__ \/ _ \/ ___/ / / /\__ \
/ /___/ /_/ / /_/ /  __/ /   ___/ /  __/ /__/ /_/ /___/ /
\____/\__, /_.___/\___/_/   /____/\___/\___/\____//____/
     /____/   OS  --  one-command platform installer
 ============================================================
EOF
  echo -e "${NC}"
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || fail "Required command not found: $1"
}

detect_os() {
  case "$(uname -s)" in
    Linux*)  echo linux ;;
    Darwin*) echo macos ;;
    *)       fail "Unsupported OS: $(uname -s). Use scripts/install-cybersec.ps1 on Windows." ;;
  esac
}

ensure_rust() {
  if command -v cargo >/dev/null 2>&1 && command -v rustc >/dev/null 2>&1; then
    ok "Rust already installed: $(rustc --version)"
    return
  fi
  info "Installing Rust via rustup (user install, no sudo)..."
  need_cmd curl
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  # shellcheck disable=SC1091
  source "${HOME}/.cargo/env"
  ok "Rust installed: $(rustc --version)"
}

ensure_python() {
  if command -v python3 >/dev/null 2>&1; then
    ok "Python: $(python3 --version 2>&1)"
    return
  fi
  if command -v python >/dev/null 2>&1; then
    ok "Python: $(python --version 2>&1)"
    return
  fi
  fail "Python 3.9+ is required. Install python3, then re-run this script."
}

python_bin() {
  if command -v python3 >/dev/null 2>&1; then
    echo python3
  else
    echo python
  fi
}

ensure_git() {
  if command -v git >/dev/null 2>&1; then
    ok "Git: $(git --version)"
    return
  fi
  fail "Git is required. Install git, then re-run this script."
}

resolve_source_dir() {
  # Prefer running from an existing checkout that already has the workspace.
  local here
  here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." 2>/dev/null && pwd || true)"
  if [[ -n "$here" && -f "${here}/Cargo.toml" && -d "${here}/platform/cli" ]]; then
    echo "$here"
    return
  fi
  echo ""
}

fetch_or_update_repo() {
  local src="$1"
  if [[ -d "${src}/.git" ]]; then
    info "Updating existing checkout at ${src}..."
    git -C "$src" fetch --depth 1 origin "$BRANCH" 2>/dev/null || git -C "$src" fetch origin "$BRANCH"
    git -C "$src" checkout "$BRANCH" 2>/dev/null || true
    if ! git -C "$src" pull --ff-only origin "$BRANCH" 2>/dev/null; then
      if [[ "$KEEP_LOCAL" == "1" ]]; then
        fail "Could not fast-forward ${src} (diverged or dirty). Refusing to reset because CYBERSEC_KEEP_LOCAL=1.
Recover with:
  git -C ${src} fetch origin && git -C ${src} reset --hard origin/${BRANCH}
or:
  rm -rf ${src}
then re-run the installer (unset CYBERSEC_KEEP_LOCAL to auto-reset)."
      fi
      warn "Could not fast-forward; resetting managed checkout to origin/${BRANCH}"
      git -C "$src" reset --hard "origin/${BRANCH}"
    fi
  else
    info "Cloning CyberSec OS into ${src}..."
    mkdir -p "$(dirname "$src")"
    git clone --depth 1 --branch "$BRANCH" "$REPO_URL" "$src"
  fi
}

data_dir() {
  if [[ "$(detect_os)" == "macos" ]]; then
    echo "${HOME}/Library/Application Support/cybersec-os"
  else
    echo "${XDG_DATA_HOME:-${HOME}/.local/share}/cybersec-os"
  fi
}

sync_plugins() {
  local src="$1"
  local dest
  dest="$(data_dir)/plugins"
  mkdir -p "$dest"
  info "Syncing plugin catalog → ${dest}"
  if command -v rsync >/dev/null 2>&1; then
    rsync -a --delete "${src}/platform/plugins/catalog/" "${dest}/catalog/" 2>/dev/null || \
      cp -R "${src}/platform/plugins/catalog/." "${dest}/catalog/"
    rsync -a "${src}/platform/plugins/first-party/" "${dest}/first-party/" 2>/dev/null || \
      cp -R "${src}/platform/plugins/first-party/." "${dest}/first-party/"
  else
    mkdir -p "${dest}/catalog" "${dest}/first-party"
    cp -R "${src}/platform/plugins/catalog/." "${dest}/catalog/"
    cp -R "${src}/platform/plugins/first-party/." "${dest}/first-party/"
  fi
  ok "Plugins synced"
}

install_binary() {
  local src="$1"
  local built="${src}/target/release/cybersec"
  if [[ -n "${CARGO_TARGET_DIR:-}" && -x "${CARGO_TARGET_DIR}/release/cybersec" ]]; then
    built="${CARGO_TARGET_DIR}/release/cybersec"
  fi
  [[ -x "$built" ]] || fail "Built binary not found at ${built}. cargo build may have failed."

  mkdir -p "$BIN_DIR"
  install -m 755 "$built" "${BIN_DIR}/cybersec"
  ok "Installed ${BIN_DIR}/cybersec"
}

ensure_path() {
  if [[ "$SKIP_PATH" == "1" ]]; then
    return
  fi
  case ":${PATH}:" in
    *":${BIN_DIR}:"*) ok "${BIN_DIR} already on PATH"; return ;;
  esac

  local rc=""
  if [[ -n "${ZSH_VERSION:-}" ]] || [[ "${SHELL:-}" == *zsh* ]]; then
    rc="${HOME}/.zshrc"
  elif [[ -n "${BASH_VERSION:-}" ]] || [[ "${SHELL:-}" == *bash* ]]; then
    rc="${HOME}/.bashrc"
    [[ -f "${HOME}/.bash_profile" && ! -f "$rc" ]] && rc="${HOME}/.bash_profile"
  else
    rc="${HOME}/.profile"
  fi

  local line="export PATH=\"${BIN_DIR}:\$PATH\"  # CyberSec OS"
  if [[ -f "$rc" ]] && grep -Fq "${BIN_DIR}" "$rc" 2>/dev/null; then
    ok "PATH already configured in ${rc}"
  else
    echo "" >> "$rc"
    echo "# CyberSec OS CLI" >> "$rc"
    echo "$line" >> "$rc"
    ok "Added ${BIN_DIR} to PATH in ${rc}"
  fi
  export PATH="${BIN_DIR}:${PATH}"
}

main() {
  banner
  detect_os >/dev/null
  ensure_git
  ensure_python
  ensure_rust
  # shellcheck disable=SC1091
  [[ -f "${HOME}/.cargo/env" ]] && source "${HOME}/.cargo/env"

  local src
  src="$(resolve_source_dir)"
  if [[ -z "$src" ]]; then
    src="$INSTALL_HOME"
    fetch_or_update_repo "$src"
  else
    ok "Using existing repo at ${src}"
  fi

  cd "$src"
  info "Preparing plugin catalog..."
  "$(python_bin)" platform/scripts/migrate_catalog.py

  info "Building release binary (this may take a few minutes)..."
  cargo build -p cybersec --release

  install_binary "$src"
  sync_plugins "$src"
  ensure_path

  info "Running doctor..."
  if command -v cybersec >/dev/null 2>&1; then
    cybersec doctor || warn "doctor reported issues — run 'cybersec doctor' after fixing PATH"
  else
    "${BIN_DIR}/cybersec" doctor || true
  fi

  echo ""
  echo -e "${GREEN}${BOLD}CyberSec OS is ready.${NC}"
  echo -e "  Binary:  ${BOLD}${BIN_DIR}/cybersec${NC}"
  echo -e "  Source:  ${BOLD}${src}${NC}"
  echo -e "  Data:    ${BOLD}$(data_dir)${NC}"
  echo ""
  echo -e "${YELLOW}AUTHORIZED USE ONLY — unauthorized hacking is illegal.${NC}"
  echo -e "Offensive tools require: cybersec launch <tool> --i-am-authorized"
  echo -e "See platform/docs/responsible-use.md"
  echo ""
  echo -e "If ${BOLD}cybersec${NC} is not found in this shell, reload PATH then retry:"
  echo -e "  ${BOLD}source ~/.bashrc${NC}   # bash — or: source ~/.zshrc"
  echo -e "  ${BOLD}cybersec doctor${NC}"
  echo ""
  echo -e "Open a new shell (or source your rc file), then try:"
  echo -e "  ${BOLD}cybersec doctor${NC}"
  echo -e "  ${BOLD}cybersec list${NC}"
  echo -e "  ${BOLD}cybersec install --tool cybersec-recon${NC}"
  echo -e "  ${BOLD}cybersec launch cybersec-recon -- --help${NC}"
  echo ""
}

main "$@"
