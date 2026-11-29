#!/usr/bin/env bash
# ============================================================================
# scripts/deb/install.sh — Install the Tracearch .deb package
# ============================================================================
#
# Usage:
#   sudo bash scripts/deb/install.sh /path/to/tracearch_0.1.0-1_amd64.deb
#
# What it does:
#   1. Verifies dpkg/deb is available.
#   2. Checks the .deb file exists and is readable.
#   3. Stores the current working directory so the user can return.
#   4. Runs `sudo dpkg -i <deb-file>`.
#   5. Prints a clear message with next steps.
#
# Exit codes:
#   0  success
#   1  usage / missing file / dpkg failure
# ============================================================================

set -euo pipefail

# ─── Usage ─────────────────────────────────────────────────────────────────
usage() {
  echo "Usage: sudo bash $(basename "$0") /path/to/tracearch_<ver>_amd64.deb" >&2
  exit 1
}

# ─── Resolve the .deb file ─────────────────────────────────────────────────
if [[ $# -ne 1 ]] || [[ ! -f "${1}" ]]; then
  echo "ERROR: missing or invalid .deb file" >&2
  usage
fi

DEB_FILE="${1}"
if [[ ! -r "${DEB_FILE}" ]]; then
  echo "ERROR: .deb file is not readable: ${DEB_FILE}" >&2
  exit 1
fi

# ─── Verify dpkg is available ──────────────────────────────────────────────
if ! command -v dpkg &>/dev/null; then
  echo "ERROR: dpkg is not installed." >&2
  echo "       Install dpkg (e.g. 'apt-get install dpkg')." >&2
  exit 1
fi

if ! command -v dpkg-deb &>/dev/null; then
  echo "ERROR: dpkg-deb is not installed." >&2
  exit 1
fi

# ─── Show what will be installed ───────────────────────────────────────────
echo "==> Tracearch .deb installer"
echo "     .deb file: ${DEB_FILE}"
echo "     working dir: $(pwd)"
echo ""
echo "   This will install tracearch to /usr/bin/tracearch"
echo "   and the frontend assets to /usr/share/tracearch/"
echo ""

# ─── Confirm ───────────────────────────────────────────────────────────────
read -r -p "Continue? [y/N] " confirm
case "${confirm}" in
  y|Y)
    ;;
  *)
    echo "Aborted."
    exit 1
    ;;
esac

# ─── Install ───────────────────────────────────────────────────────────────
echo ""
echo "==> Installing via dpkg..."
if sudo dpkg -i "${DEB_FILE}"; then
  echo "     dpkg install: OK"
else
  echo "ERROR: dpkg -i failed. Attempting to fix missing dependencies..."
  # Try to auto-resolve dependencies with apt if dpkg can't continue
  if sudo apt-get -f install -y; then
    echo "     Dependency fixes applied."
  else
    echo "ERROR: dpkg -i failed and apt-get -f install also failed." >&2
    exit 1
  fi
fi

# ─── Post-install summary ───────────────────────────────────────────────────
echo ""
echo "==> Installation complete."
echo ""
echo "  Binary:      /usr/bin/tracearch"
echo "  Frontend:    /usr/share/tracearch/"
echo "  Config:      /etc/tracearch/tracearch.toml (if present)"
echo ""
echo "  Launch with:"
echo "    tracearch"
echo "  or:"
echo "    /usr/bin/tracearch"
echo ""
echo "  To run from a terminal (shows logs):"
echo "    tracearch"

exit 0

