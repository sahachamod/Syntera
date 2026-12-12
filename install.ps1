# ═══════════════════════════════════════════════════════════════
#  Syntara Framework — Windows Installer
#
#  One line in PowerShell (Admin):
#    irm https://raw.githubusercontent.com/sahachamod/Syntera/main/install.ps1 | iex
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

# ── Step 1: Check/Install Visual Studio Build Tools ──
Write-Step "Checking C++ build tools..."

$hasVS = $false
$vsWhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vsWhere) {
    $vsInstalls = & $vsWhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
    if ($vsInstalls) { $hasVS = $true }
}

if (-not $hasVS) {
    Write-Step "Installing Visual Studio Build Tools (this may take several minutes)..."
    Write-Warn "If prompted by UAC, allow the installer to run."

    $installerUrl = "https://aka.ms/vs/17/release/vs_BuildTools.exe"
    $installerPath = "$env:TEMP\vs_BuildTools.exe"

    Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath -UseBasicParsing
    Start-Process -FilePath $installerPath -ArgumentList `
        "--quiet", "--wait", "--norestart", `
        "--add", "Microsoft.VisualStudio.Workload.VCTools", `
        "--includeRecommended" -Wait

    Remove-Item $installerPath -Force -ErrorAction SilentlyContinue
    Write-Ok "Visual Studio Build Tools installed"
} else {
    Write-Ok "C++ build tools already installed"
}

# ── Step 2: Check/Install Rust ──
Write-Step "Checking Rust toolchain..."

$rustc = Get-Command rustc -ErrorAction SilentlyContinue
if ($rustc) {
    $rustVersion = (& rustc --version) -replace 'rustc ', ''
    Write-Ok "Rust $rustVersion already installed"
} else {
    Write-Step "Installing Rust via rustup..."

    $rustupUrl = "https://win.rustup.rs/x86_64"
    $rustupPath = "$env:TEMP\rustup-init.exe"

    Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath -UseBasicParsing
    Start-Process -FilePath $rustupPath -ArgumentList "-y", "--quiet" -Wait -NoNewWindow
    Remove-Item $rustupPath -Force -ErrorAction SilentlyContinue

    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

    $rustVersion = (& rustc --version) -replace 'rustc ', ''
    Write-Ok "Rust $rustVersion installed"
}

# ── Step 3: Install Syntara CLI ──
Write-Step "Installing Syntara CLI..."

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$syntara = Get-Command syntara -ErrorAction SilentlyContinue

if ($syntara) {
    Write-Ok "Syntara CLI already installed"
} else {
    $installed = $false

    # Try pre-built binary first
    try {
        $headers = @{}
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/sahachamod/Syntera/releases/latest" -Headers $headers -ErrorAction Stop
        if ($release.tag_name) {
            $version = $release.tag_name
            $assetUrl = "https://github.com/sahachamod/Syntera/releases/download/$version/syntara-x86_64-pc-windows-msvc.zip"

            $zipPath = "$env:TEMP\syntara-$version.zip"
            $extractPath = "$env:TEMP\syntara-extract"

            Write-Step "Downloading Syntara $version..."
            Invoke-WebRequest -Uri $assetUrl -OutFile $zipPath -UseBasicParsing -ErrorAction Stop

            if (Test-Path $extractPath) { Remove-Item $extractPath -Recurse -Force }
            Expand-Archive -Path $zipPath -DestinationPath $extractPath -Force

            $cargobin = "$env:USERPROFILE\.cargo\bin"
            if (-not (Test-Path $cargobin)) { New-Item -ItemType Directory -Path $cargobin -Force | Out-Null }

            Copy-Item "$extractPath\syntara.exe" "$cargobin\syntara.exe" -Force

            Remove-Item $zipPath -Force -ErrorAction SilentlyContinue
            Remove-Item $extractPath -Recurse -Force -ErrorAction SilentlyContinue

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
    Write-Ok "SYNTARA_HOME = $syntaraHome"
} else {
    Write-Ok "SYNTARA_HOME already set ($currentHome)"
}

# SYNTARA_ENV
$currentEnv = [Environment]::GetEnvironmentVariable("SYNTARA_ENV", "User")
if (-not $currentEnv) {
    [Environment]::SetEnvironmentVariable("SYNTARA_ENV", "development", "User")
    $env:SYNTARA_ENV = "development"
    Write-Ok "SYNTARA_ENV = development"
} else {
    Write-Ok "SYNTARA_ENV already set ($currentEnv)"
}

# PATH
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*\.cargo\bin*") {
    [Environment]::SetEnvironmentVariable("PATH", "$cargobin;$userPath", "User")
    $env:PATH = "$cargobin;$env:PATH"
    Write-Ok "Added $cargobin to PATH"
} else {
    Write-Ok "Cargo bin already in PATH"
}

# Create directories
if (-not (Test-Path $syntaraHome)) {
    New-Item -ItemType Directory -Path $syntaraHome -Force | Out-Null
}

# ── Step 5: Verify ──
Write-Step "Verifying installation..."

$env:PATH = "$cargobin;$env:PATH"

try {
    $ver = & syntara --version 2>&1
    Write-Ok "syntara CLI ready ($ver)"
} catch {
    Write-Warn "syntara installed — open a NEW terminal to use it"
}

try { Write-Ok "rustc $((& rustc --version) -replace 'rustc ', '')" } catch {}
try { Write-Ok "cargo $((& cargo --version) -replace 'cargo ', '')" } catch {}

Write-Host ""
Write-Host "  ✓  Windows setup complete!" -ForegroundColor Green
Write-Host ""
Write-Host "  Open a NEW terminal, then:" -ForegroundColor White
Write-Host ""
Write-Host "    syntara new my-app" -ForegroundColor Cyan
Write-Host "    cd my-app" -ForegroundColor Cyan
Write-Host "    syntara serve" -ForegroundColor Cyan
Write-Host ""
