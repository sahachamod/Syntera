#!/bin/sh
set -e

# ═══════════════════════════════════════════════════════════════
#  Syntara Framework — Complete Installer
#
#  One line to install everything:
#    curl -sSf https://raw.githubusercontent.com/sahachamod/Syntera/main/install.sh | sh
#
#  What it does:
#    1. Installs Rust toolchain (if not installed)
#    2. Installs Syntara CLI (pre-built binary or from source)
#    3. Verifies installation
#    4. Ready to run: syntara new my-app
# ═══════════════════════════════════════════════════════════════

REPO="sahachamod/Syntera"
BINARY="syntara"
INSTALL_DIR="${SYNTARA_INSTALL_DIR:-/usr/local/bin}"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
CYAN='\033[0;36m'
DIM='\033[2m'
BOLD='\033[1m'
NC='\033[0m'

info()  { printf "  ${CYAN}${BOLD}info${NC}   %s\n" "$1"; }
ok()    { printf "  ${GREEN}${BOLD}  ok${NC}   %s\n" "$1"; }
warn()  { printf "  ${YELLOW}${BOLD}warn${NC}   %s\n" "$1"; }
err()   { printf "  ${RED}${BOLD}error${NC}  %s\n" "$1" >&2; exit 1; }
step()  { printf "\n  ${CYAN}${BOLD}[$1/$TOTAL_STEPS]${NC} %s\n" "$2"; }

TOTAL_STEPS=3

# ═══════════════════════════════════════════════════════════════
#  STEP 1: Ensure Rust is installed
# ═══════════════════════════════════════════════════════════════

ensure_rust() {
    step 1 "Checking Rust toolchain..."

    if command -v rustc >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then
        RUST_VERSION=$(rustc --version | cut -d' ' -f2)
        ok "Rust ${RUST_VERSION} already installed"
        return 0
    fi

    info "Rust not found — installing via rustup..."

    if command -v curl >/dev/null 2>&1; then
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --quiet
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- https://sh.rustup.rs | sh -s -- -y --quiet
    else
        err "curl or wget is required to install Rust"
    fi

    # Source the cargo env so we can use it immediately
    if [ -f "$HOME/.cargo/env" ]; then
        . "$HOME/.cargo/env"
    elif [ -f "$HOME/.cargo/bin/cargo" ]; then
        export PATH="$HOME/.cargo/bin:$PATH"
    fi

    if ! command -v cargo >/dev/null 2>&1; then
        err "Rust installation completed but cargo not found in PATH.\n\n  Please run:\n    source \$HOME/.cargo/env\n  Then re-run this installer."
    fi

    RUST_VERSION=$(rustc --version | cut -d' ' -f2)
    ok "Rust ${RUST_VERSION} installed successfully"
}

# ═══════════════════════════════════════════════════════════════
#  STEP 2: Install Syntara CLI
# ═══════════════════════════════════════════════════════════════

detect_target() {
    OS="$(uname -s)"
    ARCH="$(uname -m)"

    case "$OS" in
        Linux)
            case "$ARCH" in
                x86_64)  TARGET="x86_64-unknown-linux-gnu" ;;
                aarch64) TARGET="aarch64-unknown-linux-gnu" ;;
                *)       TARGET="" ;;
            esac
            ;;
        Darwin)
            case "$ARCH" in
                x86_64)  TARGET="x86_64-apple-darwin" ;;
                arm64)   TARGET="aarch64-apple-darwin" ;;
                *)       TARGET="" ;;
            esac
            ;;
        MINGW*|MSYS*|CYGWIN*)
            TARGET="x86_64-pc-windows-msvc"
            ;;
        *)
            TARGET=""
            ;;
    esac
}

try_binary_install() {
    detect_target

    if [ -z "$TARGET" ]; then
        return 1
    fi

    # Check if a release exists
    if command -v curl >/dev/null 2>&1; then
        VERSION=$(curl -sSf "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/' || true)
    elif command -v wget >/dev/null 2>&1; then
        VERSION=$(wget -qO- "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/' || true)
    fi

    if [ -z "$VERSION" ]; then
        return 1
    fi

    ARCHIVE_EXT="tar.gz"
    if echo "$TARGET" | grep -q "windows"; then
        ARCHIVE_EXT="zip"
    fi

    URL="https://github.com/${REPO}/releases/download/${VERSION}/${BINARY}-${TARGET}.${ARCHIVE_EXT}"
    TMPDIR=$(mktemp -d)
    ARCHIVE="${TMPDIR}/${BINARY}.${ARCHIVE_EXT}"

    info "Downloading Syntara ${VERSION} for ${TARGET}..."

    DOWNLOAD_OK=true
    if command -v curl >/dev/null 2>&1; then
        curl -sSfL "$URL" -o "$ARCHIVE" 2>/dev/null || DOWNLOAD_OK=false
    else
        wget -q "$URL" -O "$ARCHIVE" 2>/dev/null || DOWNLOAD_OK=false
    fi

    if [ "$DOWNLOAD_OK" = false ]; then
        rm -rf "$TMPDIR"
        return 1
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
    ok "Syntara CLI ${VERSION} installed (pre-built binary)"
    return 0
}

install_from_source() {
    info "Building from source (this takes 1-2 minutes)..."
    cargo install --git "https://github.com/${REPO}.git" syntara-cli --force 2>&1 | while IFS= read -r line; do
        case "$line" in
            *Compiling*) printf "  ${DIM}  ...  %s${NC}\n" "$line" ;;
        esac
    done
    ok "Syntara CLI installed from source"
}

install_syntara() {
    step 2 "Installing Syntara CLI..."

    # Already installed?
    if command -v syntara >/dev/null 2>&1; then
        CURRENT=$(syntara --version 2>/dev/null || echo "unknown")
        ok "Syntara CLI already installed (${CURRENT})"
        warn "To upgrade, run: cargo install --git https://github.com/${REPO}.git syntara-cli --force"
        return 0
    fi

    # Try pre-built binary first (fast, no compile needed)
    if try_binary_install; then
        return 0
    fi

    # Fallback: build from source
    info "No pre-built binary available — building from source..."
    install_from_source
}

# ═══════════════════════════════════════════════════════════════
#  STEP 3: Verify
# ═══════════════════════════════════════════════════════════════

verify_install() {
    step 3 "Verifying installation..."

    # Check cargo bin path
    if ! command -v syntara >/dev/null 2>&1; then
        if [ -f "$HOME/.cargo/bin/syntara" ]; then
            export PATH="$HOME/.cargo/bin:$PATH"
        fi
    fi

    if command -v syntara >/dev/null 2>&1; then
        SYNTARA_VERSION=$(syntara --version 2>/dev/null || echo "installed")
        ok "syntara is available in PATH (${SYNTARA_VERSION})"
    else
        warn "syntara installed but not in PATH"
        info "Add this to your shell profile (~/.bashrc, ~/.zshrc, etc.):"
        printf "\n    ${CYAN}export PATH=\"\$HOME/.cargo/bin:\$PATH\"${NC}\n\n"
        info "Then restart your terminal or run:"
        printf "\n    ${CYAN}source \$HOME/.cargo/env${NC}\n\n"
    fi

    if command -v rustc >/dev/null 2>&1; then
        ok "rustc $(rustc --version | cut -d' ' -f2)"
    fi
    if command -v cargo >/dev/null 2>&1; then
        ok "cargo $(cargo --version | cut -d' ' -f2)"
    fi
}

# ═══════════════════════════════════════════════════════════════
#  MAIN
# ═══════════════════════════════════════════════════════════════

main() {
    printf "\n"
    printf "  ${CYAN}${BOLD}╔══════════════════════════════════════════════════╗${NC}\n"
    printf "  ${CYAN}${BOLD}║${NC}  ${BOLD}Syntara Framework${NC} — Complete Setup              ${CYAN}${BOLD}║${NC}\n"
    printf "  ${CYAN}${BOLD}║${NC}  ${DIM}Post-quantum secure. 100+ databases.${NC}            ${CYAN}${BOLD}║${NC}\n"
    printf "  ${CYAN}${BOLD}║${NC}  ${DIM}Production-ready. Laravel-inspired DX.${NC}          ${CYAN}${BOLD}║${NC}\n"
    printf "  ${CYAN}${BOLD}╚══════════════════════════════════════════════════╝${NC}\n"
    printf "\n"

    ensure_rust
    install_syntara
    verify_install

    printf "\n"
    printf "  ${GREEN}${BOLD}══════════════════════════════════════════════════${NC}\n"
    printf "  ${GREEN}${BOLD}  Installation complete!${NC}\n"
    printf "  ${GREEN}${BOLD}══════════════════════════════════════════════════${NC}\n"
    printf "\n"
    printf "  ${BOLD}Create your first project:${NC}\n"
    printf "\n"
    printf "    ${CYAN}syntara new my-app${NC}\n"
    printf "    ${CYAN}cd my-app${NC}\n"
    printf "    ${CYAN}syntara serve${NC}\n"
    printf "\n"
    printf "  ${BOLD}Or with recommended defaults:${NC}\n"
    printf "\n"
    printf "    ${CYAN}syntara new my-app --defaults${NC}\n"
    printf "\n"
    printf "  ${DIM}Docs: https://github.com/${REPO}${NC}\n"
    printf "\n"
}

main
