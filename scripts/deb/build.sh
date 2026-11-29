#!/usr/bin/env bash
# ============================================================================
# scripts/deb/build.sh — Build Tracearch .deb package
# ============================================================================
#
# Usage:
#   cd /opt/data/tracearch
#   chmod +x scripts/deb/build.sh
#   ./scripts/deb/build.sh
#
# What it does:
#   1. Sources environment (build options) from scripts/deb/build_options.env.
#   2. Rebuilds the Tauri app in release mode if needed.
#   3. Assembles the Debian filesystem tree into scripts/deb/deb-tmp/.
#   4. Calls dpkg-deb --build to produce the .deb file in the output dir.
#
# Output:
#   <output_dir>/tracearch_<version>-<release>_amd64.deb
#   (default: deb_dist/ in the project root)
#
# Environment (via scripts/deb/build_options.env):
#   TRACEARCH_DEB_VERSION   package version (default: 0.1.0)
#   TRACEARCH_DEB_RELEASE   Debian release field (default: 1)
#   TRACEARCH_DEB_DIR       source root (default: repository root)
#   TRACEARCH_DEB_OUT       output directory (default: deb_dist)
#
# Dependencies (Debian/Ubuntu host):
#   dpkg-deb, dpkg-divert (from dpkg package)
# ============================================================================

set -euo pipefail

# ─── Load build options ────────────────────────────────────────────────────
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
BUILD_OPTIONS="${SCRIPT_DIR}/build_options.env"

if [[ -f "${BUILD_OPTIONS}" ]]; then
  # shellcheck source=/dev/null
  source "${BUILD_OPTIONS}"
fi

# Defaults
: "${TRACEARCH_DEB_VERSION:=0.1.0}"
: "${TRACEARCH_DEB_RELEASE:=1}"
: "${TRACEARCH_DEB_DIR:=${PROJECT_ROOT}}"
: "${TRACEARCH_DEB_OUT:=${PROJECT_ROOT}/deb_dist}"

# Sanity checks
if [[ ! -d "${TRACEARCH_DEB_DIR}" ]]; then
  echo "ERROR: Project root not found: ${TRACEARCH_DEB_DIR}" >&2
  exit 1
fi

if ! command -v dpkg-deb &>/dev/null; then
  echo "ERROR: dpkg-deb not found. Install dpkg (e.g. 'apt-get install dpkg')." >&2
  exit 1
fi

# ─── Step 1: Ensure the app is built in release mode ──────────────────────
echo "==> [1/6] Building Tracearch in release mode..."
if ! cargo build -p app --release; then
  echo "ERROR: cargo build failed" >&2
  exit 1
fi

BINARY="${TRACEARCH_DEB_DIR}/target/release/app"
if [[ ! -x "${BINARY}" ]]; then
  echo "ERROR: Tauri binary not found after build: ${BINARY}" >&2
  exit 1
fi
echo "     Binary produced: ${BINARY} ($(stat -c%s "${BINARY}") bytes)"

# ─── Step 2: Sanity-check the binary ├───
echo "==> [2/6] Verifying binary integrity..."
if ! head -c 4 "${BINARY}" | od -An -tx1 | grep -q "7f 45 4c 46"; then
  echo "ERROR: Binary is not an ELF file." >&2
  exit 1
fi
echo "     OK: ELF64 binary confirmed."

# ─── Step 3: Assemble Debian filesystem tree ──────────────────────────────
DEB_TMP="${TRACEARCH_DEB_DIR}/scripts/deb/deb-tmp"
DEB_CONTROL="${TRACEARCH_DEB_DIR}/scripts/deb/control"
DEB_OUT="${TRACEARCH_DEB_OUT}"
PKG_NAME="tracearch"
PKG_VERSION="${TRACEARCH_DEB_VERSION}"
PKG_RELEASE="${TRACEARCH_DEB_RELEASE}"
ARCH="amd64"

echo "==> [3/6] Assembling Debian filesystem tree..."
rm -rf "${DEB_TMP}" "${DEB_OUT}" 2>/dev/null || true
mkdir -p "${DEB_TMP}/${PKG_NAME}/DEBIAN"
mkdir -p "${DEB_TMP}/${PKG_NAME}/usr/bin"
mkdir -p "${DEB_TMP}/${PKG_NAME}/usr/share/tracearch"

# ── Copy the Tauri binary ──
INSTALL_BASE="${DEB_TMP}/${PKG_NAME}"
cp "${BINARY}" "${INSTALL_BASE}/usr/bin/tracearch"
chmod 755 "${INSTALL_BASE}/usr/bin/tracearch"
echo "     Binary installed to usr/bin/tracearch"

# ── Copy the frontend assets ──
# Vite builds to web/dist/; we copy it into share/tracearch/
if [[ -d "${TRACEARCH_DEB_DIR}/web/dist" ]]; then
  cp -a "${TRACEARCH_DEB_DIR}/web/dist/." "${INSTALL_BASE}/usr/share/tracearch/"
  echo "     Frontend assets installed to usr/share/tracearch/"
else
  echo "WARNING: web/dist/ not found – no frontend assets will be bundled."
fi

# ── Copy icons ──
ICON_DIR="${INSTALL_BASE}/usr/share/tracearch/icons"
if [[ -d "${TRACEARCH_DEB_DIR}/src-tauri/icons" ]]; then
  mkdir -p "${ICON_DIR}"
  cp -a "${TRACEARCH_DEB_DIR}/src-tauri/icons/"* "${ICON_DIR}/"
  echo "     Icons installed to usr/share/tracearch/icons/"
fi

# ── Install default config template ──
CONFIG_DIR="${INSTALL_BASE}/etc/tracearch"
mkdir -p "${CONFIG_DIR}"
if [[ -f "${TRACEARCH_DEB_DIR}/config.example.toml" ]]; then
  cp "${TRACEARCH_DEB_DIR}/config.example.toml" "${CONFIG_DIR}/tracearch.toml"
  echo "     Config template installed to etc/tracearch/"
fi

# ─── Step 4: Write DEBIAN/control ─────────────────────────────────────────
echo "==> [4/6] Writing DEBIAN/control..."
cat > "${DEB_TMP}/${PKG_NAME}/DEBIAN/control" <<EOF
Package: tracearch
Version: ${PKG_VERSION}-${PKG_RELEASE}
Section: utils
Priority: optional
Architecture: ${ARCH}
Depends: libc6 (>= 2.34), libgtk-4-1 (>= 4.10), libwebkit2gtk-4.1-0 (>= 2.41.90), libstdc++6 (>= 9)
Maintainer: Tracearch <tracearch@localhost>
Description: Local-first AI PCB EDA desktop application
 Tracerach is a hardware design tool that combines a native GPU-accelerated
 canvas renderer with an AI copilot driven by local LLMs. It imports and
 exports KiCad native files (.kicad_sch / .kicad_pcb) and provides DRC/ERC
 rule checking for your PCB designs.
EOF

# ─── Step 5: Build the .deb package ───────────────────────────────────────
DEB_FILE="${DEB_OUT}/tracearch_${PKG_VERSION}-${PKG_RELEASE}_${ARCH}.deb"
echo "==> [5/6] Building .deb package..."
mkdir -p "${DEB_OUT}"
if dpkg-deb --build "${DEB_TMP}/${PKG_NAME}" "${DEB_FILE}"; then
  echo "     Package built: ${DEB_FILE}"
else
  echo "ERROR: dpkg-deb --build failed" >&2
  exit 1
fi

# ─── Step 6: Report ────────────────────────────────────────────────────────
echo "==> [6/6] Done."
echo ""
echo "  Package: ${PKG_NAME}"
echo "  Version: ${PKG_VERSION}-${PKG_RELEASE}"
echo "  Architecture: ${ARCH}"
echo "  File: ${DEB_FILE}"
echo "  Size: $(stat -c%s "${DEB_FILE}") bytes"
echo ""
echo "  To install on a Debian/Ubuntu system:"
echo "    sudo dpkg -i ${DEB_FILE}"
echo "  To clean up the build tree:"
echo "    rm -rf ${DEB_TMP}"

exit 0

