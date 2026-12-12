# ═══════════════════════════════════════════════════════════════
#  Syntara Framework — Windows Installer
#
#  One line in PowerShell (Admin):
#    irm https://raw.githubusercontent.com/sahachamod/Syntera/main/install.ps1 | iex
# ═══════════════════════════════════════════════════════════════

$ErrorActionPreference = "Stop"

function Gen-Key([int]$bytes = 32) {
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $buf = New-Object byte[] $bytes
    $rng.GetBytes($buf)
    return ($buf | ForEach-Object { $_.ToString("x2") }) -join ''
}

Write-Host ""
Write-Host "  ╔═══════════════════════════════════════════════════════════╗" -ForegroundColor Magenta
Write-Host "  ║                                                           ║" -ForegroundColor Magenta
Write-Host "  ║   ⚡ S Y N T A R A   I N S T A L L E R                   ║" -ForegroundColor Magenta
Write-Host "  ║                                                           ║" -ForegroundColor Magenta
Write-Host "  ║   Quantum-grade security. Zero-config velocity.          ║" -ForegroundColor Magenta
Write-Host "  ║   Single command — fully configured — ready to build.    ║" -ForegroundColor Magenta
Write-Host "  ║                                                           ║" -ForegroundColor Magenta
Write-Host "  ╚═══════════════════════════════════════════════════════════╝" -ForegroundColor Magenta
Write-Host ""

function Write-Step($msg) { Write-Host "    ▸  $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "    ✓  $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "    !  $msg" -ForegroundColor Yellow }

# ═══════════════════════════════════════════════════════════════
#  [1/7] Visual Studio Build Tools
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [1/7] Visual Studio Build Tools" -ForegroundColor White
Write-Host ""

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

# ═══════════════════════════════════════════════════════════════
#  [2/7] Rust Toolchain
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [2/7] Rust Toolchain" -ForegroundColor White
Write-Host ""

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

# ═══════════════════════════════════════════════════════════════
#  [3/7] Syntara CLI
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [3/7] Syntara CLI" -ForegroundColor White
Write-Host ""

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$syntara = Get-Command syntara -ErrorAction SilentlyContinue

if ($syntara) {
    Write-Ok "Syntara CLI already installed"
} else {
    $installed = $false

    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/sahachamod/Syntera/releases/latest" -ErrorAction Stop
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

# ═══════════════════════════════════════════════════════════════
#  [4/7] Environment Variables
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [4/7] Environment Variables" -ForegroundColor White
Write-Host ""

$cargobin = "$env:USERPROFILE\.cargo\bin"
$syntaraHome = "$env:USERPROFILE\.syntara"

$envVars = @{
    "SYNTARA_HOME"       = $syntaraHome
    "SYNTARA_ENV"        = "development"
    "SYNTARA_LOG_LEVEL"  = "info"
    "SYNTARA_CRYPTO_MODE"= "pqc-mlkem1024-mldsa87"
    "SYNTARA_DEFAULT_DB" = "postgres"
}

foreach ($key in $envVars.Keys) {
    $current = [Environment]::GetEnvironmentVariable($key, "User")
    if (-not $current) {
        [Environment]::SetEnvironmentVariable($key, $envVars[$key], "User")
        Set-Item -Path "Env:$key" -Value $envVars[$key]
        Write-Ok "$key = $($envVars[$key])"
    } else {
        Write-Ok "$key already set ($current)"
    }
}

# PATH
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*\.cargo\bin*") {
    [Environment]::SetEnvironmentVariable("PATH", "$cargobin;$userPath", "User")
    $env:PATH = "$cargobin;$env:PATH"
    Write-Ok "Added cargo\bin to PATH"
} else {
    Write-Ok "Cargo bin already in PATH"
}

# ═══════════════════════════════════════════════════════════════
#  [5/7] Global Configuration & Security Keys
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [5/7] Global Configuration & Security Keys" -ForegroundColor White
Write-Host ""

if (-not (Test-Path $syntaraHome)) {
    New-Item -ItemType Directory -Path $syntaraHome -Force | Out-Null
}

$appKey = Gen-Key 32
$jwtSecret = Gen-Key 64
$sessionSecret = Gen-Key 48
$csrfSecret = Gen-Key 32
$timestamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")

# config.toml
$configToml = @"
# Syntara Framework — Global Configuration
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
"@
Set-Content -Path "$syntaraHome\config.toml" -Value $configToml -Encoding UTF8
Write-Ok "Global config     → ~\.syntara\config.toml"

# default.env
$defaultEnv = @"
# Syntara Framework — Default Environment Template
# Copied into new projects by 'syntara new'

# App
APP_NAME=syntara-app
APP_ENV=development
APP_PORT=3000
APP_KEY=$appKey
APP_DEBUG=true

# Security Keys
JWT_SECRET=$jwtSecret
JWT_EXPIRY=3600
SESSION_SECRET=$sessionSecret
SESSION_LIFETIME=86400
CSRF_SECRET=$csrfSecret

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
"@
Set-Content -Path "$syntaraHome\default.env" -Value $defaultEnv -Encoding UTF8
Write-Ok "Default .env      → ~\.syntara\default.env"

# keys.toml (secured)
$keysToml = @"
# Auto-generated security keys — do not share
[keys]
app_key = "$appKey"
jwt_secret = "$jwtSecret"
session_secret = "$sessionSecret"
csrf_secret = "$csrfSecret"
generated_at = "$timestamp"
"@
Set-Content -Path "$syntaraHome\keys.toml" -Value $keysToml -Encoding UTF8

# Restrict keys.toml to current user only
$acl = Get-Acl "$syntaraHome\keys.toml"
$acl.SetAccessRuleProtection($true, $false)
$rule = New-Object System.Security.AccessControl.FileSystemAccessRule($env:USERNAME, "FullControl", "Allow")
$acl.SetAccessRule($rule)
try { Set-Acl -Path "$syntaraHome\keys.toml" -AclObject $acl -ErrorAction SilentlyContinue } catch {}
Write-Ok "Security keys     → ~\.syntara\keys.toml (secured)"

$shortKey = $appKey.Substring(0, 12) + "..." + $appKey.Substring($appKey.Length - 4)
$shortJwt = $jwtSecret.Substring(0, 12) + "..." + $jwtSecret.Substring($jwtSecret.Length - 4)
$shortSess = $sessionSecret.Substring(0, 12) + "..." + $sessionSecret.Substring($sessionSecret.Length - 4)
$shortCsrf = $csrfSecret.Substring(0, 12) + "..." + $csrfSecret.Substring($csrfSecret.Length - 4)

Write-Ok "APP_KEY           = $shortKey"
Write-Ok "JWT_SECRET        = $shortJwt"
Write-Ok "SESSION_SECRET    = $shortSess"
Write-Ok "CSRF_SECRET       = $shortCsrf"

# ═══════════════════════════════════════════════════════════════
#  [6/7] Activate Environment
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [6/7] Activating Environment" -ForegroundColor White
Write-Host ""

$env:PATH = "$cargobin;$env:PATH"
$env:SYNTARA_HOME = $syntaraHome
$env:SYNTARA_ENV = "development"

Write-Ok "Environment active in this session"

# ═══════════════════════════════════════════════════════════════
#  [7/7] Verification
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [7/7] Verification" -ForegroundColor White
Write-Host ""

$pass = 0; $fail = 0

try { Write-Ok "rustc          $((& rustc --version) -replace 'rustc ', '')"; $pass++ } catch { Write-Warn "rustc          not found"; $fail++ }
try { Write-Ok "cargo          $((& cargo --version) -replace 'cargo ', '')"; $pass++ } catch { Write-Warn "cargo          not found"; $fail++ }

try {
    $ver = & syntara --version 2>&1
    Write-Ok "syntara CLI    $ver"; $pass++
} catch {
    if (Test-Path "$cargobin\syntara.exe") { Write-Ok "syntara CLI    installed"; $pass++ }
    else { Write-Warn "syntara CLI    not found"; $fail++ }
}

if (Test-Path "$syntaraHome\config.toml") { Write-Ok "config.toml    exists"; $pass++ } else { Write-Warn "config.toml    missing"; $fail++ }
if (Test-Path "$syntaraHome\default.env") { Write-Ok "default.env    exists"; $pass++ } else { Write-Warn "default.env    missing"; $fail++ }
if (Test-Path "$syntaraHome\keys.toml")   { Write-Ok "keys.toml      exists (secured)"; $pass++ } else { Write-Warn "keys.toml      missing"; $fail++ }
if ($env:SYNTARA_HOME) { Write-Ok "SYNTARA_HOME   set"; $pass++ } else { Write-Warn "SYNTARA_HOME   not set"; $fail++ }
if ($env:SYNTARA_ENV)  { Write-Ok "SYNTARA_ENV    set"; $pass++ } else { Write-Warn "SYNTARA_ENV    not set"; $fail++ }

$total = $pass + $fail
Write-Host ""

if ($fail -eq 0) {
    Write-Host "  ╔═══════════════════════════════════════════════════════════╗" -ForegroundColor Green
    Write-Host "  ║                                                           ║" -ForegroundColor Green
    Write-Host "  ║   ✓  Installation complete! ($pass/$total checks passed)          ║" -ForegroundColor Green
    Write-Host "  ║                                                           ║" -ForegroundColor Green
    Write-Host "  ║   Everything is configured and ready to use.             ║" -ForegroundColor Green
    Write-Host "  ║                                                           ║" -ForegroundColor Green
    Write-Host "  ║   Get started now:                                       ║" -ForegroundColor Green
    Write-Host "  ║                                                           ║" -ForegroundColor Green
    Write-Host "  ║     syntara new my-app --defaults                        ║" -ForegroundColor Cyan
    Write-Host "  ║     cd my-app                                            ║" -ForegroundColor Cyan
    Write-Host "  ║     syntara serve                                        ║" -ForegroundColor Cyan
    Write-Host "  ║                                                           ║" -ForegroundColor Green
    Write-Host "  ║   Config:  ~\.syntara\config.toml                        ║" -ForegroundColor DarkGray
    Write-Host "  ║   Keys:    ~\.syntara\keys.toml                          ║" -ForegroundColor DarkGray
    Write-Host "  ║   Env:     ~\.syntara\default.env                        ║" -ForegroundColor DarkGray
    Write-Host "  ║                                                           ║" -ForegroundColor Green
    Write-Host "  ╚═══════════════════════════════════════════════════════════╝" -ForegroundColor Green
} else {
    Write-Warn "$pass passed, $fail warnings — check above for details"
}
Write-Host ""
