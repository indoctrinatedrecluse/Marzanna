<#
.SYNOPSIS
    Builds (when inside source repo) and launches Marzanna (standalone Marzanna.exe or Godot 4 Altar + daemon + Quick-Peek).
.EXAMPLE
    .\scripts\run.ps1
    .\scripts\run.ps1 -WithPeek
    .\scripts\run.ps1 -PeekOnly
    .\scripts\run.ps1 -Release
#>
[CmdletBinding()]
param(
    [switch]$Release,
    [switch]$SkipBuild,
    [switch]$PeekOnly,
    [switch]$WithPeek,
    [switch]$DaemonOnly
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$HasCargoProject = (Test-Path (Join-Path $RepoRoot "Cargo.toml")) -and (Test-Path (Join-Path $RepoRoot "crates"))
if (-not $HasCargoProject) {
    $SkipBuild = $true
}

$Profile = if ($Release) { "release" } else { "debug" }
$TargetDir = Join-Path $RepoRoot "target\$Profile"
if (-not (Test-Path (Join-Path $TargetDir "marzanna-daemon.exe"))) {
    if (Test-Path (Join-Path $RepoRoot "marzanna-daemon.exe")) {
        $TargetDir = $RepoRoot
    } elseif (Test-Path (Join-Path $RepoRoot "target\release\marzanna-daemon.exe")) {
        $TargetDir = Join-Path $RepoRoot "target\release"
    }
}

$GodotDir = Join-Path $RepoRoot "godot"
$StandaloneExe = Join-Path $RepoRoot "Marzanna.exe"
if (-not (Test-Path $StandaloneExe)) {
    $StandaloneExe = Join-Path $TargetDir "Marzanna.exe"
}

function Write-Frost($msg) {
    Write-Host "[Marzanna] $msg" -ForegroundColor Cyan
}

function Find-Godot {
    $cmd = Get-Command "godot.exe" -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $cmd2 = Get-Command "godot" -ErrorAction SilentlyContinue
    if ($cmd2) { return $cmd2.Source }

    $wingetGlob = Join-Path $env:LOCALAPPDATA "Microsoft\WinGet\Packages\GodotEngine.GodotEngine*\godot.exe"
    $found = Get-ChildItem $wingetGlob -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found) { return $found.FullName }
    return $null
}

# Stop existing Marzanna processes so Windows doesn't lock binaries during rebuild
if (-not $SkipBuild) {
    foreach ($procName in @("Marzanna", "marzanna-peek", "marzanna-daemon")) {
        $running = Get-Process -Name $procName -ErrorAction SilentlyContinue
        if ($running) {
            Write-Frost "Stopping running $procName before build..."
            $running | Stop-Process -Force
            Start-Sleep -Milliseconds 300
        }
    }

    Write-Frost "Building Rust workspace ($Profile)..."
    Push-Location $RepoRoot
    try {
        if ($Release) {
            cargo build --workspace --release
        } else {
            cargo build --workspace
        }
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE"
        }
    } finally {
        Pop-Location
    }
    $TargetDir = Join-Path $RepoRoot "target\$Profile"
}

$DaemonExe = Join-Path $TargetDir "marzanna-daemon.exe"
$PeekExe = Join-Path $TargetDir "marzanna-peek.exe"
$GdextDll = Join-Path $TargetDir "marzanna_gdext.dll"

if (-not (Test-Path $DaemonExe)) { throw "Missing $DaemonExe" }
if (-not (Test-Path $GdextDll)) { throw "Missing $GdextDll" }

# Ensure daemon is running
$existingDaemon = Get-Process -Name "marzanna-daemon" -ErrorAction SilentlyContinue
if (-not $existingDaemon) {
    Write-Frost "Awakening marzanna-daemon (tray + Named Pipe \\.\pipe\marzanna)..."
    Start-Process -FilePath $DaemonExe -WorkingDirectory $RepoRoot -WindowStyle Hidden
} else {
    Write-Frost "marzanna-daemon is already running (PID $($existingDaemon[0].Id))."
}

# Wait briefly for the Named Pipe endpoint to become reachable
$pipeReady = $false
for ($i = 0; $i -lt 25; $i++) {
    if (Test-Path "\\.\pipe\marzanna") {
        $pipeReady = $true
        break
    }
    Start-Sleep -Milliseconds 150
}
if ($pipeReady) {
    Write-Frost "Named Pipe \\.\pipe\marzanna is active."
} else {
    Write-Warning "Named Pipe \\.\pipe\marzanna did not appear in time; UI will retry automatically."
}

if ($DaemonOnly) {
    Write-Frost "Daemon running in system tray. Hotkeys: Ctrl+Alt+M (Quick-Peek), Ctrl+Alt+Shift+M (Godot Altar)."
    exit 0
}

if ($PeekOnly -or $WithPeek) {
    if (Test-Path $PeekExe) {
        Write-Frost "Launching Marzanna Quick-Peek HUD..."
        Start-Process -FilePath $PeekExe -WorkingDirectory $RepoRoot
    } else {
        Write-Warning "Missing $PeekExe"
    }
}

if (-not $PeekOnly) {
    if (Test-Path $StandaloneExe) {
        Write-Frost "Summoning Marzanna Altar ($StandaloneExe)..."
        Start-Process -FilePath $StandaloneExe -WorkingDirectory $RepoRoot
    } else {
        $GodotExe = Find-Godot
        if (-not $GodotExe) {
            throw "Could not locate standalone Marzanna.exe or godot.exe on PATH."
        }
        Write-Frost "Summoning Godot 4 Altar ($GodotExe --path `"$GodotDir`")..."
        Start-Process -FilePath $GodotExe -ArgumentList @("--path", $GodotDir) -WorkingDirectory $RepoRoot
    }
}

Write-Frost "Marzanna is live! Hotkeys: Ctrl+Alt+M (Quick-Peek), Ctrl+Alt+Shift+M (Altar)."
