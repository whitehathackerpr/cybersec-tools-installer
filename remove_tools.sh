#!/bin/bash

# ============================================================================
# CyberSec Tools Remover v3.0
# Dynamic JSON-driven removal of installed cybersecurity tools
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
LOG_FILE="${SCRIPT_DIR}/tool_removal.log"
VENV_PATH="/opt/cybersec-venv"
INSTALL_BASE="/opt/cybersec-tools"

# --- Counters ---
REMOVED=0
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
    echo "  ║       CyberSec Tools — Remover v3.0       ║"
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
# Removal Functions
# ============================================================================

remove_tool() {
    local cat="$1" tool="$2"
    local method binary install_path

    method="$(get_tool_field "$cat" "$tool" "install_method")"
    binary="$(get_tool_field "$cat" "$tool" "binary")"
    install_path="$(get_tool_field "$cat" "$tool" "install_path")"

    case "$method" in
        apt)
            local pkg
            pkg="$(get_tool_field "$cat" "$tool" "apt_package")"
            if dpkg -l "$pkg" &>/dev/null; then
                info "  Removing apt package: ${BOLD}${pkg}${NC}"
                if sudo apt-get remove -y -qq "$pkg" 2>>"${LOG_FILE}"; then
                    REMOVED=$((REMOVED + 1))
                    success "  ${pkg} removed"
                else
                    FAILED=$((FAILED + 1))
                    fail "  Failed to remove ${pkg}"
                fi
            else
                SKIPPED=$((SKIPPED + 1))
            fi
            ;;
        pip)
            local pkg
            pkg="$(get_tool_field "$cat" "$tool" "pip_package")"
            if [[ -d "${VENV_PATH}" ]] && "${VENV_PATH}/bin/pip" show "$pkg" &>/dev/null 2>&1; then
                info "  Removing pip package: ${BOLD}${pkg}${NC}"
                if "${VENV_PATH}/bin/pip" uninstall -y "$pkg" 2>/dev/null; then
                    # Remove symlink
                    if [[ -n "$binary" ]]; then
                        rm -f "/usr/local/bin/${binary}" 2>/dev/null || true
                    fi
                    REMOVED=$((REMOVED + 1))
                    success "  ${pkg} removed"
                else
                    FAILED=$((FAILED + 1))
                    fail "  Failed to remove ${pkg}"
                fi
            else
                SKIPPED=$((SKIPPED + 1))
            fi
            ;;
        go)
            if [[ -n "$binary" ]] && command -v "$binary" &>/dev/null; then
                info "  Removing Go binary: ${BOLD}${binary}${NC}"
                rm -f "$(command -v "$binary")" 2>/dev/null || true
                rm -f "/usr/local/bin/${binary}" 2>/dev/null || true
                rm -f "${HOME}/go/bin/${binary}" 2>/dev/null || true
                REMOVED=$((REMOVED + 1))
                success "  ${binary} removed"
            else
                SKIPPED=$((SKIPPED + 1))
            fi
            ;;
        git)
            [[ -z "$install_path" ]] && install_path="${INSTALL_BASE}/${tool}"
            if [[ -d "$install_path" ]]; then
                info "  Removing repository: ${BOLD}${install_path}${NC}"
                sudo rm -rf "$install_path"
                # Remove any symlinks
                if [[ -n "$binary" ]]; then
                    rm -f "/usr/local/bin/${binary}" 2>/dev/null || true
                fi
                REMOVED=$((REMOVED + 1))
                success "  ${tool} removed"
            else
                SKIPPED=$((SKIPPED + 1))
            fi
            ;;
        snap)
            local pkg
            pkg="$(get_tool_field "$cat" "$tool" "snap_package")"
            if snap list "$pkg" &>/dev/null 2>&1; then
                info "  Removing snap: ${BOLD}${pkg}${NC}"
                if sudo snap remove "$pkg" 2>/dev/null; then
                    REMOVED=$((REMOVED + 1))
                    success "  ${pkg} removed"
                else
                    FAILED=$((FAILED + 1))
                fi
            else
                SKIPPED=$((SKIPPED + 1))
            fi
            ;;
        script)
            if [[ -n "$binary" ]] && command -v "$binary" &>/dev/null; then
                info "  Removing script-installed binary: ${BOLD}${binary}${NC}"
                rm -f "$(command -v "$binary")" 2>/dev/null || true
                REMOVED=$((REMOVED + 1))
            else
                SKIPPED=$((SKIPPED + 1))
            fi
            ;;
        *)
            SKIPPED=$((SKIPPED + 1))
            ;;
    esac
}

remove_custom_tools() {
    info "Removing custom CyberSec utilities..."
    local custom_tools
    custom_tools="$(jq -r '.custom_tools | keys[]' "${CONFIG_FILE}" 2>/dev/null || echo "")"

    for tool in $custom_tools; do
        local binary
        binary="$(jq -r ".custom_tools.\"${tool}\".binary // empty" "${CONFIG_FILE}")"
        if [[ -n "$binary" && -f "/usr/local/bin/${binary}" ]]; then
            rm -f "/usr/local/bin/${binary}"
            REMOVED=$((REMOVED + 1))
            success "  Removed custom tool: ${binary}"
        fi
    done
}

remove_config_files() {
    local tool="$1"
    local config_paths=("$HOME/.${tool}" "$HOME/.config/${tool}" "/etc/${tool}")
    for path in "${config_paths[@]}"; do
        if [[ -d "$path" || -f "$path" ]]; then
            info "  Removing config: ${path}"
            sudo rm -rf "$path"
        fi
    done
}

cleanup_system() {
    info "Cleaning up system..."
    sudo apt-get autoremove -y -qq 2>/dev/null
    sudo apt-get autoclean -qq 2>/dev/null
    success "System cleanup complete"
}

# ============================================================================
# Removal Modes
# ============================================================================

remove_all() {
    info "Removing ${BOLD}ALL${NC} installed tools..."
    echo ""

    for cat in $(get_categories); do
        local label icon
        label="$(get_category_label "$cat")"
        icon="$(get_category_icon "$cat")"
        echo -e "${icon} ${BOLD}${label}${NC}"

        for tool in $(get_tools_in_category "$cat"); do
            remove_tool "$cat" "$tool"
        done
        echo ""
    done

    remove_custom_tools

    # Ask about venv removal
    if [[ -d "${VENV_PATH}" ]]; then
        echo ""
        read -r -p "Remove Python virtualenv at ${VENV_PATH}? (y/n) " answer
        if [[ "$answer" =~ ^[Yy]$ ]]; then
            sudo rm -rf "${VENV_PATH}"
            success "Virtual environment removed"
        fi
    fi

    # Ask about install base removal
    if [[ -d "${INSTALL_BASE}" ]]; then
        read -r -p "Remove tools directory at ${INSTALL_BASE}? (y/n) " answer
        if [[ "$answer" =~ ^[Yy]$ ]]; then
            sudo rm -rf "${INSTALL_BASE}"
            success "Tools directory removed"
        fi
    fi

    cleanup_system
}

remove_category() {
    local target_cat="$1"

    if ! jq -e ".categories.\"${target_cat}\"" "${CONFIG_FILE}" &>/dev/null; then
        fail "Unknown category: ${target_cat}"
        exit 1
    fi

    local label icon
    label="$(get_category_label "$target_cat")"
    icon="$(get_category_icon "$target_cat")"
    info "Removing category: ${icon} ${BOLD}${label}${NC}"
    echo ""

    for tool in $(get_tools_in_category "$target_cat"); do
        remove_tool "$target_cat" "$tool"
    done

    cleanup_system
}

remove_single_tool() {
    local target_tool="$1"

    local found_cat=""
    for cat in $(get_categories); do
        if jq -e ".categories.\"${cat}\".tools.\"${target_tool}\"" "${CONFIG_FILE}" &>/dev/null; then
            found_cat="$cat"
            break
        fi
    done

    if [[ -z "$found_cat" ]]; then
        fail "Tool '${target_tool}' not found in config"
        exit 1
    fi

    info "Removing tool: ${BOLD}${target_tool}${NC}"
    remove_tool "$found_cat" "$target_tool"
    remove_config_files "$target_tool"
    cleanup_system
}

# ============================================================================
# Usage
# ============================================================================

usage() {
    echo -e "${BOLD}Usage:${NC} sudo ./remove_tools.sh [OPTIONS]"
    echo ""
    echo -e "${BOLD}Options:${NC}"
    echo -e "  ${GREEN}--all${NC}                Remove all installed tools"
    echo -e "  ${GREEN}--category${NC} <name>    Remove tools in a specific category"
    echo -e "  ${GREEN}--tool${NC} <name>         Remove a single tool"
    echo -e "  ${GREEN}--help${NC}                Show this help message"
    echo ""
}

# ============================================================================
# Summary
# ============================================================================

print_summary() {
    echo ""
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "${BOLD}  Removal Summary${NC}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "  ${GREEN}✓ Removed:${NC}   ${REMOVED}"
    echo -e "  ${YELLOW}⊘ Skipped:${NC}   ${SKIPPED} ${DIM}(not installed)${NC}"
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

    if [[ $# -eq 0 ]]; then
        usage
        exit 0
    fi

    echo "=== CyberSec Tools Removal — $(date) ===" > "${LOG_FILE}"

    # Safety confirmation
    echo -e "${YELLOW}${BOLD}⚠  WARNING:${NC} This will remove cybersecurity tools and their data."
    echo -e "${YELLOW}   Make sure you have backed up any important configurations.${NC}"
    echo ""
    read -r -p "Continue with removal? (y/n) " confirm
    if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
        info "Removal cancelled by user"
        exit 0
    fi
    echo ""

    # Parse arguments
    case "${1:-}" in
        --all)          remove_all ;;
        --category)     remove_category "${2:?Missing category name}" ;;
        --tool)         remove_single_tool "${2:?Missing tool name}" ;;
        --help|-h)      usage; exit 0 ;;
        *)              fail "Unknown option: $1"; usage; exit 1 ;;
    esac

    print_summary
}

main "$@"