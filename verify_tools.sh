#!/bin/bash

# ============================================================================
# CyberSec Tools Verifier v3.0
# Dynamic JSON-driven verification of all installed cybersecurity tools
# Produces a visual status report with version info
# ============================================================================

set -euo pipefail

# --- Colors ---
readonly RED='\033[0;31m'
readonly GREEN='\033[0;32m'
readonly YELLOW='\033[1;33m'
readonly BLUE='\033[0;34m'
readonly CYAN='\033[0;36m'
readonly BOLD='\033[1m'
readonly DIM='\033[2m'
readonly NC='\033[0m'

# --- Paths ---
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG_FILE="${SCRIPT_DIR}/tools_config.json"
LOG_FILE="${SCRIPT_DIR}/tool_verification.log"
VENV_PATH="/opt/cybersec-venv"
INSTALL_BASE="/opt/cybersec-tools"

# --- Counters ---
TOTAL=0
INSTALLED_COUNT=0
MISSING_COUNT=0

# ============================================================================
# Utility Functions
# ============================================================================

log() {
    local level="$1"; shift
    echo -e "$*"
    echo "$(date '+%Y-%m-%d %H:%M:%S') [${level}] $*" >> "${LOG_FILE}" 2>/dev/null || true
}

info()    { log "INFO"    "${BLUE}[*]${NC} $*"; }
success() { log "SUCCESS" "${GREEN}[+]${NC} $*"; }
warn()    { log "WARN"    "${YELLOW}[!]${NC} $*"; }
fail()    { log "ERROR"   "${RED}[-]${NC} $*"; }

banner() {
    echo -e "${CYAN}${BOLD}"
    echo "  ╔═══════════════════════════════════════════╗"
    echo "  ║      CyberSec Tools — Verifier v3.0       ║"
    echo "  ╚═══════════════════════════════════════════╝"
    echo -e "${NC}"
}

# ============================================================================
# JSON Helpers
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

# ============================================================================
# System Information
# ============================================================================

print_system_info() {
    echo -e "${BOLD}  System Information${NC}"
    echo -e "${CYAN}────────────────────────────────────────────────────────────${NC}"

    if [[ -f /etc/os-release ]]; then
        source /etc/os-release
        echo -e "  ${DIM}OS:${NC}           ${PRETTY_NAME}"
    fi
    echo -e "  ${DIM}Kernel:${NC}       $(uname -r)"
    echo -e "  ${DIM}Arch:${NC}         $(uname -m)"
    echo -e "  ${DIM}Hostname:${NC}     $(hostname)"
    echo -e "  ${DIM}Date:${NC}         $(date)"

    # Check Python
    echo ""
    echo -e "  ${DIM}Python:${NC}       $(python3 --version 2>&1 || echo 'Not installed')"
    if [[ -d "${VENV_PATH}" ]]; then
        echo -e "  ${DIM}Venv:${NC}         ${GREEN}Active${NC} at ${VENV_PATH}"
        echo -e "  ${DIM}Pip (venv):${NC}   $("${VENV_PATH}/bin/pip" --version 2>&1 | head -1 || echo 'N/A')"
    else
        echo -e "  ${DIM}Venv:${NC}         ${YELLOW}Not created${NC}"
    fi

    # Check Go
    if command -v go &>/dev/null; then
        echo -e "  ${DIM}Go:${NC}           $(go version 2>&1 | sed 's/go version //')"
    else
        echo -e "  ${DIM}Go:${NC}           ${YELLOW}Not installed${NC}"
    fi

    echo ""
}

# ============================================================================
# Tool Verification
# ============================================================================

verify_tool() {
    local cat="$1" tool="$2"
    local binary method install_path version_cmd description

    binary="$(get_tool_field "$cat" "$tool" "binary")"
    method="$(get_tool_field "$cat" "$tool" "install_method")"
    install_path="$(get_tool_field "$cat" "$tool" "install_path")"
    version_cmd="$(get_tool_field "$cat" "$tool" "version_cmd")"
    description="$(get_tool_field "$cat" "$tool" "description")"

    TOTAL=$((TOTAL + 1))
    local status version_info=""

    # Check if installed
    local is_installed=false

    # Check binary in PATH
    if [[ -n "$binary" ]] && command -v "$binary" &>/dev/null; then
        is_installed=true
    fi

    # Check install_path for git-based tools
    if [[ -n "$install_path" && -d "$install_path" ]]; then
        is_installed=true
    fi

    # Check venv for pip tools
    if [[ "$method" == "pip" && -d "${VENV_PATH}" ]]; then
        local pip_pkg
        pip_pkg="$(get_tool_field "$cat" "$tool" "pip_package")"
        if "${VENV_PATH}/bin/pip" show "$pip_pkg" &>/dev/null 2>&1; then
            is_installed=true
            version_info="$("${VENV_PATH}/bin/pip" show "$pip_pkg" 2>/dev/null | grep '^Version:' | awk '{print $2}')"
        fi
    fi

    if $is_installed; then
        INSTALLED_COUNT=$((INSTALLED_COUNT + 1))

        # Try to get version
        if [[ -z "$version_info" && -n "$version_cmd" ]]; then
            version_info="$(eval "$version_cmd" 2>/dev/null | head -1 | sed 's/\x1b\[[0-9;]*m//g' | cut -c1-50)" || true
        fi

        if [[ -n "$version_info" ]]; then
            printf "  ${GREEN}●${NC}  ${BOLD}%-20s${NC} ${DIM}%s${NC}\n" "$tool" "$version_info"
        else
            printf "  ${GREEN}●${NC}  ${BOLD}%-20s${NC} ${DIM}installed${NC}\n" "$tool"
        fi
    else
        MISSING_COUNT=$((MISSING_COUNT + 1))
        printf "  ${RED}○${NC}  ${BOLD}%-20s${NC} ${RED}not installed${NC}\n" "$tool"
    fi
}

verify_custom_tools() {
    echo -e "\n🔧 ${BOLD}Custom CyberSec Utilities${NC}"
    echo -e "${CYAN}────────────────────────────────────────────────────────────${NC}"

    local custom_tools
    custom_tools="$(jq -r '.custom_tools | keys[]' "${CONFIG_FILE}" 2>/dev/null || echo "")"

    if [[ -z "$custom_tools" ]]; then
        echo -e "  ${DIM}No custom tools defined${NC}"
        return
    fi

    for tool in $custom_tools; do
        TOTAL=$((TOTAL + 1))
        local binary
        binary="$(jq -r ".custom_tools.\"${tool}\".binary // empty" "${CONFIG_FILE}")"
        if [[ -n "$binary" ]] && command -v "$binary" &>/dev/null; then
            INSTALLED_COUNT=$((INSTALLED_COUNT + 1))
            printf "  ${GREEN}●${NC}  ${BOLD}%-20s${NC} ${DIM}available${NC}\n" "$tool"
        else
            MISSING_COUNT=$((MISSING_COUNT + 1))
            printf "  ${RED}○${NC}  ${BOLD}%-20s${NC} ${RED}not installed${NC}\n" "$tool"
        fi
    done
}

# ============================================================================
# Main
# ============================================================================

main() {
    banner

    if [[ ! -f "${CONFIG_FILE}" ]]; then
        fail "Config file not found: ${CONFIG_FILE}"
        exit 1
    fi

    if ! command -v jq &>/dev/null; then
        fail "jq is required. Install with: sudo apt install jq"
        exit 1
    fi

    echo "=== CyberSec Tools Verification — $(date) ===" > "${LOG_FILE}"

    print_system_info

    # Verify tools by category
    for cat in $(get_categories); do
        local label icon
        label="$(get_category_label "$cat")"
        icon="$(get_category_icon "$cat")"

        echo -e "${icon} ${BOLD}${label}${NC}"
        echo -e "${CYAN}────────────────────────────────────────────────────────────${NC}"

        for tool in $(get_tools_in_category "$cat"); do
            verify_tool "$cat" "$tool"
        done
        echo ""
    done

    # Verify custom tools
    verify_custom_tools

    # Summary
    local pct=0
    if [[ $TOTAL -gt 0 ]]; then
        pct=$((INSTALLED_COUNT * 100 / TOTAL))
    fi

    echo ""
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "${BOLD}  Verification Summary${NC}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "  ${GREEN}● Installed:${NC}    ${INSTALLED_COUNT}/${TOTAL} (${pct}%)"
    echo -e "  ${RED}○ Missing:${NC}      ${MISSING_COUNT}/${TOTAL}"
    echo -e "  ${BLUE}📋 Log:${NC}         ${LOG_FILE}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"

    if [[ $MISSING_COUNT -gt 0 ]]; then
        echo ""
        info "Install missing tools with: ${BOLD}sudo ./install.sh --all${NC}"
    fi
}

main "$@"