# ═══════════════════════════════════════════════════════════════
#  Syntara Framework — Windows Installer
#
#  One line in PowerShell (Run as Administrator):
#
#    Set-ExecutionPolicy Bypass -Scope Process -Force; irm https://raw.githubusercontent.com/sahachamod/Syntera/main/install.ps1 | iex
#
# ═══════════════════════════════════════════════════════════════

$ErrorActionPreference = "Stop"

function Gen-HexKey([int]$bytes = 32) {
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $buf = New-Object byte[] $bytes
    $rng.GetBytes($buf)
    return ($buf | ForEach-Object { $_.ToString("x2") }) -join ''
}

Write-Host ""
Write-Host "  =======================================================" -ForegroundColor Magenta
Write-Host "                                                           " -ForegroundColor Magenta
Write-Host "     SYNTARA FRAMEWORK INSTALLER                           " -ForegroundColor Magenta
Write-Host "                                                           " -ForegroundColor Magenta
Write-Host "     Quantum-grade security. Zero-config velocity.         " -ForegroundColor Magenta
Write-Host "     Single command - fully configured - ready to build.   " -ForegroundColor Magenta
Write-Host "                                                           " -ForegroundColor Magenta
Write-Host "  =======================================================" -ForegroundColor Magenta
Write-Host ""

function Write-Step($msg) { Write-Host "    >  $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "    +  $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "    !  $msg" -ForegroundColor Yellow }
function Write-Err($msg)  { Write-Host "    X  $msg" -ForegroundColor Red }

# ═══════════════════════════════════════════════════════════════
#  [1/7] Check Admin
# ═══════════════════════════════════════════════════════════════

$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Warn "Not running as Administrator. Some steps may fail."
    Write-Warn "Re-run with: Right-click PowerShell > Run as Administrator"
    Write-Host ""
}

# ═══════════════════════════════════════════════════════════════
#  [1/7] Visual Studio Build Tools
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [1/7] Visual Studio Build Tools" -ForegroundColor White
Write-Host ""

$hasVS = $false
$vsWherePaths = @(
    "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe",
    "${env:ProgramFiles}\Microsoft Visual Studio\Installer\vswhere.exe"
)

foreach ($vsw in $vsWherePaths) {
    if (Test-Path $vsw) {
        $result = & $vsw -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
        if ($result) { $hasVS = $true; break }
    }
}

# Also check if cl.exe exists (some installs don't register with vswhere)
if (-not $hasVS) {
    $clCheck = Get-Command cl.exe -ErrorAction SilentlyContinue
    if ($clCheck) { $hasVS = $true }
}

if (-not $hasVS) {
    Write-Step "Installing Visual Studio Build Tools..."
    Write-Step "This may take 5-10 minutes. Please wait..."

    $installerUrl = "https://aka.ms/vs/17/release/vs_BuildTools.exe"
    $installerPath = "$env:TEMP\vs_BuildTools.exe"

    try {
        Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath -UseBasicParsing
        $proc = Start-Process -FilePath $installerPath -ArgumentList `
            "--quiet", "--wait", "--norestart", `
            "--add", "Microsoft.VisualStudio.Workload.VCTools", `
            "--includeRecommended" -Wait -PassThru
        Remove-Item $installerPath -Force -ErrorAction SilentlyContinue
        Write-Ok "Visual Studio Build Tools installed"
    } catch {
        Write-Warn "Could not auto-install VS Build Tools."
        Write-Warn "Download manually: https://visualstudio.microsoft.com/visual-cpp-build-tools/"
        Write-Warn "Select 'Desktop development with C++' workload"
    }
} else {
    Write-Ok "C++ build tools already installed"
}

# ═══════════════════════════════════════════════════════════════
#  [2/7] Rust Toolchain
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [2/7] Rust Toolchain" -ForegroundColor White
Write-Host ""

# Refresh PATH to include cargo
$cargobin = "$env:USERPROFILE\.cargo\bin"
if (Test-Path $cargobin) {
    $env:PATH = "$cargobin;$env:PATH"
}

$hasRust = $false
try {
    $null = & rustc --version 2>$null
    $hasRust = $true
} catch {}

if ($hasRust) {
    $rustVersion = (& rustc --version) -replace 'rustc ', ''
    Write-Ok "Rust $rustVersion already installed"
} else {
    Write-Step "Installing Rust via rustup..."

    $rustupUrl = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe"
    $rustupPath = "$env:TEMP\rustup-init.exe"

    Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath -UseBasicParsing

    # Run rustup-init synchronously
    & $rustupPath -y --default-toolchain stable 2>$null
    Remove-Item $rustupPath -Force -ErrorAction SilentlyContinue

    # Refresh PATH
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

    try {
        $rustVersion = (& rustc --version) -replace 'rustc ', ''
        Write-Ok "Rust $rustVersion installed"
    } catch {
        Write-Warn "Rust installed but not in PATH yet. Continuing..."
    }
}

# ═══════════════════════════════════════════════════════════════
#  [3/7] Syntara CLI
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [3/7] Syntara CLI" -ForegroundColor White
Write-Host ""

# Ensure PATH is current
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

$hasSyntara = $false
try {
    $null = & syntara --version 2>$null
    $hasSyntara = $true
} catch {}

if ($hasSyntara) {
    Write-Ok "Syntara CLI already installed"
} else {
    $installed = $false

    # Try pre-built binary first
    try {
        Write-Step "Checking for pre-built binary..."
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/sahachamod/Syntera/releases/latest" -ErrorAction Stop
        if ($release.tag_name) {
            $version = $release.tag_name
            $assetUrl = "https://github.com/sahachamod/Syntera/releases/download/$version/syntara-x86_64-pc-windows-msvc.zip"

            $zipPath = "$env:TEMP\syntara-$version.zip"
            $extractPath = "$env:TEMP\syntara-extract"

            Invoke-WebRequest -Uri $assetUrl -OutFile $zipPath -UseBasicParsing -ErrorAction Stop

            if (Test-Path $extractPath) { Remove-Item $extractPath -Recurse -Force }
            Expand-Archive -Path $zipPath -DestinationPath $extractPath -Force

            if (-not (Test-Path $cargobin)) { New-Item -ItemType Directory -Path $cargobin -Force | Out-Null }

            Copy-Item "$extractPath\syntara.exe" "$cargobin\syntara.exe" -Force

            Remove-Item $zipPath -Force -ErrorAction SilentlyContinue
            Remove-Item $extractPath -Recurse -Force -ErrorAction SilentlyContinue

            $installed = $true
            Write-Ok "Syntara CLI $version installed (pre-built binary)"
        }
    } catch {
        Write-Step "No pre-built binary available, building from source..."
        $installed = $false
    }

    if (-not $installed) {
        Write-Step "Building Syntara CLI from source (1-3 minutes)..."
        try {
            & cargo install --git "https://github.com/sahachamod/Syntera.git" syntara-cli --force 2>&1 | Out-Null
            Write-Ok "Syntara CLI installed from source"
        } catch {
            Write-Err "Failed to build from source: $_"
            Write-Warn "Make sure Visual Studio Build Tools are installed and try again."
        }
    }
}

# ═══════════════════════════════════════════════════════════════
#  [4/7] Environment Variables (permanent)
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [4/7] Environment Variables" -ForegroundColor White
Write-Host ""

$syntaraHome = "$env:USERPROFILE\.syntara"

# Set permanent user environment variables
$envVars = @{
    "SYNTARA_HOME"        = $syntaraHome
    "SYNTARA_ENV"         = "development"
    "SYNTARA_LOG_LEVEL"   = "info"
    "SYNTARA_CRYPTO_MODE" = "pqc-mlkem1024-mldsa87"
    "SYNTARA_DEFAULT_DB"  = "postgres"
}

foreach ($key in $envVars.Keys) {
    $current = [Environment]::GetEnvironmentVariable($key, "User")
    if (-not $current) {
        [Environment]::SetEnvironmentVariable($key, $envVars[$key], "User")
    }
    # Also set for current session
    Set-Item -Path "Env:$key" -Value $envVars[$key]
    Write-Ok "$key = $($envVars[$key])"
}

# Ensure cargo\bin is in permanent PATH
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if (-not $userPath) { $userPath = "" }
if ($userPath -notlike "*\.cargo\bin*") {
    [Environment]::SetEnvironmentVariable("PATH", "$cargobin;$userPath", "User")
    Write-Ok "Added $cargobin to permanent PATH"
} else {
    Write-Ok "Cargo bin already in PATH"
}

# Update current session PATH
$env:PATH = "$cargobin;$env:PATH"

# ═══════════════════════════════════════════════════════════════
#  [5/7] Global Configuration & Security Keys
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [5/7] Global Configuration & Security Keys" -ForegroundColor White
Write-Host ""

if (-not (Test-Path $syntaraHome)) {
    New-Item -ItemType Directory -Path $syntaraHome -Force | Out-Null
}

$appKey = Gen-HexKey 32
$jwtSecret = Gen-HexKey 64
$sessionSecret = Gen-HexKey 48
$csrfSecret = Gen-HexKey 32
$timestamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")

# config.toml
@"
# Syntara Framework - Global Configuration
# Generated: $timestamp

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
app_key = "$appKey"
jwt_secret = "$jwtSecret"
session_secret = "$sessionSecret"
csrf_secret = "$csrfSecret"
password_algorithm = "argon2"

[cli]
color = true
verbose = false

[telemetry]
enabled = false
"@ | Set-Content -Path "$syntaraHome\config.toml" -Encoding UTF8
Write-Ok "Global config     -> ~\.syntara\config.toml"

# default.env
@"
# Syntara Framework - Default Environment Template
# Auto-generated with security keys

APP_NAME=syntara-app
APP_ENV=development
APP_PORT=3000
APP_KEY=$appKey
APP_DEBUG=true

JWT_SECRET=$jwtSecret
JWT_EXPIRY=3600
SESSION_SECRET=$sessionSecret
SESSION_LIFETIME=86400
CSRF_SECRET=$csrfSecret

DB_DRIVER=postgres
DB_TYPE=postgres
DB_HOST=127.0.0.1
DB_PORT=5432
DB_NAME=syntara_db
DB_USER=postgres
DB_PASSWORD=

CRYPTO_MODE=pqc-mlkem1024-mldsa87
CRYPTO_KEM=ml-kem-1024
CRYPTO_SIGN=ml-dsa-87
CRYPTO_CIPHER=aes-256-gcm

LOG_LEVEL=info
LOG_FORMAT=pretty
CORS_ORIGIN=*
CORS_METHODS=GET,POST,PUT,PATCH,DELETE,OPTIONS
CORS_HEADERS=Content-Type,Authorization
RATE_LIMIT_WINDOW=60
RATE_LIMIT_MAX=100
"@ | Set-Content -Path "$syntaraHome\default.env" -Encoding UTF8
Write-Ok "Default .env      -> ~\.syntara\default.env"

# keys.toml
@"
# Auto-generated security keys - do not share
[keys]
app_key = "$appKey"
jwt_secret = "$jwtSecret"
session_secret = "$sessionSecret"
csrf_secret = "$csrfSecret"
generated_at = "$timestamp"
"@ | Set-Content -Path "$syntaraHome\keys.toml" -Encoding UTF8

# Restrict keys.toml permissions
try {
    $acl = Get-Acl "$syntaraHome\keys.toml"
    $acl.SetAccessRuleProtection($true, $false)
    $rule = New-Object System.Security.AccessControl.FileSystemAccessRule(
        $env:USERNAME, "FullControl", "Allow")
    $acl.SetAccessRule($rule)
    Set-Acl -Path "$syntaraHome\keys.toml" -AclObject $acl -ErrorAction SilentlyContinue
} catch {}
Write-Ok "Security keys     -> ~\.syntara\keys.toml (secured)"

Write-Ok "APP_KEY           = $($appKey.Substring(0,12))..."
Write-Ok "JWT_SECRET        = $($jwtSecret.Substring(0,12))..."
Write-Ok "SESSION_SECRET    = $($sessionSecret.Substring(0,12))..."
Write-Ok "CSRF_SECRET       = $($csrfSecret.Substring(0,12))..."

# ═══════════════════════════════════════════════════════════════
#  [6/7] Activate Environment
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [6/7] Activating Environment" -ForegroundColor White
Write-Host ""

$env:PATH = "$cargobin;$env:PATH"
$env:SYNTARA_HOME = $syntaraHome
$env:SYNTARA_ENV = "development"
Write-Ok "Environment active in current session"

# ═══════════════════════════════════════════════════════════════
#  [7/7] Verification
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [7/7] Verification" -ForegroundColor White
Write-Host ""

$pass = 0; $fail = 0

# Check rustc
try { $v = & rustc --version 2>$null; Write-Ok "rustc          $($v -replace 'rustc ','')"; $pass++ }
catch { Write-Warn "rustc          not found"; $fail++ }

# Check cargo
try { $v = & cargo --version 2>$null; Write-Ok "cargo          $($v -replace 'cargo ','')"; $pass++ }
catch { Write-Warn "cargo          not found"; $fail++ }

# Check syntara
try {
    $v = & syntara --version 2>$null
    Write-Ok "syntara CLI    $v"; $pass++
} catch {
    if (Test-Path "$cargobin\syntara.exe") {
        Write-Ok "syntara CLI    installed at $cargobin"; $pass++
    } else {
        Write-Warn "syntara CLI    not found"; $fail++
    }
}

# Check config files
if (Test-Path "$syntaraHome\config.toml") { Write-Ok "config.toml    OK"; $pass++ } else { Write-Warn "config.toml    missing"; $fail++ }
if (Test-Path "$syntaraHome\default.env") { Write-Ok "default.env    OK"; $pass++ } else { Write-Warn "default.env    missing"; $fail++ }
if (Test-Path "$syntaraHome\keys.toml")   { Write-Ok "keys.toml      OK (secured)"; $pass++ } else { Write-Warn "keys.toml      missing"; $fail++ }
if ($env:SYNTARA_HOME) { Write-Ok "SYNTARA_HOME   set"; $pass++ } else { Write-Warn "SYNTARA_HOME   not set"; $fail++ }
if ($env:SYNTARA_ENV)  { Write-Ok "SYNTARA_ENV    set"; $pass++ } else { Write-Warn "SYNTARA_ENV    not set"; $fail++ }

$total = $pass + $fail
Write-Host ""

if ($fail -eq 0) {
    Write-Host "  =======================================================" -ForegroundColor Green
    Write-Host "                                                           " -ForegroundColor Green
    Write-Host "     INSTALLATION COMPLETE! ($pass/$total checks passed)          " -ForegroundColor Green
    Write-Host "                                                           " -ForegroundColor Green
    Write-Host "     Everything is configured and ready to use.            " -ForegroundColor Green
    Write-Host "                                                           " -ForegroundColor Green
    Write-Host "     Get started (open a NEW terminal first):              " -ForegroundColor White
    Write-Host "                                                           " -ForegroundColor Green
    Write-Host "       syntara new my-app --defaults                       " -ForegroundColor Cyan
    Write-Host "       cd my-app                                           " -ForegroundColor Cyan
    Write-Host "       syntara serve                                       " -ForegroundColor Cyan
    Write-Host "                                                           " -ForegroundColor Green
    Write-Host "     Config:  ~\.syntara\config.toml                       " -ForegroundColor DarkGray
    Write-Host "     Keys:    ~\.syntara\keys.toml                         " -ForegroundColor DarkGray
    Write-Host "     Env:     ~\.syntara\default.env                       " -ForegroundColor DarkGray
    Write-Host "                                                           " -ForegroundColor Green
    Write-Host "  =======================================================" -ForegroundColor Green
} else {
    Write-Warn "$pass passed, $fail warnings - see above for details"
    Write-Host ""
    Write-Host "     Open a NEW terminal and try: syntara --version        " -ForegroundColor White
}
Write-Host ""
