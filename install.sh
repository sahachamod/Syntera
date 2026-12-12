#!/bin/sh
set -e

# ═══════════════════════════════════════════════════════════════
#  Syntara Framework — Universal Installer
#
#  curl -sSf https://raw.githubusercontent.com/sahachamod/Syntera/main/install.sh | sh
# ═══════════════════════════════════════════════════════════════

REPO="sahachamod/Syntera"
BINARY="syntara"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
CYAN='\033[0;36m'
MAGENTA='\033[0;35m'
DIM='\033[2m'
BOLD='\033[1m'
NC='\033[0m'

info()  { printf "  ${CYAN}${BOLD}  ▸${NC}  %s\n" "$1"; }
ok()    { printf "  ${GREEN}${BOLD}  ✓${NC}  %s\n" "$1"; }
warn()  { printf "  ${YELLOW}${BOLD}  !${NC}  %s\n" "$1"; }
err()   { printf "  ${RED}${BOLD}  ✗${NC}  %s\n" "$1" >&2; exit 1; }

# ═══════════════════════════════════════════════════════════════
#  BANNER
# ═══════════════════════════════════════════════════════════════

show_banner() {
    printf "\n"
    printf "  ${MAGENTA}${BOLD}╔═══════════════════════════════════════════════════════════╗${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}                                                           ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}   ${BOLD}⚡ S Y N T A R A${NC}                                       ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}                                                           ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}   ${CYAN}Quantum-grade security. Zero-config velocity.${NC}          ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}   ${DIM}The framework that ships before they can crack it.${NC}      ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}║${NC}                                                           ${MAGENTA}${BOLD}║${NC}\n"
    printf "  ${MAGENTA}${BOLD}╚═══════════════════════════════════════════════════════════╝${NC}\n"
    printf "\n"
}

# ═══════════════════════════════════════════════════════════════
#  PLATFORM SELECTION
# ═══════════════════════════════════════════════════════════════

detect_platform() {
    OS="$(uname -s 2>/dev/null || echo "Unknown")"
    case "$OS" in
        Linux)
            PLATFORM="linux"
            info "Detected: Linux ($(uname -m))"
            ;;
        Darwin)
            PLATFORM="macos"
            info "Detected: macOS ($(uname -m))"
            ;;
        MINGW*|MSYS*|CYGWIN*)
            PLATFORM="windows"
            info "Detected: Windows"
            ;;
        *)
            PLATFORM="linux"
            info "Detected: ${OS} — proceeding with Linux setup"
            ;;
    esac
}

# ═══════════════════════════════════════════════════════════════
#  LINUX INSTALLATION
# ═══════════════════════════════════════════════════════════════

install_linux() {
    printf "\n  ${CYAN}${BOLD}━━━ Linux Setup ━━━${NC}\n\n"

    # ── Step 1: System dependencies ──
    info "Checking system dependencies..."

    if command -v apt-get >/dev/null 2>&1; then
        PKG_MGR="apt"
        info "Detected: Debian/Ubuntu (apt)"
        if ! command -v gcc >/dev/null 2>&1 || ! command -v pkg-config >/dev/null 2>&1; then
            info "Installing build essentials..."
            sudo apt-get update -qq
            sudo apt-get install -y -qq build-essential pkg-config libssl-dev curl git >/dev/null 2>&1
            ok "System packages installed"
        else
            ok "System dependencies already present"
        fi
    elif command -v dnf >/dev/null 2>&1; then
        PKG_MGR="dnf"
        info "Detected: Fedora/RHEL (dnf)"
        if ! command -v gcc >/dev/null 2>&1; then
            info "Installing build essentials..."
            sudo dnf groupinstall -y "Development Tools" >/dev/null 2>&1
            sudo dnf install -y openssl-devel pkg-config curl git >/dev/null 2>&1
            ok "System packages installed"
        else
            ok "System dependencies already present"
        fi
    elif command -v pacman >/dev/null 2>&1; then
        PKG_MGR="pacman"
        info "Detected: Arch Linux (pacman)"
        if ! command -v gcc >/dev/null 2>&1; then
            info "Installing build essentials..."
            sudo pacman -Syu --noconfirm base-devel openssl pkg-config curl git >/dev/null 2>&1
            ok "System packages installed"
        else
            ok "System dependencies already present"
        fi
    elif command -v yum >/dev/null 2>&1; then
        PKG_MGR="yum"
        info "Detected: CentOS/RHEL (yum)"
        if ! command -v gcc >/dev/null 2>&1; then
            info "Installing build essentials..."
            sudo yum groupinstall -y "Development Tools" >/dev/null 2>&1
            sudo yum install -y openssl-devel pkg-config curl git >/dev/null 2>&1
            ok "System packages installed"
        else
            ok "System dependencies already present"
        fi
    elif command -v zypper >/dev/null 2>&1; then
        PKG_MGR="zypper"
        info "Detected: openSUSE (zypper)"
        if ! command -v gcc >/dev/null 2>&1; then
            info "Installing build essentials..."
            sudo zypper install -y -t pattern devel_basis >/dev/null 2>&1
            sudo zypper install -y libopenssl-devel pkg-config curl git >/dev/null 2>&1
            ok "System packages installed"
        else
            ok "System dependencies already present"
        fi
    elif command -v apk >/dev/null 2>&1; then
        PKG_MGR="apk"
        info "Detected: Alpine Linux (apk)"
        if ! command -v gcc >/dev/null 2>&1; then
            info "Installing build essentials..."
            sudo apk add build-base openssl-dev pkgconfig curl git >/dev/null 2>&1
            ok "System packages installed"
        else
            ok "System dependencies already present"
        fi
    else
        warn "Unknown package manager — make sure gcc, openssl-dev, pkg-config, curl, git are installed"
    fi

    # ── Step 2: Rust ──
    info "Checking Rust toolchain..."

    if command -v rustc >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then
        RUST_VERSION=$(rustc --version | cut -d' ' -f2)
        ok "Rust ${RUST_VERSION} already installed"
    else
        info "Installing Rust via rustup..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --quiet 2>/dev/null
        if [ -f "$HOME/.cargo/env" ]; then
            . "$HOME/.cargo/env"
        fi
        RUST_VERSION=$(rustc --version | cut -d' ' -f2)
        ok "Rust ${RUST_VERSION} installed"
    fi

    # ── Step 3: Install Syntara CLI ──
    info "Installing Syntara CLI..."

    if command -v syntara >/dev/null 2>&1; then
        ok "Syntara CLI already installed"
    else
        # Try pre-built binary
        INSTALLED_BINARY=false
        ARCH="$(uname -m)"
        case "$ARCH" in
            x86_64)  TARGET="x86_64-unknown-linux-gnu" ;;
            aarch64) TARGET="aarch64-unknown-linux-gnu" ;;
            *)       TARGET="" ;;
        esac

        if [ -n "$TARGET" ]; then
            VERSION=$(curl -sSf "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/' || true)
            if [ -n "$VERSION" ]; then
                URL="https://github.com/${REPO}/releases/download/${VERSION}/${BINARY}-${TARGET}.tar.gz"
                TMPDIR=$(mktemp -d)
                if curl -sSfL "$URL" -o "${TMPDIR}/syntara.tar.gz" 2>/dev/null; then
                    tar xzf "${TMPDIR}/syntara.tar.gz" -C "$TMPDIR"
                    if [ -w "/usr/local/bin" ]; then
                        mv "${TMPDIR}/${BINARY}" "/usr/local/bin/${BINARY}"
                    else
                        sudo mv "${TMPDIR}/${BINARY}" "/usr/local/bin/${BINARY}"
                        sudo chmod +x "/usr/local/bin/${BINARY}"
                    fi
                    rm -rf "$TMPDIR"
                    INSTALLED_BINARY=true
                    ok "Syntara CLI ${VERSION} installed (pre-built binary)"
                fi
            fi
        fi

        if [ "$INSTALLED_BINARY" = false ]; then
            info "Building from source (this takes 1-2 minutes)..."
            cargo install --git "https://github.com/${REPO}.git" syntara-cli --force 2>/dev/null
            ok "Syntara CLI installed from source"
        fi
    fi

    # ── Step 4: Set up environment variables ──
    info "Setting up environment variables..."

    SHELL_NAME=$(basename "$SHELL" 2>/dev/null || echo "bash")
    case "$SHELL_NAME" in
        zsh)  PROFILE="$HOME/.zshrc" ;;
        fish) PROFILE="$HOME/.config/fish/config.fish" ;;
        *)    PROFILE="$HOME/.bashrc" ;;
    esac

    SYNTARA_ENV_BLOCK='
# ── Syntara Framework ──
export PATH="$HOME/.cargo/bin:$PATH"
export SYNTARA_HOME="$HOME/.syntara"
export SYNTARA_ENV="development"
'

    if [ -f "$PROFILE" ] && grep -q "SYNTARA_HOME" "$PROFILE" 2>/dev/null; then
        ok "Environment variables already configured in ${PROFILE}"
    else
        printf "%s\n" "$SYNTARA_ENV_BLOCK" >> "$PROFILE"
        ok "Environment variables added to ${PROFILE}"
    fi

    # Also set for current session
    export PATH="$HOME/.cargo/bin:$PATH"
    export SYNTARA_HOME="$HOME/.syntara"
    export SYNTARA_ENV="development"

    # Create SYNTARA_HOME directory
    mkdir -p "$HOME/.syntara"

    # ── Step 5: Verify ──
    info "Verifying installation..."

    if command -v syntara >/dev/null 2>&1; then
        ok "syntara CLI is ready"
    elif [ -f "$HOME/.cargo/bin/syntara" ]; then
        ok "syntara installed at ~/.cargo/bin/syntara"
        warn "Run 'source ${PROFILE}' to load PATH, then try 'syntara --version'"
    else
        warn "syntara not found in PATH — try opening a new terminal"
    fi

    if command -v rustc >/dev/null 2>&1; then
        ok "rustc $(rustc --version | cut -d' ' -f2)"
    fi
    if command -v cargo >/dev/null 2>&1; then
        ok "cargo $(cargo --version | cut -d' ' -f2)"
    fi

    printf "\n"
    printf "  ${GREEN}${BOLD}  ✓  Linux setup complete!${NC}\n"
    printf "\n"
    printf "  ${BOLD}Get started:${NC}\n"
    printf "    ${CYAN}source ${PROFILE}${NC}\n"
    printf "    ${CYAN}syntara new my-app${NC}\n"
    printf "    ${CYAN}cd my-app && syntara serve${NC}\n"
    printf "\n"
}

# ═══════════════════════════════════════════════════════════════
#  MACOS INSTALLATION
# ═══════════════════════════════════════════════════════════════

install_macos() {
    printf "\n  ${CYAN}${BOLD}━━━ macOS Setup ━━━${NC}\n\n"

    # ── Step 1: Xcode Command Line Tools ──
    info "Checking Xcode Command Line Tools..."

    if xcode-select -p >/dev/null 2>&1; then
        ok "Xcode Command Line Tools already installed"
    else
        info "Installing Xcode Command Line Tools..."
        xcode-select --install 2>/dev/null || true
        warn "If a dialog appeared, click Install and wait for it to finish."
        warn "Then re-run this installer."
        printf "\n"
        exit 0
    fi

    # ── Step 2: Homebrew ──
    info "Checking Homebrew..."

    if command -v brew >/dev/null 2>&1; then
        ok "Homebrew already installed"
    else
        info "Installing Homebrew..."
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
        # Add Homebrew to PATH for Apple Silicon
        if [ -f "/opt/homebrew/bin/brew" ]; then
            eval "$(/opt/homebrew/bin/brew shellenv)"
        fi
        ok "Homebrew installed"
    fi

    # ── Step 3: System dependencies ──
    info "Installing dependencies via Homebrew..."

    if ! command -v pkg-config >/dev/null 2>&1; then
        brew install pkg-config openssl@3 2>/dev/null
        ok "pkg-config and openssl installed"
    else
        ok "System dependencies already present"
    fi

    # ── Step 4: Rust ──
    info "Checking Rust toolchain..."

    if command -v rustc >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then
        RUST_VERSION=$(rustc --version | cut -d' ' -f2)
        ok "Rust ${RUST_VERSION} already installed"
    else
        info "Installing Rust via rustup..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --quiet 2>/dev/null
        if [ -f "$HOME/.cargo/env" ]; then
            . "$HOME/.cargo/env"
        fi
        RUST_VERSION=$(rustc --version | cut -d' ' -f2)
        ok "Rust ${RUST_VERSION} installed"
    fi

    # ── Step 5: Install Syntara CLI ──
    info "Installing Syntara CLI..."

    if command -v syntara >/dev/null 2>&1; then
        ok "Syntara CLI already installed"
    else
        INSTALLED_BINARY=false
        ARCH="$(uname -m)"
        case "$ARCH" in
            x86_64)  TARGET="x86_64-apple-darwin" ;;
            arm64)   TARGET="aarch64-apple-darwin" ;;
            *)       TARGET="" ;;
        esac

        if [ -n "$TARGET" ]; then
            VERSION=$(curl -sSf "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null | grep '"tag_name"' | sed -E 's/.*"([^"]+)".*/\1/' || true)
            if [ -n "$VERSION" ]; then
                URL="https://github.com/${REPO}/releases/download/${VERSION}/${BINARY}-${TARGET}.tar.gz"
                TMPDIR=$(mktemp -d)
                if curl -sSfL "$URL" -o "${TMPDIR}/syntara.tar.gz" 2>/dev/null; then
                    tar xzf "${TMPDIR}/syntara.tar.gz" -C "$TMPDIR"
                    mv "${TMPDIR}/${BINARY}" "/usr/local/bin/${BINARY}" 2>/dev/null || \
                        sudo mv "${TMPDIR}/${BINARY}" "/usr/local/bin/${BINARY}"
                    chmod +x "/usr/local/bin/${BINARY}" 2>/dev/null || \
                        sudo chmod +x "/usr/local/bin/${BINARY}"
                    rm -rf "$TMPDIR"
                    INSTALLED_BINARY=true
                    ok "Syntara CLI ${VERSION} installed (pre-built binary)"
                fi
            fi
        fi

        if [ "$INSTALLED_BINARY" = false ]; then
            info "Building from source (this takes 1-2 minutes)..."
            cargo install --git "https://github.com/${REPO}.git" syntara-cli --force 2>/dev/null
            ok "Syntara CLI installed from source"
        fi
    fi

    # ── Step 6: Environment variables ──
    info "Setting up environment variables..."

    SHELL_NAME=$(basename "$SHELL" 2>/dev/null || echo "zsh")
    case "$SHELL_NAME" in
        zsh)  PROFILE="$HOME/.zshrc" ;;
        fish) PROFILE="$HOME/.config/fish/config.fish" ;;
        *)    PROFILE="$HOME/.bash_profile" ;;
    esac

    SYNTARA_ENV_BLOCK='
# ── Syntara Framework ──
export PATH="$HOME/.cargo/bin:$PATH"
export SYNTARA_HOME="$HOME/.syntara"
export SYNTARA_ENV="development"
'

    if [ -f "$PROFILE" ] && grep -q "SYNTARA_HOME" "$PROFILE" 2>/dev/null; then
        ok "Environment variables already configured in ${PROFILE}"
    else
        printf "%s\n" "$SYNTARA_ENV_BLOCK" >> "$PROFILE"
        ok "Environment variables added to ${PROFILE}"
    fi

    export PATH="$HOME/.cargo/bin:$PATH"
    export SYNTARA_HOME="$HOME/.syntara"
    export SYNTARA_ENV="development"
    mkdir -p "$HOME/.syntara"

    # ── Step 7: Verify ──
    info "Verifying installation..."

    if command -v syntara >/dev/null 2>&1; then
        ok "syntara CLI is ready"
    elif [ -f "$HOME/.cargo/bin/syntara" ]; then
        ok "syntara installed at ~/.cargo/bin/syntara"
        warn "Run 'source ${PROFILE}' to load PATH, then try 'syntara --version'"
    else
        warn "syntara not found in PATH — try opening a new terminal"
    fi

    if command -v rustc >/dev/null 2>&1; then
        ok "rustc $(rustc --version | cut -d' ' -f2)"
    fi
    if command -v cargo >/dev/null 2>&1; then
        ok "cargo $(cargo --version | cut -d' ' -f2)"
    fi

    printf "\n"
    printf "  ${GREEN}${BOLD}  ✓  macOS setup complete!${NC}\n"
    printf "\n"
    printf "  ${BOLD}Get started:${NC}\n"
    printf "    ${CYAN}source ${PROFILE}${NC}\n"
    printf "    ${CYAN}syntara new my-app${NC}\n"
    printf "    ${CYAN}cd my-app && syntara serve${NC}\n"
    printf "\n"
}

# ═══════════════════════════════════════════════════════════════
#  WINDOWS INSTALLATION
# ═══════════════════════════════════════════════════════════════

install_windows() {
    printf "\n  ${CYAN}${BOLD}━━━ Windows Setup ━━━${NC}\n\n"

    info "Generating PowerShell installer..."

    # Create the PowerShell script
    PS_SCRIPT="$HOME/syntara-install.ps1"

    cat > "$PS_SCRIPT" << 'POWERSHELL_EOF'
# ═══════════════════════════════════════════════════════════════
#  Syntara Framework — Windows Installer
#  Run: powershell -ExecutionPolicy Bypass -File syntara-install.ps1
# ═══════════════════════════════════════════════════════════════

$ErrorActionPreference = "Stop"

Write-Host ""
Write-Host "  ╔═══════════════════════════════════════════════════════════╗" -ForegroundColor Magenta
Write-Host "  ║                                                           ║" -ForegroundColor Magenta
Write-Host "  ║   ⚡ S Y N T A R A                                       ║" -ForegroundColor Magenta
Write-Host "  ║                                                           ║" -ForegroundColor Magenta
Write-Host "  ║   Quantum-grade security. Zero-config velocity.          ║" -ForegroundColor Magenta
Write-Host "  ║   The framework that ships before they can crack it.     ║" -ForegroundColor Magenta
Write-Host "  ║                                                           ║" -ForegroundColor Magenta
Write-Host "  ╚═══════════════════════════════════════════════════════════╝" -ForegroundColor Magenta
Write-Host ""

function Write-Step($msg) { Write-Host "  ▸  $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "  ✓  $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "  !  $msg" -ForegroundColor Yellow }

# ── Step 1: Install Visual Studio Build Tools ──
Write-Step "Checking C++ build tools..."

$hasVS = $false
$vsWhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vsWhere) {
    $vsInstalls = & $vsWhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($vsInstalls) { $hasVS = $true }
}

if (-not $hasVS) {
    Write-Step "Installing Visual Studio Build Tools (this may take a few minutes)..."
    Write-Warn "If prompted, allow the installer to run."

    $installerUrl = "https://aka.ms/vs/17/release/vs_BuildTools.exe"
    $installerPath = "$env:TEMP\vs_BuildTools.exe"

    Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath
    Start-Process -FilePath $installerPath -ArgumentList `
        "--quiet", "--wait", "--norestart", `
        "--add", "Microsoft.VisualStudio.Workload.VCTools", `
        "--includeRecommended" -Wait

    Remove-Item $installerPath -Force
    Write-Ok "Visual Studio Build Tools installed"
} else {
    Write-Ok "C++ build tools already installed"
}

# ── Step 2: Install Rust ──
Write-Step "Checking Rust toolchain..."

$rustc = Get-Command rustc -ErrorAction SilentlyContinue
if ($rustc) {
    $rustVersion = & rustc --version
    Write-Ok "Rust already installed ($rustVersion)"
} else {
    Write-Step "Installing Rust via rustup..."

    $rustupUrl = "https://win.rustup.rs/x86_64"
    $rustupPath = "$env:TEMP\rustup-init.exe"

    Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath
    Start-Process -FilePath $rustupPath -ArgumentList "-y", "--quiet" -Wait
    Remove-Item $rustupPath -Force

    # Add to current session PATH
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

    $rustVersion = & rustc --version
    Write-Ok "Rust installed ($rustVersion)"
}

# ── Step 3: Install Syntara CLI ──
Write-Step "Installing Syntara CLI..."

$syntara = Get-Command syntara -ErrorAction SilentlyContinue
if ($syntara) {
    Write-Ok "Syntara CLI already installed"
} else {
    # Try pre-built binary
    $installed = $false
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/sahachamod/Syntera/releases/latest" -ErrorAction SilentlyContinue
        if ($release.tag_name) {
            $version = $release.tag_name
            $url = "https://github.com/sahachamod/Syntera/releases/download/$version/syntara-x86_64-pc-windows-msvc.zip"
            $zipPath = "$env:TEMP\syntara.zip"
            $extractPath = "$env:TEMP\syntara-extract"

            Invoke-WebRequest -Uri $url -OutFile $zipPath -ErrorAction Stop
            Expand-Archive -Path $zipPath -DestinationPath $extractPath -Force

            $cargobin = "$env:USERPROFILE\.cargo\bin"
            if (-not (Test-Path $cargobin)) { New-Item -ItemType Directory -Path $cargobin -Force | Out-Null }

            Copy-Item "$extractPath\syntara.exe" "$cargobin\syntara.exe" -Force

            Remove-Item $zipPath -Force
            Remove-Item $extractPath -Recurse -Force

            $installed = $true
            Write-Ok "Syntara CLI $version installed (pre-built binary)"
        }
    } catch {
        $installed = $false
    }

    if (-not $installed) {
        Write-Step "Building from source (this takes 1-2 minutes)..."
        & cargo install --git "https://github.com/sahachamod/Syntera.git" syntara-cli --force
        Write-Ok "Syntara CLI installed from source"
    }
}

# ── Step 4: Set up environment variables ──
Write-Step "Setting up environment variables..."

$cargobin = "$env:USERPROFILE\.cargo\bin"
$syntaraHome = "$env:USERPROFILE\.syntara"

# SYNTARA_HOME
$currentHome = [Environment]::GetEnvironmentVariable("SYNTARA_HOME", "User")
if (-not $currentHome) {
    [Environment]::SetEnvironmentVariable("SYNTARA_HOME", $syntaraHome, "User")
    $env:SYNTARA_HOME = $syntaraHome
    Write-Ok "SYNTARA_HOME set to $syntaraHome"
} else {
    Write-Ok "SYNTARA_HOME already set"
}

# SYNTARA_ENV
$currentEnv = [Environment]::GetEnvironmentVariable("SYNTARA_ENV", "User")
if (-not $currentEnv) {
    [Environment]::SetEnvironmentVariable("SYNTARA_ENV", "development", "User")
    $env:SYNTARA_ENV = "development"
    Write-Ok "SYNTARA_ENV set to development"
} else {
    Write-Ok "SYNTARA_ENV already set"
}

# Ensure cargo bin is in PATH
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*\.cargo\bin*") {
    [Environment]::SetEnvironmentVariable("PATH", "$cargobin;$userPath", "User")
    $env:PATH = "$cargobin;$env:PATH"
    Write-Ok "Added cargo bin to PATH"
} else {
    Write-Ok "Cargo bin already in PATH"
}

# Create SYNTARA_HOME directory
if (-not (Test-Path $syntaraHome)) {
    New-Item -ItemType Directory -Path $syntaraHome -Force | Out-Null
}

# ── Step 5: Verify ──
Write-Step "Verifying installation..."

$env:PATH = "$cargobin;$env:PATH"

try {
    $version = & syntara --version 2>&1
    Write-Ok "syntara CLI is ready ($version)"
} catch {
    Write-Warn "syntara installed — restart your terminal to use it"
}

Write-Ok "rustc $(& rustc --version)"
Write-Ok "cargo $(& cargo --version)"

Write-Host ""
Write-Host "  ✓  Windows setup complete!" -ForegroundColor Green
Write-Host ""
Write-Host "  Get started (open a NEW terminal first):" -ForegroundColor White
Write-Host "    syntara new my-app" -ForegroundColor Cyan
Write-Host "    cd my-app" -ForegroundColor Cyan
Write-Host "    syntara serve" -ForegroundColor Cyan
Write-Host ""
POWERSHELL_EOF

    ok "PowerShell installer saved to: ${PS_SCRIPT}"

    printf "\n"
    printf "  ${BOLD}To install on Windows, run this in PowerShell (Admin):${NC}\n"
    printf "\n"
    printf "    ${CYAN}${BOLD}irm https://raw.githubusercontent.com/${REPO}/main/install.ps1 | iex${NC}\n"
    printf "\n"
    printf "  ${DIM}Or if you have the file locally:${NC}\n"
    printf "    ${CYAN}powershell -ExecutionPolicy Bypass -File syntara-install.ps1${NC}\n"
    printf "\n"
}

# ═══════════════════════════════════════════════════════════════
#  MAIN
# ═══════════════════════════════════════════════════════════════

main() {
    show_banner
    detect_platform

    case "$PLATFORM" in
        linux)   install_linux   ;;
        macos)   install_macos   ;;
        windows) install_windows ;;
    esac
}

main
