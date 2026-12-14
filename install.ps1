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

# cargo installs binaries into $CARGO_HOME\bin, and rustup-init honours
# CARGO_HOME too, so use it when it is set instead of assuming ~\.cargo.
function Resolve-CargoHome {
    $candidates = @(
        $env:CARGO_HOME,
        [Environment]::GetEnvironmentVariable("CARGO_HOME", "User"),
        [Environment]::GetEnvironmentVariable("CARGO_HOME", "Machine")
    )
    foreach ($candidate in $candidates) {
        if ($candidate) { return $candidate.TrimEnd('\', '/') }
    }
    return "$env:USERPROFILE\.cargo"
}

# Host triple of the active Rust toolchain (x86_64-pc-windows-msvc,
# x86_64-pc-windows-gnu, ...), or $null when Rust is not installed.
function Get-RustHost {
    try {
        $line = & rustc -vV 2>$null | Where-Object { $_ -like 'host:*' } | Select-Object -First 1
        if ($line) { return ($line -replace '^host:\s*', '').Trim() }
    } catch {}
    return $null
}

# Visual Studio instances that were registered but never finished installing,
# for example an install that was interrupted or ran without elevation.
# vswhere only lists them with -all.
function Get-IncompleteVsInstances {
    $vswhere = Find-VsWhere
    if (-not $vswhere) { return @() }
    try {
        $json = (& $vswhere -all -products * -format json 2>$null) -join "`n"
        if (-not $json.Trim()) { return @() }
        $instances = ConvertFrom-Json $json
        return @($instances | Where-Object { -not $_.isComplete })
    } catch { return @() }
}

# True when the ;-separated $PathList has $Dir, ignoring case, / vs \,
# a trailing \ and %VARIABLES%.
function Test-PathListContains([string]$PathList, [string]$Dir) {
    if (-not $PathList) { return $false }
    $normalize = {
        param($p)
        [Environment]::ExpandEnvironmentVariables($p.Trim().Trim('"')).Replace('/', '\').TrimEnd('\').ToLowerInvariant()
    }
    $target = & $normalize $Dir
    foreach ($entry in ($PathList -split ';')) {
        if ($entry.Trim() -and ((& $normalize $entry) -eq $target)) { return $true }
    }
    return $false
}

# Runs syntara.exe --version. Returns $null when it works, otherwise the reason.
function Test-SyntaraExe([string]$Exe) {
    if (-not (Test-Path $Exe)) { return "not found at $Exe" }
    try {
        $null = & $Exe --version 2>$null
        if ($LASTEXITCODE -eq 0) { return $null }
        if ($LASTEXITCODE -eq -1073741515) {
            # 0xC0000135 STATUS_DLL_NOT_FOUND: VCRUNTIME140.dll is missing.
            return "it needs the Microsoft Visual C++ Redistributable: https://aka.ms/vs/17/release/vc_redist.x64.exe"
        }
        return "exit code $LASTEXITCODE"
    } catch { return $_.Exception.Message }
}

# Tag of the latest release, read from where github.com/<repo>/releases/latest
# redirects to (.../releases/tag/<tag>). Unlike api.github.com this is not
# limited to 60 requests an hour per IP address. $null when it fails.
function Get-LatestReleaseTag([string]$Repo) {
    try {
        $response = Invoke-WebRequest -Uri "https://github.com/$Repo/releases/latest" -Method Head -UseBasicParsing -ErrorAction Stop
        $uri = $null
        if ($response.BaseResponse.ResponseUri) {
            $uri = $response.BaseResponse.ResponseUri.AbsoluteUri                 # Windows PowerShell 5.1
        } elseif ($response.BaseResponse.RequestMessage) {
            $uri = $response.BaseResponse.RequestMessage.RequestUri.AbsoluteUri   # PowerShell 7
        }
        if ($uri -match '/releases/tag/([^/?#]+)') { return [uri]::UnescapeDataString($Matches[1]) }
    } catch {}
    return $null
}

# Downloads the latest release's Windows binary into $Dest, checks it against
# the release's SHA256SUMS.txt and makes sure it starts. Prints why on failure.
function Install-PrebuiltSyntara([string]$Dest) {
    $repo = "sahachamod/Syntera"
    $asset = "syntara-x86_64-pc-windows-msvc.zip"
    $work = Join-Path $env:TEMP ("syntara-install-" + [guid]::NewGuid().ToString("N"))
    try {
        # The API lists the release's files, but allows only 60 requests an hour
        # per IP address, which everyone behind one office or school network
        # shares. Without it, take the tag from the github.com redirect instead.
        $version = $null
        $names = $null
        try {
            $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -UseBasicParsing -ErrorAction Stop
            $version = $release.tag_name
            $names = @($release.assets | ForEach-Object { $_.name })
        } catch {
            WWarn "GitHub API request failed ($($_.Exception.Message)); downloading from github.com directly."
            $version = Get-LatestReleaseTag $repo
        }
        if ($names -and $names -notcontains $asset) {
            WWarn "Release $version has no $asset (its release build may not have finished)."
            return $false
        }

        New-Item -ItemType Directory -Path $work -Force | Out-Null
        if ($version) {
            $base = "https://github.com/$repo/releases/download/$version"
            $label = $version
        } else {
            $base = "https://github.com/$repo/releases/latest/download"
            $label = "latest"
        }
        $zip = Join-Path $work $asset
        WStep "Downloading Syntara $label ($asset)..."
        Invoke-WebRequest -Uri "$base/$asset" -OutFile $zip -UseBasicParsing -ErrorAction Stop

        # Without the API's file list, try SHA256SUMS.txt and fall back to an
        # unverified install only when the release does not have one (404).
        $sums = Join-Path $work "SHA256SUMS.txt"
        $haveSums = $false
        if (-not $names -or $names -contains "SHA256SUMS.txt") {
            try {
                Invoke-WebRequest -Uri "$base/SHA256SUMS.txt" -OutFile $sums -UseBasicParsing -ErrorAction Stop
                $haveSums = $true
            } catch {
                $status = $null
                if ($_.Exception.Response) { $status = [int]$_.Exception.Response.StatusCode }
                if ($names -or $status -ne 404) { throw }
            }
        }

        if ($haveSums) {
            $expected = $null
            foreach ($line in Get-Content $sums) {
                $parts = $line.Trim() -split '\s+', 2
                if ($parts.Count -eq 2 -and $parts[1].TrimStart('*') -eq $asset) {
                    $expected = $parts[0].ToLowerInvariant()
                }
            }
            if (-not $expected) {
                WErr "SHA256SUMS.txt of $label has no entry for $asset"
                return $false
            }
            $actual = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash.ToLowerInvariant()
            if ($actual -ne $expected) {
                WErr "Checksum mismatch for $asset (expected $expected, got $actual)"
                return $false
            }
            WOk "Checksum verified (SHA-256)"
        } else {
            WWarn "Release $label publishes no SHA256SUMS.txt; the download is not checksum-verified"
        }

        $extract = Join-Path $work "extract"
        Expand-Archive -Path $zip -DestinationPath $extract -Force
        $exe = Get-ChildItem -Path $extract -Filter "syntara.exe" -Recurse | Select-Object -First 1
        if (-not $exe) {
            WErr "$asset does not contain syntara.exe"
            return $false
        }
        if (-not (Test-Path $Dest)) { New-Item -ItemType Directory -Path $Dest -Force | Out-Null }
        $target = Join-Path $Dest "syntara.exe"
        Copy-Item $exe.FullName $target -Force

        $problem = Test-SyntaraExe $target
        if ($problem) {
            WErr "The downloaded syntara.exe does not run: $problem"
            Remove-Item $target -Force -ErrorAction SilentlyContinue
            return $false
        }
        WOk "Syntara CLI $label installed (pre-built binary) -> $target"
        return $true
    } catch {
        WWarn "Pre-built download failed: $($_.Exception.Message)"
        return $false
    } finally {
        Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# Builds and installs the CLI with cargo, from $RepoRoot when given,
# otherwise from the GitHub repository.
function Install-SyntaraFromSource([string]$RepoRoot) {
    Write-Host ""
    if ($RepoRoot) {
        WStep "Building Syntara CLI from this checkout: $RepoRoot"
        WStep "You will see compilation output below:"
        Write-Host ""
        & cargo install --path (Join-Path $RepoRoot "syntara-cli") --force | Out-Host
    } else {
        WStep "Building Syntara CLI from source (1-3 minutes)..."
        WStep "You will see compilation output below:"
        Write-Host ""
        & cargo install --git "https://github.com/sahachamod/Syntera.git" syntara-cli --force | Out-Host
    }
    $code = $LASTEXITCODE
    Write-Host ""
    if ($code -ne 0) {
        WErr "cargo install failed (exit code $code); see the messages above."
        return $false
    }
    WOk "Syntara CLI installed from source"
    return $true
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

$cargoHome = Resolve-CargoHome
$cargobin = Join-Path $cargoHome "bin"
$syntaraExe = Join-Path $cargobin "syntara.exe"
$syntaraHome = "$env:USERPROFILE\.syntara"
if (Test-Path $cargobin) { $env:PATH = "$cargobin;$env:PATH" }

# Run from a clone (.\install.ps1) instead of irm | iex: build the CLI from
# that checkout, so the installed CLI matches the code next to this script.
$repoRoot = $null
if ($PSScriptRoot -and (Test-Path (Join-Path $PSScriptRoot "syntara-cli\Cargo.toml"))) {
    $repoRoot = $PSScriptRoot
}

$rustHost = Get-RustHost

# ═══════════════════════════════════════════════════════════════
#  Step 1 of 7: C++ Build Tools (linker)
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 1 of 7: C++ Build Tools" -ForegroundColor White
Write-Host ""

$hasLinker = $false
if ($rustHost -like '*-windows-gnu') {
    # The GNU toolchain links with the MinGW linker that rustup ships with it
    # (or a gcc.exe on PATH). It never uses link.exe, so Visual Studio is not needed.
    WOk "Rust uses the GNU toolchain ($rustHost): Visual Studio Build Tools are not needed"
    $hasLinker = $true
    if (Get-Command gcc.exe -ErrorAction SilentlyContinue) {
        WOk "MinGW gcc found"
    } else {
        WWarn "gcc.exe is not on PATH. The Syntara CLI builds without it, but projects whose"
        WWarn "dependencies compile C code (such as ring, used by sqlx and rustls) need MinGW-w64 gcc on PATH."
    }
} else {
    $hasVS = $null -ne (Find-VcVarsAll)
    if (-not $hasVS -and (Get-Command cl.exe -ErrorAction SilentlyContinue)) { $hasVS = $true }

    if (-not $hasVS) {
        $incomplete = Get-IncompleteVsInstances
        foreach ($instance in $incomplete) {
            WWarn "$($instance.displayName) at $($instance.installationPath) never finished installing."
        }
        if ($incomplete.Count -gt 0) {
            WWarn "If the install below fails, open 'Visual Studio Installer' from the Start menu and"
            WWarn "choose Repair (or Modify -> 'Desktop development with C++') on that instance."
        }

        WStep "Installing Visual Studio Build Tools (Desktop development with C++)..."
        if (-not $isAdmin) { WStep "Windows will ask for administrator permission (UAC prompt)." }
        WStep "This may take 5-10 minutes; the Visual Studio Installer window shows progress."
        try {
            $installerUrl = "https://aka.ms/vs/17/release/vs_BuildTools.exe"
            $installerPath = "$env:TEMP\vs_BuildTools.exe"
            $vsLogPath = "$env:TEMP\vs_buildtools_install.log"
            Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath -UseBasicParsing -ErrorAction Stop
            # Quote the log path within the array element itself — Start-Process
            # joins -ArgumentList entries with plain spaces and does not quote
            # them, so an unquoted path breaks if %TEMP% contains a space (e.g.
            # a username like "John Doe").
            $vsArgs = @("--passive", "--wait", "--norestart", "--add", "Microsoft.VisualStudio.Workload.VCTools", "--includeRecommended", "--log", "`"$vsLogPath`"")
            if ($isAdmin) {
                $proc = Start-Process -FilePath $installerPath -ArgumentList $vsArgs -Wait -PassThru
            } else {
                # A non-elevated --quiet install cannot elevate itself and fails, so
                # ask for elevation through UAC instead.
                $proc = Start-Process -FilePath $installerPath -ArgumentList $vsArgs -Verb RunAs -Wait -PassThru
            }
            $exitCode = $proc.ExitCode
            Remove-Item $installerPath -Force -ErrorAction SilentlyContinue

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
            WWarn "Could not install VS Build Tools: $($_.Exception.Message)"
            WWarn "Install manually: https://visualstudio.microsoft.com/visual-cpp-build-tools/"
            WWarn "Select Desktop development with C++ workload, then re-run this installer"
        }
    } else {
        WOk "C++ build tools already installed"
    }

    if ($hasVS) {
        if (Import-VsDevEnv) {
            $hasLinker = $true
            WOk "MSVC linker (link.exe) environment loaded"
        } elseif ((Get-Command cl.exe -ErrorAction SilentlyContinue) -and (Get-Command link.exe -ErrorAction SilentlyContinue)) {
            $hasLinker = $true
            WOk "MSVC linker (link.exe) found on PATH"
        } else {
            WWarn "Found Visual Studio but could not load the MSVC linker environment."
            WWarn "If the build below fails with 'link.exe not found', open a 'Developer PowerShell for VS' and re-run this installer there."
        }
    }
}

# ═══════════════════════════════════════════════════════════════
#  Step 2 of 7: Rust Toolchain
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 2 of 7: Rust Toolchain" -ForegroundColor White
Write-Host ""

if ($rustHost) {
    try { $rv = (& rustc --version) -replace 'rustc ', ''; WOk "Rust $rv already installed ($rustHost)" }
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
        $env:PATH = "$cargobin;$env:PATH"
        $rustHost = Get-RustHost
        try { $rv = (& rustc --version) -replace 'rustc ', ''; WOk "Rust $rv installed" }
        catch { WOk "Rust installed (open new terminal to use)" }
    } catch {
        WErr "Failed to install Rust: $($_.Exception.Message)"
        WWarn "Install manually: https://rustup.rs"
    }
}

# ═══════════════════════════════════════════════════════════════
#  Step 3 of 7: Syntara CLI
# ═══════════════════════════════════════════════════════════════
Write-Host ""
Write-Host "  Step 3 of 7: Syntara CLI" -ForegroundColor White
Write-Host ""

$env:PATH = "$cargobin;$env:PATH"
$canBuild = $hasLinker -and $rustHost

$existing = Get-Command syntara -ErrorAction SilentlyContinue
if ($existing -and -not $repoRoot) {
    WOk "Syntara CLI already installed: $($existing.Source)"
} else {
    $installed = $false
    if ($repoRoot -and $canBuild) { $installed = Install-SyntaraFromSource $repoRoot }
    if (-not $installed) { $installed = Install-PrebuiltSyntara $cargobin }
    if (-not $installed -and -not $repoRoot -and $canBuild) { $installed = Install-SyntaraFromSource $null }

    if (-not $installed) {
        WErr "Syntara CLI was not installed."
        if (-not $rustHost) {
            WWarn "Building from source needs Rust: install it from https://rustup.rs and re-run this installer."
        } elseif (-not $hasLinker) {
            WWarn "Building from source needs a linker, and none is available. Fix one of these, then re-run:"
            WWarn "  1. Install Visual Studio Build Tools with 'Desktop development with C++' (needs administrator):"
            WWarn "     https://visualstudio.microsoft.com/visual-cpp-build-tools/"
            WWarn "  2. Or switch Rust to the GNU toolchain, which does not use Visual Studio:"
            WWarn "     rustup default stable-x86_64-pc-windows-gnu"
        }
        WWarn "Or install manually: cargo install --git https://github.com/sahachamod/Syntera.git syntara-cli --force"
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

# Compare entries rather than matching "*\.cargo\bin*": with CARGO_HOME set
# (e.g. D:\Rust\cargo) that pattern never matches the real bin folder.
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
$machinePath = [Environment]::GetEnvironmentVariable("PATH", "Machine")
if ((Test-PathListContains $userPath $cargobin) -or (Test-PathListContains $machinePath $cargobin)) {
    WOk "$cargobin already in PATH"
} else {
    $newUserPath = if ($userPath) { "$cargobin;$userPath" } else { $cargobin }
    [Environment]::SetEnvironmentVariable("PATH", $newUserPath, "User")
    WOk "Added $cargobin to permanent PATH"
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
    $problem = Test-SyntaraExe $syntaraExe
    if (-not $problem) { WOk "syntara CLI    installed at $syntaraExe (open new terminal)"; $pass++ }
    else { WWarn "syntara CLI    not usable: $problem"; $fail++ }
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
