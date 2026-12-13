& {
# ═══════════════════════════════════════════════════════════════
#  Syntara Framework - Windows Installer
#
#  Single command in PowerShell (Run as Administrator):
#    irm https://raw.githubusercontent.com/sahachamod/Syntera/main/install.ps1 | iex
# ═══════════════════════════════════════════════════════════════

$ErrorActionPreference = "Continue"

# Stock Windows PowerShell 5.1 may not default to TLS 1.2, which GitHub,
# raw.githubusercontent.com and static.rust-lang.org all require. Without
# this, every Invoke-WebRequest/Invoke-RestMethod call below can fail with
# "Could not create SSL/TLS secure channel" on older or default setups.
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {}

function Gen-HexKey { param([int]$bytes = 32)
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $buf = New-Object byte[] $bytes
    $rng.GetBytes($buf)
    return ($buf | ForEach-Object { $_.ToString("x2") }) -join ''
}

function WStep($msg) { Write-Host "    >  $msg" -ForegroundColor Cyan }
function WOk($msg)   { Write-Host "    +  $msg" -ForegroundColor Green }
function WWarn($msg)  { Write-Host "    !  $msg" -ForegroundColor Yellow }
function WErr($msg)   { Write-Host "    X  $msg" -ForegroundColor Red }

function Find-VsWhere {
    foreach ($base in @("${env:ProgramFiles(x86)}", "${env:ProgramFiles}")) {
        $p = "$base\Microsoft Visual Studio\Installer\vswhere.exe"
        if (Test-Path $p) { return $p }
    }
    return $null
}

function Find-VcVarsAll {
    $vswhere = Find-VsWhere
    if (-not $vswhere) { return $null }
    try {
        $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
    } catch { return $null }
    if (-not $vsPath) { return $null }
    $vcvars = Join-Path $vsPath "VC\Auxiliary\Build\vcvarsall.bat"
    if (Test-Path $vcvars) { return $vcvars }
    return $null
}

# Loads PATH/INCLUDE/LIB/LIBPATH from vcvarsall.bat into the current session,
# since installing VS Build Tools alone does not put link.exe on PATH.
function Import-VsDevEnv {
    $vcvars = Find-VcVarsAll
    if (-not $vcvars) { return $false }

    $marker = "___VSDEVENV_BEGIN___"
    $tempFile = [System.IO.Path]::GetTempFileName()
    try {
        cmd /c "`"$vcvars`" x64 >nul 2>&1 && echo $marker && set" > $tempFile 2>$null
        $lines = Get-Content $tempFile
    } finally {
        Remove-Item $tempFile -Force -ErrorAction SilentlyContinue
    }

    $idx = [array]::IndexOf($lines, $marker)
    if ($idx -lt 0) { return $false }

    foreach ($line in $lines[($idx + 1)..($lines.Length - 1)]) {
        if ($line -match '^(PATH|INCLUDE|LIB|LIBPATH)=(.*)$') {
            Set-Item -Path "Env:$($Matches[1])" -Value $Matches[2]
        }
    }
    try { $null = Get-Command link.exe -ErrorAction Stop; return $true } catch { return $false }
}

Write-Host ""
Write-Host "  =======================================================" -ForegroundColor Magenta
Write-Host "     SYNTARA FRAMEWORK INSTALLER                           " -ForegroundColor Magenta
Write-Host "     Quantum-grade security. Zero-config velocity.         " -ForegroundColor Magenta
Write-Host "     Single command - fully configured - ready to build.   " -ForegroundColor Magenta
Write-Host "  =======================================================" -ForegroundColor Magenta
Write-Host ""

$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    WWarn "Not running as Administrator. Some steps may require elevation."
    WWarn "Recommended: Right-click PowerShell -> Run as Administrator"
    Write-Host ""
}

$cargobin = "$env:USERPROFILE\.cargo\bin"
$syntaraHome = "$env:USERPROFILE\.syntara"

# ═══════════════════════════════════════════════════════════════
#  Step 1 of 7: Visual Studio Build Tools
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 1 of 7: Visual Studio Build Tools" -ForegroundColor White
Write-Host ""

$hasVS = $false
$vsw = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vsw) {
    try {
        $result = & $vsw -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
        if ($result) { $hasVS = $true }
    } catch {}
}
if (-not $hasVS) {
    $vsw2 = "${env:ProgramFiles}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vsw2) {
        try {
            $result = & $vsw2 -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
            if ($result) { $hasVS = $true }
        } catch {}
    }
}
if (-not $hasVS) {
    try { $null = Get-Command cl.exe -ErrorAction Stop; $hasVS = $true } catch {}
}

if (-not $isAdmin -and -not $hasVS) {
    WWarn "Auto-installing VS Build Tools requires Administrator privileges."
    WWarn "Re-run this installer from an elevated PowerShell, or install manually:"
    WWarn "https://visualstudio.microsoft.com/visual-cpp-build-tools/ (Desktop development with C++)"
}

if (-not $hasVS) {
    WStep "Installing Visual Studio Build Tools..."
    WStep "This may take 5-10 minutes. Please wait..."
    try {
        $installerUrl = "https://aka.ms/vs/17/release/vs_BuildTools.exe"
        $installerPath = "$env:TEMP\vs_BuildTools.exe"
        $vsLogPath = "$env:TEMP\vs_buildtools_install.log"
        Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath -UseBasicParsing -ErrorAction Stop
        # Quote the log path within the array element itself — Start-Process
        # joins -ArgumentList entries with plain spaces and does not quote
        # them, so an unquoted path breaks if %TEMP% contains a space (e.g.
        # a username like "John Doe").
        $proc = Start-Process -FilePath $installerPath -ArgumentList "--quiet","--wait","--norestart","--add","Microsoft.VisualStudio.Workload.VCTools","--includeRecommended","--log","`"$vsLogPath`"" -Wait -PassThru
        $exitCode = $proc.ExitCode
        Remove-Item $installerPath -Force -ErrorAction SilentlyContinue

        # Re-detect: the --quiet installer can silently no-op without elevation.
        $hasVS = $null -ne (Find-VcVarsAll)
        if ($hasVS) {
            WOk "Visual Studio Build Tools installed"
            if ($exitCode -eq 3010) { WWarn "A reboot is recommended to finish the install." }
        } else {
            WErr "Visual Studio Build Tools install did not complete (exit code $exitCode)."
            if (Test-Path $vsLogPath) { WWarn "Installer log: $vsLogPath" }
            WWarn "Install manually: https://visualstudio.microsoft.com/visual-cpp-build-tools/"
            WWarn "Select Desktop development with C++ workload, then re-run this installer"
        }
    } catch {
        WWarn "Could not auto-install VS Build Tools: $($_.Exception.Message)"
        WWarn "Install manually: https://visualstudio.microsoft.com/visual-cpp-build-tools/"
        WWarn "Select Desktop development with C++ workload, then re-run this installer"
    }
} else {
    WOk "C++ build tools already installed"
}

$hasLinker = $false
if ($hasVS) {
    if (Import-VsDevEnv) {
        $hasLinker = $true
        WOk "MSVC linker (link.exe) environment loaded"
    } else {
        WWarn "Found Visual Studio but could not load the MSVC linker environment."
        WWarn "If the build below fails with 'link.exe not found', open a 'Developer PowerShell for VS' and re-run this installer there."
    }
}

# ═══════════════════════════════════════════════════════════════
#  Step 2 of 7: Rust Toolchain
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 2 of 7: Rust Toolchain" -ForegroundColor White
Write-Host ""

if (Test-Path $cargobin) { $env:PATH = "$cargobin;$env:PATH" }

$hasRust = $false
try { $null = & rustc --version 2>$null; $hasRust = $true } catch {}

if ($hasRust) {
    try { $rv = (& rustc --version) -replace 'rustc ', ''; WOk "Rust $rv already installed" }
    catch { WOk "Rust already installed" }
} else {
    WStep "Downloading Rust installer..."
    try {
        $rustupUrl = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe"
        $rustupPath = "$env:TEMP\rustup-init.exe"
        Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath -UseBasicParsing -ErrorAction Stop
        WStep "Installing Rust (this takes 1-2 minutes)..."
        & $rustupPath -y --default-toolchain stable 2>$null
        Remove-Item $rustupPath -Force -ErrorAction SilentlyContinue
        $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
        try { $rv = (& rustc --version) -replace 'rustc ', ''; WOk "Rust $rv installed" }
        catch { WOk "Rust installed (open new terminal to use)" }
    } catch {
        WErr "Failed to install Rust"
        WWarn "Install manually: https://rustup.rs"
    }
}

# ═══════════════════════════════════════════════════════════════
#  Step 3 of 7: Syntara CLI
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 3 of 7: Syntara CLI" -ForegroundColor White
Write-Host ""

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

$hasSyntara = $false
try { $null = & syntara --version 2>$null; $hasSyntara = $true } catch {}

if ($hasSyntara) {
    WOk "Syntara CLI already installed"
} else {
    $installed = $false

    # Try pre-built binary
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/sahachamod/Syntera/releases/latest" -ErrorAction Stop
        if ($release -and $release.tag_name) {
            $version = $release.tag_name
            $assetUrl = "https://github.com/sahachamod/Syntera/releases/download/$version/syntara-x86_64-pc-windows-msvc.zip"
            WStep "Downloading Syntara $version binary..."
            $zipPath = "$env:TEMP\syntara-dl.zip"
            $extractPath = "$env:TEMP\syntara-extract"
            Invoke-WebRequest -Uri $assetUrl -OutFile $zipPath -UseBasicParsing -ErrorAction Stop
            if (Test-Path $extractPath) { Remove-Item $extractPath -Recurse -Force }
            Expand-Archive -Path $zipPath -DestinationPath $extractPath -Force
            if (-not (Test-Path $cargobin)) { New-Item -ItemType Directory -Path $cargobin -Force | Out-Null }
            Copy-Item "$extractPath\syntara.exe" "$cargobin\syntara.exe" -Force
            Remove-Item $zipPath -Force -ErrorAction SilentlyContinue
            Remove-Item $extractPath -Recurse -Force -ErrorAction SilentlyContinue
            $installed = $true
            WOk "Syntara CLI $version installed (pre-built binary)"
        }
    } catch {}

    if (-not $installed -and -not $hasLinker) {
        WErr "Skipping build from source: no MSVC linker (link.exe) available."
        WWarn "Fix one of these, then re-run this installer:"
        WWarn "  1. Install Visual Studio Build Tools (Desktop development with C++), from an elevated PowerShell"
        WWarn "  2. Or open 'Developer PowerShell for VS' (Start menu) and run this installer from there"
        WWarn "  3. Or manually run: cargo install --git https://github.com/sahachamod/Syntera.git syntara-cli --force"
    }
    elseif (-not $installed) {
        WStep "Building Syntara CLI from source (1-3 minutes)..."
        WStep "You will see compilation output below:"
        Write-Host ""

        # Run cargo install directly — do NOT pipe output, let user see everything
        & cargo install --git "https://github.com/sahachamod/Syntera.git" syntara-cli --force

        Write-Host ""

        # Verify it actually installed
        $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
        if (Test-Path "$cargobin\syntara.exe") {
            WOk "Syntara CLI installed from source"
        } else {
            WErr "Syntara CLI build failed - syntara.exe not found"
            WWarn "Check the error messages above."
            WWarn "Common fixes:"
            WWarn "  1. Install Visual Studio Build Tools (Desktop development with C++)"
            WWarn "  2. Open a NEW PowerShell as Administrator and re-run this installer"
            WWarn "  3. Or manually run: cargo install --git https://github.com/sahachamod/Syntera.git syntara-cli --force"
        }
    }
}

# ═══════════════════════════════════════════════════════════════
#  Step 4 of 7: Environment Variables
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 4 of 7: Environment Variables" -ForegroundColor White
Write-Host ""

$vars = @(
    @("SYNTARA_HOME",        $syntaraHome),
    @("SYNTARA_ENV",         "development"),
    @("SYNTARA_LOG_LEVEL",   "info"),
    @("SYNTARA_CRYPTO_MODE", "pqc-mlkem1024-mldsa87"),
    @("SYNTARA_DEFAULT_DB",  "postgres")
)

foreach ($pair in $vars) {
    $k = $pair[0]; $v = $pair[1]
    $current = [Environment]::GetEnvironmentVariable($k, "User")
    if (-not $current) { [Environment]::SetEnvironmentVariable($k, $v, "User") }
    Set-Item -Path "Env:$k" -Value $v
    WOk "$k = $v"
}

$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if (-not $userPath) { $userPath = "" }
if ($userPath -notlike "*\.cargo\bin*") {
    [Environment]::SetEnvironmentVariable("PATH", "$cargobin;$userPath", "User")
    WOk "Added $cargobin to permanent PATH"
} else {
    WOk "Cargo bin already in PATH"
}
$env:PATH = "$cargobin;$env:PATH"

# ═══════════════════════════════════════════════════════════════
#  Step 5 of 7: Global Configuration and Security Keys
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 5 of 7: Global Configuration and Security Keys" -ForegroundColor White
Write-Host ""

if (-not (Test-Path $syntaraHome)) { New-Item -ItemType Directory -Path $syntaraHome -Force | Out-Null }

$appKey = Gen-HexKey 32
$jwtSecret = Gen-HexKey 64
$sessionSecret = Gen-HexKey 48
$csrfSecret = Gen-HexKey 32
$timestamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")

# config.toml
$cfg = "# Syntara Framework - Global Configuration`n"
$cfg += "# Generated: $timestamp`n`n"
$cfg += "[environment]`ndefault = `"development`"`nlog_level = `"info`"`n`n"
$cfg += "[defaults]`ndatabase = `"postgres`"`ncss_framework = `"tailwind`"`n"
$cfg += "crypto_mode = `"pqc-mlkem1024-mldsa87`"`ninfra_mode = `"fullstack`"`n`n"
$cfg += "[defaults.crypto]`nkem = `"ml-kem-1024`"`nsign = `"ml-dsa-87`"`ncipher = `"aes-256-gcm`"`n`n"
$cfg += "[defaults.database]`nhost = `"127.0.0.1`"`nport = 5432`n`n"
$cfg += "[security]`napp_key = `"$appKey`"`njwt_secret = `"$jwtSecret`"`n"
$cfg += "session_secret = `"$sessionSecret`"`ncsrf_secret = `"$csrfSecret`"`n"
$cfg += "password_algorithm = `"argon2`"`n`n"
$cfg += "[cli]`ncolor = true`nverbose = false`n`n"
$cfg += "[telemetry]`nenabled = false`n"
[System.IO.File]::WriteAllText("$syntaraHome\config.toml", $cfg)
WOk "config.toml       -> ~\.syntara\config.toml"

# default.env
$denv = "# Syntara Framework - Default Environment Template`n`n"
$denv += "APP_NAME=syntara-app`nAPP_ENV=development`nAPP_PORT=3000`n"
$denv += "APP_KEY=$appKey`nAPP_DEBUG=true`n`n"
$denv += "JWT_SECRET=$jwtSecret`nJWT_EXPIRY=3600`n"
$denv += "SESSION_SECRET=$sessionSecret`nSESSION_LIFETIME=86400`n"
$denv += "CSRF_SECRET=$csrfSecret`n`n"
$denv += "DB_DRIVER=postgres`nDB_TYPE=postgres`nDB_HOST=127.0.0.1`nDB_PORT=5432`n"
$denv += "DB_NAME=syntara_db`nDB_USER=postgres`nDB_PASSWORD=`n`n"
$denv += "CRYPTO_MODE=pqc-mlkem1024-mldsa87`nCRYPTO_KEM=ml-kem-1024`n"
$denv += "CRYPTO_SIGN=ml-dsa-87`nCRYPTO_CIPHER=aes-256-gcm`n`n"
$denv += "LOG_LEVEL=info`nLOG_FORMAT=pretty`n"
$denv += "CORS_ORIGIN=*`nRATE_LIMIT_WINDOW=60`nRATE_LIMIT_MAX=100`n"
[System.IO.File]::WriteAllText("$syntaraHome\default.env", $denv)
WOk "default.env       -> ~\.syntara\default.env"

# keys.toml
$keys = "# Auto-generated security keys - DO NOT SHARE`n"
$keys += "[keys]`napp_key = `"$appKey`"`njwt_secret = `"$jwtSecret`"`n"
$keys += "session_secret = `"$sessionSecret`"`ncsrf_secret = `"$csrfSecret`"`n"
$keys += "generated_at = `"$timestamp`"`n"
[System.IO.File]::WriteAllText("$syntaraHome\keys.toml", $keys)

try {
    $acl = Get-Acl "$syntaraHome\keys.toml"
    $acl.SetAccessRuleProtection($true, $false)
    $rule = New-Object System.Security.AccessControl.FileSystemAccessRule($env:USERNAME, "FullControl", "Allow")
    $acl.SetAccessRule($rule)
    Set-Acl -Path "$syntaraHome\keys.toml" -AclObject $acl -ErrorAction SilentlyContinue
} catch {}
WOk "keys.toml         -> ~\.syntara\keys.toml (owner-only)"

Write-Host ""
WOk ("APP_KEY           = " + $appKey.Substring(0,12) + "...")
WOk ("JWT_SECRET        = " + $jwtSecret.Substring(0,12) + "...")
WOk ("SESSION_SECRET    = " + $sessionSecret.Substring(0,12) + "...")
WOk ("CSRF_SECRET       = " + $csrfSecret.Substring(0,12) + "...")

# ═══════════════════════════════════════════════════════════════
#  Step 6 of 7: Activate Environment
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 6 of 7: Activating Environment" -ForegroundColor White
Write-Host ""

$env:PATH = "$cargobin;$env:PATH"
$env:SYNTARA_HOME = $syntaraHome
$env:SYNTARA_ENV = "development"
WOk "All environment variables active in this session"
WOk "Permanent variables set for all future terminals"

# ═══════════════════════════════════════════════════════════════
#  Step 7 of 7: Verification
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 7 of 7: Verification" -ForegroundColor White
Write-Host ""

$pass = 0; $fail = 0

try { $v = (& rustc --version 2>$null); WOk "rustc          $($v -replace 'rustc ','')"; $pass++ }
catch { WWarn "rustc          not found"; $fail++ }

try { $v = (& cargo --version 2>$null); WOk "cargo          $($v -replace 'cargo ','')"; $pass++ }
catch { WWarn "cargo          not found"; $fail++ }

try {
    $v = (& syntara --version 2>$null)
    if ($v) { WOk "syntara CLI    $v"; $pass++ }
    else { throw "empty" }
} catch {
    if (Test-Path "$cargobin\syntara.exe") { WOk "syntara CLI    installed (open new terminal)"; $pass++ }
    else { WWarn "syntara CLI    not found"; $fail++ }
}

if (Test-Path "$syntaraHome\config.toml") { WOk "config.toml    OK"; $pass++ } else { WWarn "config.toml    missing"; $fail++ }
if (Test-Path "$syntaraHome\default.env") { WOk "default.env    OK"; $pass++ } else { WWarn "default.env    missing"; $fail++ }
if (Test-Path "$syntaraHome\keys.toml")   { WOk "keys.toml      OK"; $pass++ } else { WWarn "keys.toml      missing"; $fail++ }
if ($env:SYNTARA_HOME) { WOk "SYNTARA_HOME   OK"; $pass++ } else { WWarn "SYNTARA_HOME   not set"; $fail++ }
if ($env:SYNTARA_ENV)  { WOk "SYNTARA_ENV    OK"; $pass++ } else { WWarn "SYNTARA_ENV    not set"; $fail++ }

$total = $pass + $fail
Write-Host ""

if ($fail -eq 0) {
    Write-Host "  =======================================================" -ForegroundColor Green
    Write-Host "     INSTALLATION COMPLETE! ($pass of $total checks passed)" -ForegroundColor Green
    Write-Host "  =======================================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "     Everything is configured and ready to use." -ForegroundColor Green
    Write-Host ""
    Write-Host "     Open a NEW terminal, then:" -ForegroundColor White
    Write-Host ""
    Write-Host "       syntara new my-app --defaults" -ForegroundColor Cyan
    Write-Host "       cd my-app" -ForegroundColor Cyan
    Write-Host "       syntara serve" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "     Files created:" -ForegroundColor DarkGray
    Write-Host "       ~\.syntara\config.toml    (global config)" -ForegroundColor DarkGray
    Write-Host "       ~\.syntara\keys.toml      (security keys)" -ForegroundColor DarkGray
    Write-Host "       ~\.syntara\default.env    (project template)" -ForegroundColor DarkGray
} else {
    Write-Host "  =======================================================" -ForegroundColor Yellow
    Write-Host "     INSTALL FINISHED: $pass passed, $fail warnings" -ForegroundColor Yellow
    Write-Host "  =======================================================" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "     Open a NEW terminal and run:  syntara --version" -ForegroundColor White
}
Write-Host ""

}
