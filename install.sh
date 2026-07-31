#!/bin/bash

# ============================================================================
# CyberSec Tools Installer v3.0
# Dynamic JSON-driven installer for cybersecurity and penetration testing tools
# Supports: apt, pip, go, git, snap, binary, script install methods
# ============================================================================

set -euo pipefail

# --- Colors & Formatting ---
readonly RED='\033[0;31m'
readonly GREEN='\033[0;32m'
readonly YELLOW='\033[1;33m'
readonly BLUE='\033[0;34m'
readonly CYAN='\033[0;36m'
readonly MAGENTA='\033[0;35m'
readonly BOLD='\033[1m'
readonly DIM='\033[2m'
readonly NC='\033[0m'

# --- Paths ---
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG_FILE="${SCRIPT_DIR}/tools_config.json"
LOG_FILE="${SCRIPT_DIR}/cybersec_install.log"
VENV_PATH="/opt/cybersec-venv"
INSTALL_BASE="/opt/cybersec-tools"

# --- Non-interactive ---
export DEBIAN_FRONTEND=noninteractive

# --- Counters ---
INSTALLED=0
FAILED=0
SKIPPED=0

# ============================================================================
# Utility Functions
# ============================================================================

log() {
    local level="$1"; shift
    local msg="$*"
    local timestamp
    timestamp="$(date '+%Y-%m-%d %H:%M:%S')"
    echo -e "${msg}"
    echo "${timestamp} [${level}] ${msg}" >> "${LOG_FILE}" 2>/dev/null || true
}

info()    { log "INFO"    "${BLUE}[*]${NC} $*"; }
success() { log "SUCCESS" "${GREEN}[+]${NC} $*"; }
warn()    { log "WARN"    "${YELLOW}[!]${NC} $*"; }
fail()    { log "ERROR"   "${RED}[-]${NC} $*"; }

banner() {
    echo -e "${CYAN}${BOLD}"
    cat << 'BANNER'
   ______      __              _____              ______            __
  / ____/_  __/ /_  ___  _____/ ___/___  _____   /_  __/___  ____  / /____
 / /   / / / / __ \/ _ \/ ___/\__ \/ _ \/ ___/    / / / __ \/ __ \/ / ___/
/ /___/ /_/ / /_/ /  __/ /   ___/ /  __/ /__     / / / /_/ / /_/ / (__  )
\____/\__, /_.___/\___/_/   /____/\___/\___/    /_/  \____/\____/_/____/
     /____/
                    Installer v3.0 — Dynamic Engine
BANNER
    echo -e "${NC}"
}

show_progress() {
    local current=$1
    local total=$2
    local tool_name="${3:-}"
    local width=40
    local pct=$((current * 100 / total))
    local filled=$((current * width / total))
    local empty=$((width - filled))

    printf "\r  ${DIM}[${NC}${GREEN}"
    printf "%${filled}s" | tr ' ' '█'
    printf "${DIM}"
    printf "%${empty}s" | tr ' ' '░'
    printf "${NC}${DIM}]${NC} ${BOLD}%3d%%${NC} ${DIM}(%d/%d)${NC} %s   " \
        "$pct" "$current" "$total" "$tool_name"
}

# ============================================================================
# Prerequisite Checks
# ============================================================================

check_root() {
    if [[ $EUID -ne 0 ]]; then
        fail "This script must be run as root or with sudo"
        echo -e "  ${DIM}Usage: sudo ./install.sh [OPTIONS]${NC}"
        exit 1
    fi
}

check_os() {
    if [[ ! -f /etc/os-release ]]; then
        fail "Cannot detect OS. /etc/os-release not found."
        exit 1
    fi
    source /etc/os-release
    info "Detected OS: ${BOLD}${PRETTY_NAME}${NC}"
}

install_prerequisites() {
    info "Installing prerequisite packages..."
    apt-get update -qq
    apt-get install -y -qq \
        curl wget git jq python3 python3-pip python3-venv \
        build-essential libpcap-dev libssl-dev \
        software-properties-common apt-transport-https \
        gnupg2 ca-certificates > /dev/null 2>&1
    success "Prerequisites installed"
}

setup_venv() {
    if [[ ! -d "${VENV_PATH}" ]]; then
        info "Creating Python virtual environment at ${VENV_PATH}..."
        python3 -m venv "${VENV_PATH}"
        "${VENV_PATH}/bin/pip" install --upgrade pip setuptools wheel > /dev/null 2>&1
        success "Virtual environment created"
    else
        info "Virtual environment already exists at ${VENV_PATH}"
    fi
}

check_go() {
    if ! command -v go &>/dev/null; then
        warn "Go is not installed. Installing Go..."
        local GO_VERSION="1.23.1"
        local ARCH
        ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
        wget -q "https://go.dev/dl/go${GO_VERSION}.linux-${ARCH}.tar.gz" -O /tmp/go.tar.gz
        rm -rf /usr/local/go
        tar -C /usr/local -xzf /tmp/go.tar.gz
        rm -f /tmp/go.tar.gz
        export PATH="/usr/local/go/bin:${HOME}/go/bin:${PATH}"
        echo 'export PATH="/usr/local/go/bin:${HOME}/go/bin:${PATH}"' >> /etc/profile.d/cybersec-go.sh
        success "Go ${GO_VERSION} installed"
    else
        info "Go already installed: $(go version)"
    fi
    export GOPATH="${HOME}/go"
    export PATH="${GOPATH}/bin:/usr/local/go/bin:${PATH}"
    mkdir -p "${GOPATH}/bin"
}

check_snap() {
    if ! command -v snap &>/dev/null; then
        warn "Snap not found, installing snapd..."
        apt-get install -y -qq snapd > /dev/null 2>&1
        success "Snapd installed"
    fi
}

# ============================================================================
# JSON Parsing Helpers (using jq)
# ============================================================================

get_categories() {
    jq -r '.categories | keys[]' "${CONFIG_FILE}"
}

get_tools_in_category() {
    local cat="$1"
    jq -r ".categories.\"${cat}\".tools | keys[]" "${CONFIG_FILE}"
}

get_category_label() {
    local cat="$1"
    jq -r ".categories.\"${cat}\".label" "${CONFIG_FILE}"
}

get_category_icon() {
    local cat="$1"
    jq -r ".categories.\"${cat}\".icon" "${CONFIG_FILE}"
}

get_tool_field() {
    local cat="$1" tool="$2" field="$3"
    jq -r ".categories.\"${cat}\".tools.\"${tool}\".\"${field}\" // empty" "${CONFIG_FILE}"
}

get_all_tools() {
    # Returns: category tool_name (one per line)
    for cat in $(get_categories); do
        for tool in $(get_tools_in_category "$cat"); do
            echo "${cat} ${tool}"
        done
    done
}

# ============================================================================
# Install Functions by Method
# ============================================================================

install_apt_tool() {
    local pkg="$1"
    apt-get install -y -qq "$pkg" > /dev/null 2>&1
}

install_pip_tool() {
    local pkg="$1"
    "${VENV_PATH}/bin/pip" install --quiet "$pkg" 2>/dev/null
    # Create symlink in /usr/local/bin
    local binname
    binname=$(basename "$(find "${VENV_PATH}/bin" -maxdepth 1 -type f -name "${pkg}*" 2>/dev/null | head -1)" 2>/dev/null || echo "")
    if [[ -n "$binname" && -f "${VENV_PATH}/bin/${binname}" ]]; then
        ln -sf "${VENV_PATH}/bin/${binname}" "/usr/local/bin/${binname}" 2>/dev/null || true
    fi
}

install_go_tool() {
    local pkg="$1"
    go install "$pkg" 2>/dev/null
    # Symlink go binaries
    local binname
    binname="$(basename "${pkg}" | sed 's/@.*//')"
    if [[ -f "${GOPATH}/bin/${binname}" ]]; then
        ln -sf "${GOPATH}/bin/${binname}" "/usr/local/bin/${binname}" 2>/dev/null || true
    fi
}

install_git_tool() {
    local repo="$1" install_path="$2" host="${3:-github.com}"
    if [[ -d "${install_path}" ]]; then
        info "  Repository already cloned at ${install_path}, pulling latest..."
        git -C "${install_path}" pull --quiet 2>/dev/null || true
    else
        mkdir -p "$(dirname "${install_path}")"
        git clone --quiet --depth 1 "https://${host}/${repo}.git" "${install_path}" 2>/dev/null
    fi
}

install_snap_tool() {
    local pkg="$1" flags="${2:-}"
    snap install "$pkg" $flags 2>/dev/null
}

install_script_tool() {
    local script_cmd="$1"
    eval "$script_cmd" 2>/dev/null
}

# ============================================================================
# Master Install Dispatcher
# ============================================================================

install_tool() {
    local cat="$1" tool="$2"
    local method description binary

    method="$(get_tool_field "$cat" "$tool" "install_method")"
    description="$(get_tool_field "$cat" "$tool" "description")"
    binary="$(get_tool_field "$cat" "$tool" "binary")"

    # Skip if already installed
    if [[ -n "$binary" ]] && command -v "$binary" &>/dev/null; then
        SKIPPED=$((SKIPPED + 1))
        return 0
    fi

    # Check for directory-based installs (git repos)
    local install_path
    install_path="$(get_tool_field "$cat" "$tool" "install_path")"
    if [[ -n "$install_path" && -d "$install_path" ]]; then
        SKIPPED=$((SKIPPED + 1))
        return 0
    fi

    # Run pre-install command if defined
    local pre_install
    pre_install="$(get_tool_field "$cat" "$tool" "pre_install")"
    if [[ -n "$pre_install" ]]; then
        eval "$pre_install" 2>/dev/null || true
    fi

    case "$method" in
        apt)
            local pkg
            pkg="$(get_tool_field "$cat" "$tool" "apt_package")"
            if install_apt_tool "$pkg"; then
                INSTALLED=$((INSTALLED + 1))
            else
                # Try aliases
                local aliases
                aliases="$(jq -r ".categories.\"${cat}\".tools.\"${tool}\".apt_aliases[]? // empty" "${CONFIG_FILE}" 2>/dev/null)"
                local alias_ok=false
                for alias_pkg in $aliases; do
                    if install_apt_tool "$alias_pkg"; then
                        alias_ok=true
                        INSTALLED=$((INSTALLED + 1))
                        break
                    fi
                done
                if ! $alias_ok; then
                    FAILED=$((FAILED + 1))
                    fail "  Failed to install ${tool} (apt: ${pkg})"
                    return 1
                fi
            fi
            ;;
        pip)
            local pkg
            pkg="$(get_tool_field "$cat" "$tool" "pip_package")"
            if install_pip_tool "$pkg"; then
                INSTALLED=$((INSTALLED + 1))
            else
                FAILED=$((FAILED + 1))
                fail "  Failed to install ${tool} (pip: ${pkg})"
                return 1
            fi
            ;;
        go)
            local pkg
            pkg="$(get_tool_field "$cat" "$tool" "go_package")"
            if install_go_tool "$pkg"; then
                INSTALLED=$((INSTALLED + 1))
            else
                FAILED=$((FAILED + 1))
                fail "  Failed to install ${tool} (go: ${pkg})"
                return 1
            fi
            ;;
        git)
            local repo host
            repo="$(get_tool_field "$cat" "$tool" "repository")"
            host="$(get_tool_field "$cat" "$tool" "git_host")"
            [[ -z "$host" ]] && host="github.com"
            [[ -z "$install_path" ]] && install_path="${INSTALL_BASE}/${tool}"
            if install_git_tool "$repo" "$install_path" "$host"; then
                # Run post-install
                local post_install
                post_install="$(get_tool_field "$cat" "$tool" "post_install")"
                if [[ -n "$post_install" ]]; then
                    eval "$post_install" 2>/dev/null || true
                fi
                INSTALLED=$((INSTALLED + 1))
            else
                FAILED=$((FAILED + 1))
                fail "  Failed to install ${tool} (git: ${repo})"
                return 1
            fi
            ;;
        snap)
            local pkg flags
            pkg="$(get_tool_field "$cat" "$tool" "snap_package")"
            flags="$(get_tool_field "$cat" "$tool" "snap_flags")"
            if install_snap_tool "$pkg" "$flags"; then
                INSTALLED=$((INSTALLED + 1))
            else
                FAILED=$((FAILED + 1))
                fail "  Failed to install ${tool} (snap: ${pkg})"
                return 1
            fi
            ;;
        script)
            local script_cmd
            script_cmd="$(get_tool_field "$cat" "$tool" "install_script")"
            if install_script_tool "$script_cmd"; then
                INSTALLED=$((INSTALLED + 1))
            else
                FAILED=$((FAILED + 1))
                fail "  Failed to install ${tool} (script)"
                return 1
            fi
            ;;
        binary)
            warn "  ${tool} requires manual download — skipping automated install"
            SKIPPED=$((SKIPPED + 1))
            ;;
        *)
            warn "  Unknown install method '${method}' for ${tool}"
            SKIPPED=$((SKIPPED + 1))
            ;;
    esac
    return 0
}

# ============================================================================
# Custom Tools Installer
# ============================================================================

install_custom_tools() {
    info "Installing custom CyberSec utilities..."
    if ! command -v jq &>/dev/null || [[ ! -f "${CONFIG_FILE}" ]]; then
        warn "jq/config missing; falling back to custom_tools/ shims"
        local custom_dir="${SCRIPT_DIR}/custom_tools"
        [[ -d "$custom_dir" ]] || return
        for script in "${custom_dir}"/*.py; do
            [[ -f "$script" ]] || continue
            local name
            name="$(basename "$script" .py | tr '_' '-')"
            cat > "/usr/local/bin/${name}" << WRAPPER
#!/bin/bash
exec python3 "${script}" "\$@"
WRAPPER
            chmod +x "/usr/local/bin/${name}"
            success "  Installed custom tool: ${name}"
        done
        return
    fi

    local tool script abs
    while IFS= read -r tool; do
        [[ -z "$tool" ]] && continue
        script="$(jq -r ".custom_tools.\"${tool}\".script // empty" "${CONFIG_FILE}")"
        [[ -z "$script" ]] && continue
        abs="${SCRIPT_DIR}/${script}"
        if [[ ! -f "$abs" ]]; then
            warn "  Missing script for ${tool}: ${script}"
            continue
        fi
        cat > "/usr/local/bin/${tool}" << WRAPPER
#!/bin/bash
exec python3 "${abs}" "\$@"
WRAPPER
        chmod +x "/usr/local/bin/${tool}"
        success "  Installed custom tool: ${tool}"
    done < <(jq -r '.custom_tools | keys[]' "${CONFIG_FILE}")
}

# ============================================================================
# Install Modes
# ============================================================================

install_all() {
    info "Installing ${BOLD}ALL${NC} tools from config..."
    echo ""

    local total=0 current=0
    while IFS=' ' read -r cat tool; do
        total=$((total + 1))
    done < <(get_all_tools)

    while IFS=' ' read -r cat tool; do
        current=$((current + 1))
        show_progress "$current" "$total" "$tool"
        install_tool "$cat" "$tool" 2>>"${LOG_FILE}" || true
    done < <(get_all_tools)

    echo ""
    install_custom_tools
}

install_category() {
    local target_cat="$1"

    if ! jq -e ".categories.\"${target_cat}\"" "${CONFIG_FILE}" &>/dev/null; then
        fail "Unknown category: ${target_cat}"
        echo ""
        info "Available categories:"
        for cat in $(get_categories); do
            echo -e "  $(get_category_icon "$cat")  ${BOLD}${cat}${NC} — $(get_category_label "$cat")"
        done
        exit 1
    fi

    local label icon
    label="$(get_category_label "$target_cat")"
    icon="$(get_category_icon "$target_cat")"
    info "Installing category: ${icon} ${BOLD}${label}${NC}"
    echo ""

    local tools_list total=0 current=0
    tools_list="$(get_tools_in_category "$target_cat")"
    total=$(echo "$tools_list" | wc -l)

    for tool in $tools_list; do
        current=$((current + 1))
        show_progress "$current" "$total" "$tool"
        install_tool "$target_cat" "$tool" 2>>"${LOG_FILE}" || true
    done
    echo ""
}

install_single_tool() {
    local target_tool="$1"

    # Find the tool in any category
    local found_cat=""
    for cat in $(get_categories); do
        if jq -e ".categories.\"${cat}\".tools.\"${target_tool}\"" "${CONFIG_FILE}" &>/dev/null; then
            found_cat="$cat"
            break
        fi
    done

    if [[ -z "$found_cat" ]]; then
        fail "Tool '${target_tool}' not found in config"
        echo ""
        info "Search for tools with: ${BOLD}./cybersec search <keyword>${NC}"
        exit 1
    fi

    info "Installing tool: ${BOLD}${target_tool}${NC}"
    install_tool "$found_cat" "$target_tool"
}

# ============================================================================
# Usage & Argument Parsing
# ============================================================================

usage() {
    echo -e "${BOLD}Usage:${NC} sudo ./install.sh [OPTIONS]"
    echo ""
    echo -e "${BOLD}Options:${NC}"
    echo -e "  ${GREEN}--all${NC}                  Install all tools"
    echo -e "  ${GREEN}--category${NC} <name>      Install tools in a specific category"
    echo -e "  ${GREEN}--tool${NC} <name>           Install a single tool"
    echo -e "  ${GREEN}--list-categories${NC}       List available categories"
    echo -e "  ${GREEN}--list-tools${NC} [category] List tools (optionally filtered by category)"
    echo -e "  ${GREEN}--no-venv${NC}              Skip Python virtual environment setup"
    echo -e "  ${GREEN}--help${NC}                  Show this help message"
    echo ""
    echo -e "${DIM}Examples:${NC}"
    echo -e "  sudo ./install.sh --all"
    echo -e "  sudo ./install.sh --category web"
    echo -e "  sudo ./install.sh --tool nmap"
    echo ""
}

list_categories() {
    echo -e "\n${BOLD}Available Categories:${NC}\n"
    for cat in $(get_categories); do
        local count
        count=$(get_tools_in_category "$cat" | wc -l)
        printf "  $(get_category_icon "$cat")  ${BOLD}%-22s${NC} %s ${DIM}(%d tools)${NC}\n" \
            "$cat" "$(get_category_label "$cat")" "$count"
    done
    echo ""
}

list_tools() {
    local filter_cat="${1:-}"
    echo ""

    if [[ -n "$filter_cat" ]]; then
        if ! jq -e ".categories.\"${filter_cat}\"" "${CONFIG_FILE}" &>/dev/null; then
            fail "Unknown category: ${filter_cat}"
            exit 1
        fi
        local label icon
        label="$(get_category_label "$filter_cat")"
        icon="$(get_category_icon "$filter_cat")"
        echo -e "${icon} ${BOLD}${label}${NC}\n"
        for tool in $(get_tools_in_category "$filter_cat"); do
            local desc binary status
            desc="$(get_tool_field "$filter_cat" "$tool" "description")"
            binary="$(get_tool_field "$filter_cat" "$tool" "binary")"
            if [[ -n "$binary" ]] && command -v "$binary" &>/dev/null; then
                status="${GREEN}●${NC}"
            else
                status="${RED}○${NC}"
            fi
            printf "  ${status}  ${BOLD}%-20s${NC} %s\n" "$tool" "$desc"
        done
    else
        for cat in $(get_categories); do
            local label icon
            label="$(get_category_label "$cat")"
            icon="$(get_category_icon "$cat")"
            echo -e "${icon} ${BOLD}${label}${NC}"
            for tool in $(get_tools_in_category "$cat"); do
                local desc binary status
                desc="$(get_tool_field "$cat" "$tool" "description")"
                binary="$(get_tool_field "$cat" "$tool" "binary")"
                if [[ -n "$binary" ]] && command -v "$binary" &>/dev/null; then
                    status="${GREEN}●${NC}"
                else
                    status="${RED}○${NC}"
                fi
                printf "  ${status}  ${BOLD}%-20s${NC} %s\n" "$tool" "$desc"
            done
            echo ""
        done
    fi
}

# ============================================================================
# Summary Report
# ============================================================================

print_summary() {
    echo ""
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "${BOLD}  Installation Summary${NC}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "  ${GREEN}✓ Installed:${NC}  ${INSTALLED}"
    echo -e "  ${YELLOW}⊘ Skipped:${NC}    ${SKIPPED} ${DIM}(already installed)${NC}"
    echo -e "  ${RED}✗ Failed:${NC}     ${FAILED}"
    echo -e "  ${BLUE}📋 Log file:${NC}  ${LOG_FILE}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo ""

    if [[ $FAILED -gt 0 ]]; then
        warn "Some tools failed to install. Review ${LOG_FILE} for details."
    fi

    info "Run ${BOLD}./cybersec verify${NC} to check all tool installations"
    info "Run ${BOLD}./cybersec${NC} for the interactive management menu"
}

# ============================================================================
# Main
# ============================================================================

main() {
    banner

    # Check config file
    if [[ ! -f "${CONFIG_FILE}" ]]; then
        fail "Configuration file not found: ${CONFIG_FILE}"
        exit 1
    fi

    # Check jq
    if ! command -v jq &>/dev/null; then
        echo -e "${YELLOW}[!]${NC} jq is required. Installing..."
        apt-get update -qq && apt-get install -y -qq jq > /dev/null 2>&1
    fi

    # Parse arguments
    local mode="interactive"
    local target=""
    local skip_venv=false

    while [[ $# -gt 0 ]]; do
        case "$1" in
            --all)          mode="all"; shift ;;
            --category)     mode="category"; target="$2"; shift 2 ;;
            --tool)         mode="single"; target="$2"; shift 2 ;;
            --list-categories) list_categories; exit 0 ;;
            --list-tools)   shift; list_tools "${1:-}"; exit 0 ;;
            --no-venv)      skip_venv=true; shift ;;
            --help|-h)      usage; exit 0 ;;
            *)              fail "Unknown option: $1"; usage; exit 1 ;;
        esac
    done

    # If interactive (no flags), default to --all
    if [[ "$mode" == "interactive" ]]; then
        mode="all"
    fi

    check_root
    check_os

    # Initialize log
    echo "=== CyberSec Tools Installation — $(date) ===" > "${LOG_FILE}"

    # System update
    info "Updating system packages..."
    apt-get update -qq 2>>"${LOG_FILE}"
    success "System packages updated"

    # Prerequisites
    install_prerequisites

    # Python venv
    if ! $skip_venv; then
        setup_venv
    fi

    # Go (needed for Go-based tools)
    check_go

    # Snap
    check_snap

    # Create tools directory
    mkdir -p "${INSTALL_BASE}"

    # Run the selected mode
    case "$mode" in
        all)        install_all ;;
        category)   install_category "$target" ;;
        single)     install_single_tool "$target" ;;
    esac

    print_summary
}

main "$@"
