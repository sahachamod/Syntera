# ═══════════════════════════════════════════════════════════════
#  Syntara Framework - Windows Installer
#
#  Single command in PowerShell (Run as Administrator):
#
#    irm https://raw.githubusercontent.com/sahachamod/Syntera/main/install.ps1 | iex
#
# ═══════════════════════════════════════════════════════════════

# Don't use Stop globally — handle errors per-step so the script never aborts mid-install
$ErrorActionPreference = "Continue"

function Gen-HexKey([int]$bytes = 32) {
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $buf = New-Object byte[] $bytes
    $rng.GetBytes($buf)
    return ($buf | ForEach-Object { $_.ToString("x2") }) -join ''
}

function Write-Step($msg) { Write-Host "    >  $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "    +  $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "    !  $msg" -ForegroundColor Yellow }
function Write-Err($msg)  { Write-Host "    X  $msg" -ForegroundColor Red }

# ═══════════════════════════════════════════════════════════════
#  Banner
# ═══════════════════════════════════════════════════════════════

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

# Admin check
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Warn "Not running as Administrator. Some steps may require elevation."
    Write-Warn "Recommended: Right-click PowerShell > Run as Administrator"
    Write-Host ""
}

# ═══════════════════════════════════════════════════════════════
#  [1/7] Visual Studio Build Tools
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [1/7] Visual Studio Build Tools" -ForegroundColor White
Write-Host ""

$hasVS = $false

# Check via vswhere
$vsWherePaths = @(
    "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe",
    "${env:ProgramFiles}\Microsoft Visual Studio\Installer\vswhere.exe"
)
foreach ($vsw in $vsWherePaths) {
    if (Test-Path $vsw) {
        try {
            $result = & $vsw -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
            if ($result) { $hasVS = $true; break }
        } catch {}
    }
}

# Fallback: check if cl.exe is in PATH
if (-not $hasVS) {
    try { $null = Get-Command cl.exe -ErrorAction Stop; $hasVS = $true } catch {}
}

if (-not $hasVS) {
    Write-Step "Installing Visual Studio Build Tools..."
    Write-Step "This may take 5-10 minutes. Please wait..."

    try {
        $installerUrl = "https://aka.ms/vs/17/release/vs_BuildTools.exe"
        $installerPath = "$env:TEMP\vs_BuildTools.exe"

        Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath -UseBasicParsing -ErrorAction Stop
        $proc = Start-Process -FilePath $installerPath -ArgumentList `
            "--quiet", "--wait", "--norestart", `
            "--add", "Microsoft.VisualStudio.Workload.VCTools", `
            "--includeRecommended" -Wait -PassThru
        Remove-Item $installerPath -Force -ErrorAction SilentlyContinue
        Write-Ok "Visual Studio Build Tools installed"
    } catch {
        Write-Warn "Could not auto-install VS Build Tools: $($_.Exception.Message)"
        Write-Warn "Install manually: https://visualstudio.microsoft.com/visual-cpp-build-tools/"
        Write-Warn "Select 'Desktop development with C++' workload, then re-run this installer"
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

$cargobin = "$env:USERPROFILE\.cargo\bin"
if (Test-Path $cargobin) { $env:PATH = "$cargobin;$env:PATH" }

$hasRust = $false
try { $null = & rustc --version 2>$null; $hasRust = $true } catch {}

if ($hasRust) {
    try {
        $rustVersion = (& rustc --version) -replace 'rustc ', ''
        Write-Ok "Rust $rustVersion already installed"
    } catch { Write-Ok "Rust already installed" }
} else {
    Write-Step "Downloading Rust installer..."

    try {
        $rustupUrl = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe"
        $rustupPath = "$env:TEMP\rustup-init.exe"

        Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath -UseBasicParsing -ErrorAction Stop

        Write-Step "Installing Rust (this takes 1-2 minutes)..."
        # Use & to run directly in this process — works better with irm | iex than Start-Process
        & $rustupPath -y --default-toolchain stable 2>$null
        Remove-Item $rustupPath -Force -ErrorAction SilentlyContinue

        # Refresh PATH for this session
        $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

        try {
            $rustVersion = (& rustc --version) -replace 'rustc ', ''
            Write-Ok "Rust $rustVersion installed"
        } catch {
            Write-Ok "Rust installed (PATH will update in new terminal)"
        }
    } catch {
        Write-Err "Failed to install Rust: $($_.Exception.Message)"
        Write-Warn "Install manually: https://rustup.rs"
    }
}

# ═══════════════════════════════════════════════════════════════
#  [3/7] Syntara CLI
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [3/7] Syntara CLI" -ForegroundColor White
Write-Host ""

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

$hasSyntara = $false
try { $null = & syntara --version 2>$null; $hasSyntara = $true } catch {}

if ($hasSyntara) {
    Write-Ok "Syntara CLI already installed"
} else {
    $installed = $false

    # Try pre-built binary first (fast)
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/sahachamod/Syntera/releases/latest" -ErrorAction Stop
        if ($release -and $release.tag_name) {
            $version = $release.tag_name
            $assetUrl = "https://github.com/sahachamod/Syntera/releases/download/$version/syntara-x86_64-pc-windows-msvc.zip"

            Write-Step "Downloading Syntara $version binary..."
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
        # No releases yet or download failed — this is expected, fall through to source build
    }

    if (-not $installed) {
        Write-Step "Building Syntara CLI from source..."
        Write-Step "This takes 1-3 minutes on first install. Please wait..."

        try {
            # Show cargo output so user sees progress
            & cargo install --git "https://github.com/sahachamod/Syntera.git" syntara-cli --force 2>&1 | ForEach-Object {
                if ($_ -match "Compiling|Downloading|Installing|Finished") {
                    Write-Step "$_"
                }
            }
            Write-Ok "Syntara CLI installed from source"
            $installed = $true
        } catch {
            Write-Err "Failed to build Syntara CLI: $($_.Exception.Message)"
            Write-Warn "Make sure Rust and VS Build Tools are installed, then try:"
            Write-Warn "  cargo install --git https://github.com/sahachamod/Syntera.git syntara-cli --force"
        }
    }
}

# ═══════════════════════════════════════════════════════════════
#  [4/7] Environment Variables (permanent + current session)
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [4/7] Environment Variables" -ForegroundColor White
Write-Host ""

$syntaraHome = "$env:USERPROFILE\.syntara"

# Set permanent user environment variables
$envVars = [ordered]@{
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
    # Set for current session too
    Set-Item -Path "Env:$key" -Value $envVars[$key]
    Write-Ok "$key = $($envVars[$key])"
}

# Ensure cargo\bin is in permanent User PATH
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if (-not $userPath) { $userPath = "" }
if ($userPath -notlike "*\.cargo\bin*") {
    [Environment]::SetEnvironmentVariable("PATH", "$cargobin;$userPath", "User")
    Write-Ok "Added $cargobin to permanent PATH"
} else {
    Write-Ok "Cargo bin already in PATH"
}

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

# Generate 4 cryptographic security keys
$appKey = Gen-HexKey 32
$jwtSecret = Gen-HexKey 64
$sessionSecret = Gen-HexKey 48
$csrfSecret = Gen-HexKey 32
$timestamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")

# Global config
$configContent = @"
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
"@
[System.IO.File]::WriteAllText("$syntaraHome\config.toml", $configContent)
Write-Ok "config.toml       -> ~\.syntara\config.toml"

# Default .env template for new projects
$envContent = @"
# Syntara Framework - Default Environment Template
# Auto-generated with security keys

# App
APP_NAME=syntara-app
APP_ENV=development
APP_PORT=3000
APP_KEY=$appKey
APP_DEBUG=true

# Security Keys (auto-generated)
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
[System.IO.File]::WriteAllText("$syntaraHome\default.env", $envContent)
Write-Ok "default.env       -> ~\.syntara\default.env"

# Security keys file (restricted)
$keysContent = @"
# Auto-generated security keys - DO NOT SHARE
[keys]
app_key = "$appKey"
jwt_secret = "$jwtSecret"
session_secret = "$sessionSecret"
csrf_secret = "$csrfSecret"
generated_at = "$timestamp"
"@
[System.IO.File]::WriteAllText("$syntaraHome\keys.toml", $keysContent)

# Restrict keys.toml to current user only
try {
    $acl = Get-Acl "$syntaraHome\keys.toml"
    $acl.SetAccessRuleProtection($true, $false)
    $rule = New-Object System.Security.AccessControl.FileSystemAccessRule(
        $env:USERNAME, "FullControl", "Allow")
    $acl.SetAccessRule($rule)
    Set-Acl -Path "$syntaraHome\keys.toml" -AclObject $acl -ErrorAction SilentlyContinue
} catch {}
Write-Ok "keys.toml         -> ~\.syntara\keys.toml (owner-only)"

Write-Host ""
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
Write-Ok "All environment variables active in this session"
Write-Ok "Permanent variables set for all future terminals"

# ═══════════════════════════════════════════════════════════════
#  [7/7] Verification
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  [7/7] Verification" -ForegroundColor White
Write-Host ""

$pass = 0; $fail = 0

try { $v = (& rustc --version 2>$null); Write-Ok "rustc          $($v -replace 'rustc ','')"; $pass++ }
catch { Write-Warn "rustc          not found"; $fail++ }

try { $v = (& cargo --version 2>$null); Write-Ok "cargo          $($v -replace 'cargo ','')"; $pass++ }
catch { Write-Warn "cargo          not found"; $fail++ }

try {
    $v = (& syntara --version 2>$null)
    if ($v) { Write-Ok "syntara CLI    $v"; $pass++ }
    else { throw "empty" }
} catch {
    if (Test-Path "$cargobin\syntara.exe") {
        Write-Ok "syntara CLI    installed (open new terminal to use)"; $pass++
    } else {
        Write-Warn "syntara CLI    not found"; $fail++
    }
}

if (Test-Path "$syntaraHome\config.toml") { Write-Ok "config.toml    OK"; $pass++ } else { Write-Warn "config.toml    missing"; $fail++ }
if (Test-Path "$syntaraHome\default.env") { Write-Ok "default.env    OK"; $pass++ } else { Write-Warn "default.env    missing"; $fail++ }
if (Test-Path "$syntaraHome\keys.toml")   { Write-Ok "keys.toml      OK (secured)"; $pass++ } else { Write-Warn "keys.toml      missing"; $fail++ }
if ($env:SYNTARA_HOME)                    { Write-Ok "SYNTARA_HOME   OK"; $pass++ } else { Write-Warn "SYNTARA_HOME   not set"; $fail++ }
if ($env:SYNTARA_ENV)                     { Write-Ok "SYNTARA_ENV    OK"; $pass++ } else { Write-Warn "SYNTARA_ENV    not set"; $fail++ }

$total = $pass + $fail
Write-Host ""

if ($fail -eq 0) {
    Write-Host "  =======================================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "     INSTALLATION COMPLETE! ($pass/$total checks passed)" -ForegroundColor Green
    Write-Host ""
    Write-Host "     Everything is configured and ready to use." -ForegroundColor Green
    Write-Host ""
    Write-Host "     Get started (open a NEW terminal):" -ForegroundColor White
    Write-Host ""
    Write-Host "       syntara new my-app --defaults" -ForegroundColor Cyan
    Write-Host "       cd my-app" -ForegroundColor Cyan
    Write-Host "       syntara serve" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "     Files created:" -ForegroundColor DarkGray
    Write-Host "       ~\.syntara\config.toml    (global config)" -ForegroundColor DarkGray
    Write-Host "       ~\.syntara\keys.toml      (security keys)" -ForegroundColor DarkGray
    Write-Host "       ~\.syntara\default.env    (project template)" -ForegroundColor DarkGray
    Write-Host ""
    Write-Host "  =======================================================" -ForegroundColor Green
} else {
    Write-Host "  =======================================================" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "     INSTALL FINISHED: $pass passed, $fail warnings" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "     Open a NEW terminal and run:" -ForegroundColor White
    Write-Host "       syntara --version" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "  =======================================================" -ForegroundColor Yellow
}
Write-Host ""
