#!/bin/sh
set -e

REPO="sahachamod/Syntera"
BINARY="syntara"
INSTALL_DIR="${SYNTARA_INSTALL_DIR:-/usr/local/bin}"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
CYAN='\033[0;36m'
DIM='\033[2m'
BOLD='\033[1m'
NC='\033[0m'

info()  { printf "${CYAN}${BOLD}info${NC}  %s\n" "$1"; }
ok()    { printf "${GREEN}${BOLD}  ok${NC}  %s\n" "$1"; }
err()   { printf "${RED}${BOLD}error${NC} %s\n" "$1" >&2; exit 1; }

# ── Detect platform ──
detect_target() {
    OS="$(uname -s)"
    ARCH="$(uname -m)"

    case "$OS" in
        Linux)
            case "$ARCH" in
                x86_64)  TARGET="x86_64-unknown-linux-gnu" ;;
                aarch64) TARGET="aarch64-unknown-linux-gnu" ;;
                *)       err "Unsupported architecture: $ARCH" ;;
            esac
            ;;
        Darwin)
            case "$ARCH" in
                x86_64)  TARGET="x86_64-apple-darwin" ;;
                arm64)   TARGET="aarch64-apple-darwin" ;;
                *)       err "Unsupported architecture: $ARCH" ;;
            esac
            ;;
        MINGW*|MSYS*|CYGWIN*)
            TARGET="x86_64-pc-windows-msvc"
            ;;
        *)
            err "Unsupported OS: $OS"
            ;;
    esac
}

# ── Get latest version ──
get_latest_version() {
    if command -v curl >/dev/null 2>&1; then
        VERSION=$(curl -sSf "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/')
    elif command -v wget >/dev/null 2>&1; then
        VERSION=$(wget -qO- "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/')
    else
        err "curl or wget required"
    fi

    if [ -z "$VERSION" ]; then
        err "Could not determine latest version. No releases found.\n\n  Install from source instead:\n    cargo install --git https://github.com/${REPO}.git syntara-cli"
    fi
}

# ── Download and install ──
download_and_install() {
    ARCHIVE_EXT="tar.gz"
    if echo "$TARGET" | grep -q "windows"; then
        ARCHIVE_EXT="zip"
    fi

    URL="https://github.com/${REPO}/releases/download/${VERSION}/${BINARY}-${TARGET}.${ARCHIVE_EXT}"
    TMPDIR=$(mktemp -d)
    ARCHIVE="${TMPDIR}/${BINARY}.${ARCHIVE_EXT}"

    info "Downloading Syntara ${VERSION} for ${TARGET}..."

    if command -v curl >/dev/null 2>&1; then
        curl -sSfL "$URL" -o "$ARCHIVE" || err "Download failed. URL: $URL"
    else
        wget -q "$URL" -O "$ARCHIVE" || err "Download failed. URL: $URL"
    fi

    info "Extracting..."

    if [ "$ARCHIVE_EXT" = "tar.gz" ]; then
        tar xzf "$ARCHIVE" -C "$TMPDIR"
    else
        unzip -q "$ARCHIVE" -d "$TMPDIR"
    fi

    info "Installing to ${INSTALL_DIR}..."

    if [ -w "$INSTALL_DIR" ]; then
        mv "${TMPDIR}/${BINARY}" "${INSTALL_DIR}/${BINARY}"
        chmod +x "${INSTALL_DIR}/${BINARY}"
    else
        sudo mv "${TMPDIR}/${BINARY}" "${INSTALL_DIR}/${BINARY}"
        sudo chmod +x "${INSTALL_DIR}/${BINARY}"
    fi

    rm -rf "$TMPDIR"
}

# ── Main ──
main() {
    printf "\n"
    printf "  ${CYAN}${BOLD}Syntara Framework Installer${NC}\n"
    printf "  ${DIM}Post-quantum secure. 100+ databases. Production-ready.${NC}\n"
    printf "\n"

    detect_target
    info "Detected platform: ${TARGET}"

    get_latest_version
    info "Latest version: ${VERSION}"

    download_and_install

    ok "Syntara ${VERSION} installed successfully!"
    printf "\n"
    printf "  Get started:\n"
    printf "    ${CYAN}syntara new my-app${NC}\n"
    printf "    ${CYAN}cd my-app && syntara serve${NC}\n"
    printf "\n"
}

main
