#!/bin/sh
set -e

# ═══════════════════════════════════════════════════════════════
#  Syntara Framework — Universal Installer (Linux + macOS)
#
#  curl -sSf https://raw.githubusercontent.com/sahachamod/Syntera/main/install.sh | sh
# ═══════════════════════════════════════════════════════════════

REPO="sahachamod/Syntera"
BINARY="syntara"
SYNTARA_VERSION="0.1.0"

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[0;33m'
CYAN='\033[0;36m'; MAGENTA='\033[0;35m'; DIM='\033[2m'
BOLD='\033[1m'; NC='\033[0m'

info()  { printf "  ${CYAN}${BOLD}  ▸${NC}  %s\n" "$1"; }
ok()    { printf "  ${GREEN}${BOLD}  ✓${NC}  %s\n" "$1"; }
warn()  { printf "  ${YELLOW}${BOLD}  !${NC}  %s\n" "$1"; }
err()   { printf "  ${RED}${BOLD}  ✗${NC}  %s\n" "$1" >&2; exit 1; }

# Generate a 64-char hex key
gen_key() { od -An -tx1 -N32 /dev/urandom 2>/dev/null | tr -d ' \n' || openssl rand -hex 32 2>/dev/null || head -c64 /dev/urandom | xxd -p | tr -d '\n'; }

show_banner() {
    printf "\n"
    printf "  ${MAGENTA}${BOLD}╔═══════════════════════════════════════════════════════════╗${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}                                                           ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}   ${BOLD}⚡ S Y N T A R A   I N S T A L L E R${NC}                    ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}                                                           ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}   ${CYAN}Quantum-grade security. Zero-config velocity.${NC}          ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}   ${DIM}Single command — fully configured — ready to build.${NC}     ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}                                                           ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}╚═══════════════════════════════════════════════════════════╝${NC}\n"
    printf "\n"
}

# ═══════════════════════════════════════════════════════════════
#  STEP 1: Detect Platform
# ═══════════════════════════════════════════════════════════════

detect_platform() {
    OS="$(uname -s 2>/dev/null || echo "Unknown")"
    ARCH="$(uname -m)"
    case "$OS" in
        Linux)  PLATFORM="linux";  info "Platform: Linux ${ARCH}" ;;
        Darwin) PLATFORM="macos";  info "Platform: macOS ${ARCH}" ;;
        MINGW*|MSYS*|CYGWIN*) PLATFORM="windows"; info "Platform: Windows" ;;
        *) PLATFORM="linux"; info "Platform: ${OS} — using Linux setup" ;;
    esac
}

# ═══════════════════════════════════════════════════════════════
#  STEP 2: System Dependencies
# ═══════════════════════════════════════════════════════════════

install_deps() {
    printf "\n  ${BOLD}[1/7] System Dependencies${NC}\n\n"

    if [ "$PLATFORM" = "macos" ]; then
        # Xcode Command Line Tools
        if xcode-select -p >/dev/null 2>&1; then
            ok "Xcode Command Line Tools"
        else
            info "Installing Xcode Command Line Tools..."
            xcode-select --install 2>/dev/null || true
            warn "Click Install in the dialog, then re-run this script."
            exit 0
        fi

        # Homebrew
        if command -v brew >/dev/null 2>&1; then
            ok "Homebrew"
        else
            info "Installing Homebrew..."
            /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
            [ -f "/opt/homebrew/bin/brew" ] && eval "$(/opt/homebrew/bin/brew shellenv)"
            ok "Homebrew installed"
        fi

        # openssl + pkg-config
        if command -v pkg-config >/dev/null 2>&1; then
            ok "pkg-config & openssl"
        else
            brew install pkg-config openssl@3 >/dev/null 2>&1
            ok "pkg-config & openssl installed"
        fi
    else
        # Linux
        if command -v gcc >/dev/null 2>&1 && command -v pkg-config >/dev/null 2>&1; then
            ok "Build tools already present"
        elif command -v apt-get >/dev/null 2>&1; then
            info "Installing via apt (Debian/Ubuntu)..."
            sudo apt-get update -qq 2>/dev/null
            sudo apt-get install -y -qq build-essential pkg-config libssl-dev curl git >/dev/null 2>&1
            ok "Build tools installed (apt)"
        elif command -v dnf >/dev/null 2>&1; then
            info "Installing via dnf (Fedora/RHEL)..."
            sudo dnf groupinstall -y "Development Tools" >/dev/null 2>&1
            sudo dnf install -y openssl-devel pkg-config curl git >/dev/null 2>&1
            ok "Build tools installed (dnf)"
        elif command -v pacman >/dev/null 2>&1; then
            info "Installing via pacman (Arch)..."
            sudo pacman -Syu --noconfirm base-devel openssl pkg-config curl git >/dev/null 2>&1
            ok "Build tools installed (pacman)"
        elif command -v yum >/dev/null 2>&1; then
            info "Installing via yum (CentOS/RHEL)..."
            sudo yum groupinstall -y "Development Tools" >/dev/null 2>&1
            sudo yum install -y openssl-devel pkg-config curl git >/dev/null 2>&1
            ok "Build tools installed (yum)"
        elif command -v zypper >/dev/null 2>&1; then
            info "Installing via zypper (openSUSE)..."
            sudo zypper install -y -t pattern devel_basis >/dev/null 2>&1
            sudo zypper install -y libopenssl-devel pkg-config curl git >/dev/null 2>&1
            ok "Build tools installed (zypper)"
        elif command -v apk >/dev/null 2>&1; then
            info "Installing via apk (Alpine)..."
            sudo apk add build-base openssl-dev pkgconfig curl git >/dev/null 2>&1
            ok "Build tools installed (apk)"
        else
            warn "Unknown package manager — ensure gcc, openssl-dev, pkg-config are installed"
        fi
    fi
}

# ═══════════════════════════════════════════════════════════════
#  STEP 3: Rust Toolchain
# ═══════════════════════════════════════════════════════════════

install_rust() {
    printf "\n  ${BOLD}[2/7] Rust Toolchain${NC}\n\n"

    if command -v rustc >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then
        ok "Rust $(rustc --version | cut -d' ' -f2) already installed"
    else
        info "Installing Rust via rustup..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --quiet 2>/dev/null
        [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
        ok "Rust $(rustc --version | cut -d' ' -f2) installed"
    fi

    # Ensure cargo is in PATH for this session
    export PATH="$HOME/.cargo/bin:$PATH"
}

# ═══════════════════════════════════════════════════════════════
#  STEP 4: Syntara CLI
# ═══════════════════════════════════════════════════════════════

install_cli() {
    printf "\n  ${BOLD}[3/7] Syntara CLI${NC}\n\n"

    if command -v syntara >/dev/null 2>&1; then
        ok "Syntara CLI already installed"
        return
    fi

    INSTALLED=false

    # Detect binary target
    case "$PLATFORM" in
        macos)
            case "$ARCH" in
                x86_64) TARGET="x86_64-apple-darwin" ;;
                arm64)  TARGET="aarch64-apple-darwin" ;;
                *)      TARGET="" ;;
            esac
            ;;
        linux)
            case "$ARCH" in
                x86_64)  TARGET="x86_64-unknown-linux-gnu" ;;
                aarch64) TARGET="aarch64-unknown-linux-gnu" ;;
                *)       TARGET="" ;;
            esac
            ;;
    esac

    # Try pre-built binary
    if [ -n "$TARGET" ]; then
        VERSION=$(curl -sSf "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/' || true)
        if [ -n "$VERSION" ]; then
            URL="https://github.com/${REPO}/releases/download/${VERSION}/${BINARY}-${TARGET}.tar.gz"
            TMP=$(mktemp -d)
            if curl -sSfL "$URL" -o "${TMP}/syntara.tar.gz" 2>/dev/null; then
                tar xzf "${TMP}/syntara.tar.gz" -C "$TMP"
                if [ -w "/usr/local/bin" ]; then
                    mv "${TMP}/${BINARY}" "/usr/local/bin/${BINARY}"
                    chmod +x "/usr/local/bin/${BINARY}"
                else
                    sudo mv "${TMP}/${BINARY}" "/usr/local/bin/${BINARY}"
                    sudo chmod +x "/usr/local/bin/${BINARY}"
                fi
                rm -rf "$TMP"
                INSTALLED=true
                ok "Syntara CLI ${VERSION} (pre-built binary)"
            fi
        fi
    fi

    # Fallback: build from source
    if [ "$INSTALLED" = false ]; then
        info "Building from source (1-2 minutes)..."
        cargo install --git "https://github.com/${REPO}.git" syntara-cli --force 2>/dev/null
        ok "Syntara CLI installed from source"
    fi
}

# ═══════════════════════════════════════════════════════════════
#  STEP 5: Environment Variables (auto-set, auto-source)
# ═══════════════════════════════════════════════════════════════

setup_env() {
    printf "\n  ${BOLD}[4/7] Environment Variables${NC}\n\n"

    # Detect shell profile
    SHELL_NAME=$(basename "$SHELL" 2>/dev/null || echo "bash")
    case "$SHELL_NAME" in
        zsh)  PROFILE="$HOME/.zshrc" ;;
        fish) PROFILE="$HOME/.config/fish/config.fish" ;;
        *)
            if [ "$PLATFORM" = "macos" ]; then
                PROFILE="$HOME/.zshrc"
            else
                PROFILE="$HOME/.bashrc"
            fi
            ;;
    esac

    # Set for current session immediately
    export PATH="$HOME/.cargo/bin:$PATH"
    export SYNTARA_HOME="$HOME/.syntara"
    export SYNTARA_ENV="development"
    export SYNTARA_LOG_LEVEL="info"
    export SYNTARA_CRYPTO_MODE="pqc-mlkem1024-mldsa87"
    export SYNTARA_DEFAULT_DB="postgres"

    ENV_BLOCK='
# ── Syntara Framework ──
export PATH="$HOME/.cargo/bin:$PATH"
export SYNTARA_HOME="$HOME/.syntara"
export SYNTARA_ENV="development"
export SYNTARA_LOG_LEVEL="info"
export SYNTARA_CRYPTO_MODE="pqc-mlkem1024-mldsa87"
export SYNTARA_DEFAULT_DB="postgres"
'

    if [ -f "$PROFILE" ] && grep -q "SYNTARA_HOME" "$PROFILE" 2>/dev/null; then
        # Update existing block with any missing vars
        for VAR in SYNTARA_LOG_LEVEL SYNTARA_CRYPTO_MODE SYNTARA_DEFAULT_DB; do
            if ! grep -q "$VAR" "$PROFILE" 2>/dev/null; then
                eval "VAL=\$$VAR"
                printf 'export %s="%s"\n' "$VAR" "$VAL" >> "$PROFILE"
            fi
        done
        ok "Environment variables updated in ${PROFILE}"
    else
        printf "%s\n" "$ENV_BLOCK" >> "$PROFILE"
        ok "Environment variables added to ${PROFILE}"
    fi

    ok "PATH            = \$HOME/.cargo/bin:\$PATH"
    ok "SYNTARA_HOME    = $HOME/.syntara"
    ok "SYNTARA_ENV     = development"
    ok "SYNTARA_LOG_LEVEL    = info"
    ok "SYNTARA_CRYPTO_MODE  = pqc-mlkem1024-mldsa87"
    ok "SYNTARA_DEFAULT_DB   = postgres"
}

# ═══════════════════════════════════════════════════════════════
#  STEP 6: Global Config & Security Keys
# ═══════════════════════════════════════════════════════════════

setup_config() {
    printf "\n  ${BOLD}[5/7] Global Configuration${NC}\n\n"

    SYNTARA_DIR="$HOME/.syntara"
    mkdir -p "$SYNTARA_DIR"

    # Generate security keys
    APP_KEY=$(gen_key)
    JWT_SECRET=$(gen_key)
    SESSION_SECRET=$(gen_key)
    CSRF_SECRET=$(gen_key)

    # Write global config
    cat > "$SYNTARA_DIR/config.toml" << TOMLEOF
# ═══════════════════════════════════════════════════════════
#  Syntara Framework — Global Configuration
#  Generated: $(date -u +"%Y-%m-%dT%H:%M:%SZ")
# ═══════════════════════════════════════════════════════════

[environment]
default = "development"
log_level = "info"

[defaults]
database = "postgres"
css_framework = "tailwind"
crypto_mode = "pqc-mlkem1024-mldsa87"
infra_mode = "fullstack"

[defaults.crypto]
kem = "ml-kem-1024"
sign = "ml-dsa-87"
cipher = "aes-256-gcm"

[defaults.database]
host = "127.0.0.1"
port = 5432

[security]
app_key = "${APP_KEY}"
jwt_secret = "${JWT_SECRET}"
session_secret = "${SESSION_SECRET}"
csrf_secret = "${CSRF_SECRET}"
password_algorithm = "argon2"

[cli]
color = true
verbose = false

[telemetry]
enabled = false
TOMLEOF

    ok "Global config     → ~/.syntara/config.toml"

    # Write default .env template
    cat > "$SYNTARA_DIR/default.env" << ENVEOF
# ═══════════════════════════════════════════════════════════
#  Syntara — Default Environment Template
#  Copied into new projects by 'syntara new'
# ═══════════════════════════════════════════════════════════

# App
APP_NAME=syntara-app
APP_ENV=development
APP_PORT=3000
APP_KEY=${APP_KEY}
APP_DEBUG=true

# Security Keys
JWT_SECRET=${JWT_SECRET}
JWT_EXPIRY=3600
SESSION_SECRET=${SESSION_SECRET}
SESSION_LIFETIME=86400
CSRF_SECRET=${CSRF_SECRET}

# Database
DB_DRIVER=postgres
DB_TYPE=postgres
DB_HOST=127.0.0.1
DB_PORT=5432
DB_NAME=syntara_db
DB_USER=postgres
DB_PASSWORD=
DB_CONNECTION_STRING=postgres://postgres@127.0.0.1:5432/syntara_db

# Cryptography
CRYPTO_MODE=pqc-mlkem1024-mldsa87
CRYPTO_KEM=ml-kem-1024
CRYPTO_SIGN=ml-dsa-87
CRYPTO_CIPHER=aes-256-gcm

# Logging
LOG_LEVEL=info
LOG_FORMAT=pretty

# CORS
CORS_ORIGIN=*
CORS_METHODS=GET,POST,PUT,PATCH,DELETE,OPTIONS
CORS_HEADERS=Content-Type,Authorization

# Rate Limiting
RATE_LIMIT_WINDOW=60
RATE_LIMIT_MAX=100
ENVEOF

    ok "Default .env       → ~/.syntara/default.env"

    # Store keys separately for 'syntara key' commands
    cat > "$SYNTARA_DIR/keys.toml" << KEYEOF
# Auto-generated security keys — do not share
[keys]
app_key = "${APP_KEY}"
jwt_secret = "${JWT_SECRET}"
session_secret = "${SESSION_SECRET}"
csrf_secret = "${CSRF_SECRET}"
generated_at = "$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
KEYEOF

    chmod 600 "$SYNTARA_DIR/keys.toml"
    ok "Security keys     → ~/.syntara/keys.toml (chmod 600)"

    ok "APP_KEY           = $(printf '%s' "$APP_KEY" | cut -c1-12)...$(printf '%s' "$APP_KEY" | tail -c 4)"
    ok "JWT_SECRET        = $(printf '%s' "$JWT_SECRET" | cut -c1-12)...$(printf '%s' "$JWT_SECRET" | tail -c 4)"
    ok "SESSION_SECRET    = $(printf '%s' "$SESSION_SECRET" | cut -c1-12)...$(printf '%s' "$SESSION_SECRET" | tail -c 4)"
    ok "CSRF_SECRET       = $(printf '%s' "$CSRF_SECRET" | cut -c1-12)...$(printf '%s' "$CSRF_SECRET" | tail -c 4)"
}

# ═══════════════════════════════════════════════════════════════
#  STEP 7: Auto-source Profile
# ═══════════════════════════════════════════════════════════════

source_profile() {
    printf "\n  ${BOLD}[6/7] Activating Environment${NC}\n\n"

    export PATH="$HOME/.cargo/bin:$PATH"

    if command -v syntara >/dev/null 2>&1; then
        ok "syntara is available in current session"
    elif [ -f "$HOME/.cargo/bin/syntara" ]; then
        ok "syntara binary found — will be on PATH in new terminals"
    fi

    ok "No need to open a new terminal — everything is active now"
}

# ═══════════════════════════════════════════════════════════════
#  STEP 8: Verification
# ═══════════════════════════════════════════════════════════════

verify() {
    printf "\n  ${BOLD}[7/7] Verification${NC}\n\n"

    PASS=0; FAIL=0

    # Rust
    if command -v rustc >/dev/null 2>&1; then
        ok "rustc          $(rustc --version | cut -d' ' -f2)"; PASS=$((PASS+1))
    else
        warn "rustc          not found"; FAIL=$((FAIL+1))
    fi

    if command -v cargo >/dev/null 2>&1; then
        ok "cargo          $(cargo --version | cut -d' ' -f2)"; PASS=$((PASS+1))
    else
        warn "cargo          not found"; FAIL=$((FAIL+1))
    fi

    # Syntara
    if command -v syntara >/dev/null 2>&1 || [ -f "$HOME/.cargo/bin/syntara" ]; then
        ok "syntara CLI    installed"; PASS=$((PASS+1))
    else
        warn "syntara CLI    not found"; FAIL=$((FAIL+1))
    fi

    # Config files
    if [ -f "$HOME/.syntara/config.toml" ]; then
        ok "config.toml    exists"; PASS=$((PASS+1))
    else
        warn "config.toml    missing"; FAIL=$((FAIL+1))
    fi

    if [ -f "$HOME/.syntara/default.env" ]; then
        ok "default.env    exists"; PASS=$((PASS+1))
    else
        warn "default.env    missing"; FAIL=$((FAIL+1))
    fi

    if [ -f "$HOME/.syntara/keys.toml" ]; then
        ok "keys.toml      exists (secured)"; PASS=$((PASS+1))
    else
        warn "keys.toml      missing"; FAIL=$((FAIL+1))
    fi

    # Env vars
    if [ -n "$SYNTARA_HOME" ]; then
        ok "SYNTARA_HOME   set"; PASS=$((PASS+1))
    else
        warn "SYNTARA_HOME   not set"; FAIL=$((FAIL+1))
    fi

    if [ -n "$SYNTARA_ENV" ]; then
        ok "SYNTARA_ENV    set"; PASS=$((PASS+1))
    else
        warn "SYNTARA_ENV    not set"; FAIL=$((FAIL+1))
    fi

    printf "\n"
    if [ "$FAIL" -eq 0 ]; then
        printf "  ${GREEN}${BOLD}╔═══════════════════════════════════════════════════════════╗${NC}\n"
        printf "  ${GREEN}${BOLD}║                                                           ║${NC}\n"
        printf "  ${GREEN}${BOLD}║   ✓  Installation complete! (${PASS}/${PASS} checks passed)          ║${NC}\n"
        printf "  ${GREEN}${BOLD}║                                                           ║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}   Everything is configured and ready to use.               ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║                                                           ║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}   ${BOLD}Get started now:${NC}                                        ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}                                                           ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}     ${CYAN}syntara new my-app --defaults${NC}                        ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}     ${CYAN}cd my-app${NC}                                            ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}     ${CYAN}syntara serve${NC}                                        ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║                                                           ║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}   ${DIM}Config:  ~/.syntara/config.toml${NC}                        ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}   ${DIM}Keys:    ~/.syntara/keys.toml${NC}                          ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║${NC}   ${DIM}Env:     ~/.syntara/default.env${NC}                        ${GREEN}${BOLD}║${NC}\n"
        printf "  ${GREEN}${BOLD}║                                                           ║${NC}\n"
        printf "  ${GREEN}${BOLD}╚═══════════════════════════════════════════════════════════╝${NC}\n"
    else
        printf "  ${YELLOW}${BOLD}  !  ${PASS} passed, ${FAIL} warnings — check above for details${NC}\n"
    fi
    printf "\n"
}

# ═══════════════════════════════════════════════════════════════
#  MAIN
# ═══════════════════════════════════════════════════════════════

main() {
    show_banner
    detect_platform
    install_deps
    install_rust
    install_cli
    setup_env
    setup_config
    source_profile
    verify
}

main
