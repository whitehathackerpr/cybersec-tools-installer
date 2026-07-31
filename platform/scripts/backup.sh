#!/usr/bin/env bash
# Encrypted backup of CyberSec OS managed state (manifest-aligned).
set -euo pipefail

DATA_DIR="${CYBERSEC_DATA_DIR:-}"
if [[ -z "$DATA_DIR" ]]; then
  if [[ -d "${HOME}/.local/share/cybersec-os" ]]; then
    DATA_DIR="${HOME}/.local/share/cybersec-os"
  elif [[ -d "${HOME}/Library/Application Support/cybersec-os" ]]; then
    DATA_DIR="${HOME}/Library/Application Support/cybersec-os"
  else
    DATA_DIR="${HOME}/.local/share/cybersec-os"
  fi
fi

BACKUP_ROOT="${DATA_DIR}/backups"
mkdir -p "${BACKUP_ROOT}"
STAMP="$(date +%Y%m%d_%H%M%S)"
ARCHIVE="${BACKUP_ROOT}/cybersec_backup_${STAMP}.tar.gz"
KEY_FILE="${BACKUP_ROOT}/.backup_key"

if [[ ! -f "${KEY_FILE}" ]]; then
  openssl rand -hex 32 > "${KEY_FILE}"
  chmod 600 "${KEY_FILE}" || true
fi

tar -C "${DATA_DIR}" -czf "${ARCHIVE}" cybersec.db plugins bin 2>/dev/null || \
  tar -C "${DATA_DIR}" -czf "${ARCHIVE}" .

ENC="${ARCHIVE}.enc"
openssl enc -aes-256-cbc -pbkdf2 -salt -in "${ARCHIVE}" -out "${ENC}" -pass "file:${KEY_FILE}"
rm -f "${ARCHIVE}"
echo "Encrypted backup: ${ENC}"
echo "Key file (keep offline): ${KEY_FILE}"
