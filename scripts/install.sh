#!/usr/bin/env bash
set -euo pipefail

REPO="uranium89/vnx-terminal"
BIN_NAME="vnx"
INSTALL_DIR="${VNX_INSTALL_DIR:-$HOME/.local/bin}"

detect_asset() {
  local os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}:${arch}" in
    Linux:x86_64|Linux:amd64) echo "linux-x86_64" ;;
    Darwin:arm64|Darwin:aarch64) echo "macos-arm64" ;;
    Darwin:x86_64) echo "macos-x86_64" ;;
    *)
      echo "Unsupported platform: ${os}/${arch}" >&2
      echo "Build from source with: cargo install --git https://github.com/${REPO}.git" >&2
      exit 1
      ;;
  esac
}

verify_checksum() {
  local file="$1" checksums="$2"
  local expected actual
  expected="$(grep " ${file}$" "${checksums}" | awk '{print $1}')"
  if [ -z "${expected}" ]; then
    echo "Warning: no checksum entry found for ${file}" >&2
    return 0
  fi
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "${file}" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "${file}" | awk '{print $1}')"
  else
    echo "Warning: sha256sum/shasum not found, skipping verification" >&2
    return 0
  fi
  if [ "${expected}" != "${actual}" ]; then
    echo "Checksum mismatch for ${file}!" >&2
    echo "  expected: ${expected}" >&2
    echo "  actual:   ${actual}" >&2
    exit 1
  fi
  echo "Checksum verified OK."
}

main() {
  local asset tag archive base_url tmpdir
  asset="$(detect_asset)"

  if [ -n "${VNX_VERSION:-}" ]; then
    tag="${VNX_VERSION}"
  else
    tag="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name"' | head -n1 | cut -d'"' -f4)"
  fi

  if [ -z "${tag}" ]; then
    echo "Could not resolve latest release tag for ${REPO}" >&2
    exit 1
  fi

  archive="vnx-${tag}-${asset}.tar.gz"
  base_url="https://github.com/${REPO}/releases/download/${tag}"
  tmpdir="$(mktemp -d)"
  trap 'rm -rf "${tmpdir}"' EXIT

  echo "Downloading ${archive} (${tag})..."
  curl -fsSL "${base_url}/${archive}" -o "${tmpdir}/${archive}"
  curl -fsSL "${base_url}/checksums.sha256" -o "${tmpdir}/checksums.sha256"

  (cd "${tmpdir}" && verify_checksum "${archive}" "checksums.sha256")

  tar -xzf "${tmpdir}/${archive}" -C "${tmpdir}"
  mkdir -p "${INSTALL_DIR}"
  install -m 755 "${tmpdir}/${BIN_NAME}" "${INSTALL_DIR}/${BIN_NAME}"

  echo "Installed ${BIN_NAME} ${tag} to ${INSTALL_DIR}/${BIN_NAME}"
  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *) echo "Add ${INSTALL_DIR} to your PATH: export PATH=\"${INSTALL_DIR}:\$PATH\"" ;;
  esac
}

main "$@"
