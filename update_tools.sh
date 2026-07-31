#!/bin/bash

# ============================================================================
# CyberSec Tools Updater v3.0
# Dynamic JSON-driven updater for all installed cybersecurity tools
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
LOG_FILE="${SCRIPT_DIR}/tool_update.log"
VENV_PATH="/opt/cybersec-venv"
INSTALL_BASE="/opt/cybersec-tools"

# --- Counters ---
UPDATED=0
SKIPPED=0
FAILED=0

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
    echo "  ║       CyberSec Tools — Updater v3.0       ║"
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

get_tool_field() {
    local cat="$1" tool="$2" field="$3"
    jq -r ".categories.\"${cat}\".tools.\"${tool}\".\"${field}\" // empty" "${CONFIG_FILE}"
}

# ============================================================================
# Update Functions
# ============================================================================

update_apt_packages() {
    info "Updating APT packages..."
    sudo apt-get update -qq 2>>"${LOG_FILE}"
    sudo apt-get upgrade -y -qq 2>>"${LOG_FILE}"
    success "APT packages updated"
}

update_pip_packages() {
    if [[ -d "${VENV_PATH}" ]]; then
        info "Updating pip packages in virtualenv..."
        "${VENV_PATH}/bin/pip" install --upgrade pip setuptools wheel > /dev/null 2>&1

        # Update each pip-installed tool
        for cat in $(get_categories); do
            for tool in $(get_tools_in_category "$cat"); do
                local method pkg
                method="$(get_tool_field "$cat" "$tool" "install_method")"
                if [[ "$method" == "pip" ]]; then
                    pkg="$(get_tool_field "$cat" "$tool" "pip_package")"
                    if "${VENV_PATH}/bin/pip" show "$pkg" &>/dev/null; then
                        info "  Updating pip package: ${BOLD}${pkg}${NC}"
                        if "${VENV_PATH}/bin/pip" install --upgrade --quiet "$pkg" 2>/dev/null; then
                            UPDATED=$((UPDATED + 1))
                            success "  ${pkg} updated"
                        else
                            FAILED=$((FAILED + 1))
                            fail "  Failed to update ${pkg}"
                        fi
                    fi
                fi
            done
        done
    else
        warn "Virtual environment not found at ${VENV_PATH}. Run install.sh first."
    fi
}

update_go_packages() {
    if ! command -v go &>/dev/null; then
        warn "Go not installed, skipping Go tool updates"
        return
    fi

    export GOPATH="${HOME}/go"
    export PATH="${GOPATH}/bin:/usr/local/go/bin:${PATH}"

    info "Updating Go-based tools..."
    for cat in $(get_categories); do
        for tool in $(get_tools_in_category "$cat"); do
            local method pkg binary
            method="$(get_tool_field "$cat" "$tool" "install_method")"
            if [[ "$method" == "go" ]]; then
                pkg="$(get_tool_field "$cat" "$tool" "go_package")"
                binary="$(get_tool_field "$cat" "$tool" "binary")"
                if command -v "$binary" &>/dev/null; then
                    info "  Updating Go tool: ${BOLD}${tool}${NC}"
                    if go install "$pkg" 2>/dev/null; then
                        # Re-link binary
                        local binname
                        binname="$(basename "${pkg}" | sed 's/@.*//')"
                        if [[ -f "${GOPATH}/bin/${binname}" ]]; then
                            ln -sf "${GOPATH}/bin/${binname}" "/usr/local/bin/${binname}" 2>/dev/null || true
                        fi
                        UPDATED=$((UPDATED + 1))
                        success "  ${tool} updated"
                    else
                        FAILED=$((FAILED + 1))
                        fail "  Failed to update ${tool}"
                    fi
                fi
            fi
        done
    done
}

update_git_repos() {
    info "Updating Git repositories..."

    for cat in $(get_categories); do
        for tool in $(get_tools_in_category "$cat"); do
            local method install_path
            method="$(get_tool_field "$cat" "$tool" "install_method")"
            if [[ "$method" == "git" ]]; then
                install_path="$(get_tool_field "$cat" "$tool" "install_path")"
                [[ -z "$install_path" ]] && install_path="${INSTALL_BASE}/${tool}"

                if [[ -d "$install_path" ]]; then
                    info "  Updating: ${BOLD}${tool}${NC} at ${install_path}"
                    if git -C "$install_path" pull --quiet 2>/dev/null; then
                        # Re-run post_install if requirements changed
                        if [[ -f "${install_path}/requirements.txt" ]] && [[ -d "${VENV_PATH}" ]]; then
                            "${VENV_PATH}/bin/pip" install -r "${install_path}/requirements.txt" --quiet 2>/dev/null || true
                        fi
                        UPDATED=$((UPDATED + 1))
                        success "  ${tool} updated"
                    else
                        FAILED=$((FAILED + 1))
                        fail "  Failed to update ${tool}"
                    fi
                else
                    SKIPPED=$((SKIPPED + 1))
                fi
            fi
        done
    done
}

update_snap_packages() {
    if ! command -v snap &>/dev/null; then
        return
    fi

    info "Updating Snap packages..."
    for cat in $(get_categories); do
        for tool in $(get_tools_in_category "$cat"); do
            local method pkg
            method="$(get_tool_field "$cat" "$tool" "install_method")"
            if [[ "$method" == "snap" ]]; then
                pkg="$(get_tool_field "$cat" "$tool" "snap_package")"
                if snap list "$pkg" &>/dev/null; then
                    info "  Updating snap: ${BOLD}${pkg}${NC}"
                    if sudo snap refresh "$pkg" 2>/dev/null; then
                        UPDATED=$((UPDATED + 1))
                        success "  ${pkg} updated"
                    else
                        SKIPPED=$((SKIPPED + 1))  # Already latest
                    fi
                fi
            fi
        done
    done
}

update_metasploit() {
    if command -v msfupdate &>/dev/null; then
        info "Updating Metasploit Framework..."
        if sudo msfupdate 2>>"${LOG_FILE}"; then
            UPDATED=$((UPDATED + 1))
            success "Metasploit Framework updated"
        else
            fail "Failed to update Metasploit"
        fi
    fi
}

# ============================================================================
# Summary
# ============================================================================

print_summary() {
    echo ""
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "${BOLD}  Update Summary${NC}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "  ${GREEN}✓ Updated:${NC}   ${UPDATED}"
    echo -e "  ${YELLOW}⊘ Skipped:${NC}   ${SKIPPED} ${DIM}(not installed / already latest)${NC}"
    echo -e "  ${RED}✗ Failed:${NC}    ${FAILED}"
    echo -e "  ${BLUE}📋 Log:${NC}      ${LOG_FILE}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo ""
}

# ============================================================================
# Main
# ============================================================================

main() {
    banner

    if [[ $EUID -ne 0 ]]; then
        fail "This script must be run as root or with sudo"
        exit 1
    fi

    if [[ ! -f "${CONFIG_FILE}" ]]; then
        fail "Config file not found: ${CONFIG_FILE}"
        exit 1
    fi

    if ! command -v jq &>/dev/null; then
        apt-get install -y -qq jq > /dev/null 2>&1
    fi

    echo "=== CyberSec Tools Update — $(date) ===" > "${LOG_FILE}"

    update_apt_packages
    update_pip_packages
    update_go_packages
    update_git_repos
    update_snap_packages
    update_metasploit

    print_summary
}

main "$@"