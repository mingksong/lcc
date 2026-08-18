#!/bin/sh
# Install lcc from GitHub Releases. No sudo. No rustc.
set -eu

REPO="mingksong/lcc"
BASE="https://github.com/${REPO}/releases/latest/download"
INSTALL_DIR="${LCC_INSTALL_DIR:-${HOME}/.local/bin}"

die() {
  printf 'lcc: %s\n' "$*" >&2
  exit 1
}

if [ "${OS:-}" = "Windows_NT" ]; then
  die "Windows is not supported. Use macOS or Linux."
fi

os=$(uname -s 2>/dev/null | tr '[:upper:]' '[:lower:]') || die "cannot detect OS"
arch=$(uname -m 2>/dev/null) || die "cannot detect arch"

case "$os" in
  darwin) triple_os="apple-darwin" ;;
  linux) triple_os="unknown-linux-gnu" ;;
  mingw*|msys*|cygwin*)
    die "Windows is not supported. Use macOS or Linux."
    ;;
  *)
    die "unsupported OS '$os' (need darwin or linux)."
    ;;
esac

case "$arch" in
  x86_64|amd64) rust_arch="x86_64" ;;
  arm64|aarch64) rust_arch="aarch64" ;;
  *)
    die "unsupported arch '$arch' (need amd64 or arm64)."
    ;;
esac

asset="lcc-${rust_arch}-${triple_os}"
url="${BASE}/${asset}"
sum_url="${url}.sha256"

command -v curl >/dev/null 2>&1 || die "curl is required."

tmp=$(mktemp -d 2>/dev/null) || die "cannot create temp dir"
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT INT HUP TERM

curl -fsSL "$url" -o "${tmp}/${asset}" || die "download failed: ${url}"
curl -fsSL "$sum_url" -o "${tmp}/${asset}.sha256" || die "download failed: ${sum_url}"

# Checksum file is `HASH  filename`. Verify in that directory.
(
  cd "$tmp"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c "${asset}.sha256"
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 -c "${asset}.sha256"
  else
    die "need sha256sum or shasum to verify the download."
  fi
) || die "checksum mismatch for ${asset}."

mkdir -p "$INSTALL_DIR" || die "cannot create ${INSTALL_DIR} (no sudo; set LCC_INSTALL_DIR)."
if [ ! -w "$INSTALL_DIR" ]; then
  die "${INSTALL_DIR} is not writable (no sudo; set LCC_INSTALL_DIR)."
fi

cp "${tmp}/${asset}" "${INSTALL_DIR}/lcc"
chmod 755 "${INSTALL_DIR}/lcc"

printf 'lcc: installed %s\n' "${INSTALL_DIR}/lcc"

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*) ;;
  *)
    printf 'lcc: add to PATH: export PATH="%s:$PATH"\n' "$INSTALL_DIR"
    ;;
esac
