use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use marzanna_protocol::{APP_VERSION, GITHUB_REPO, UpdateInfo, is_newer_version};
use serde::Deserialize;

const CREATE_NO_WINDOW_DETACHED: u32 = 0x0800_0008;

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

pub fn check_for_updates() -> UpdateInfo {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let ps_cmd = format!(
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         $hdr = @{{ 'User-Agent' = 'Marzanna/{APP_VERSION}'; 'Accept' = 'application/vnd.github+json' }}; \
         Invoke-RestMethod -Uri '{url}' -Headers $hdr -TimeoutSec 10 | ConvertTo-Json -Depth 6 -Compress"
    );

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();

    let Ok(out) = output else {
        return UpdateInfo {
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            error: Some("Failed to invoke Windows PowerShell TLS client".to_string()),
            ..Default::default()
        };
    };

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if stderr.contains("404") {
            return UpdateInfo {
                current_version: APP_VERSION.to_string(),
                latest_version: format!("v{APP_VERSION}"),
                update_available: false,
                release_url: format!("https://github.com/{GITHUB_REPO}/releases"),
                release_notes: "You hold the latest Winter Sanctum build (no newer GitHub release found).".to_string(),
                ..Default::default()
            };
        }
        return UpdateInfo {
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            error: Some(if stderr.is_empty() {
                "Update check failed".to_string()
            } else {
                stderr
            }),
            ..Default::default()
        };
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let Ok(rel) = serde_json::from_str::<GhRelease>(stdout.trim()) else {
        return UpdateInfo {
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            error: Some("Invalid GitHub Releases JSON response".to_string()),
            ..Default::default()
        };
    };

    let chosen_asset = rel
        .assets
        .iter()
        .find(|a| {
            let l = a.name.to_ascii_lowercase();
            l.ends_with(".zip") && l.contains("windows")
        })
        .or_else(|| rel.assets.iter().find(|a| a.name.to_ascii_lowercase().ends_with(".zip")));

    let (download_url, asset_name) = chosen_asset
        .map(|a| (a.browser_download_url.clone(), a.name.clone()))
        .unwrap_or_default();

    let update_available = is_newer_version(APP_VERSION, &rel.tag_name);

    UpdateInfo {
        current_version: APP_VERSION.to_string(),
        latest_version: rel.tag_name,
        update_available,
        release_url: rel.html_url,
        download_url,
        asset_name,
        release_notes: rel.body,
        published_at: rel.published_at,
        error: None,
    }
}

pub fn apply_update(download_url: &str, asset_name: &str) -> Result<String, String> {
    let trusted = download_url.starts_with("https://github.com/")
        || download_url.starts_with("https://objects.githubusercontent.com/")
        || download_url.starts_with("https://release-assets.githubusercontent.com/");
    if !trusted || download_url.contains('\'') || download_url.contains('"') {
        return Err("Untrusted or malformed update download URL".to_string());
    }

    let base_dir = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("Marzanna")
        .join("updates");
    std::fs::create_dir_all(&base_dir)
        .map_err(|e| format!("Failed to create update staging directory: {e}"))?;

    let safe_name = if asset_name.is_empty() {
        "marzanna-update.zip"
    } else {
        asset_name
    };
    let zip_path = base_dir.join(safe_name);
    let extract_dir = base_dir.join("extracted");
    if extract_dir.exists() {
        let _ = std::fs::remove_dir_all(&extract_dir);
    }

    let dl_cmd = format!(
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing; \
         Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
        download_url,
        zip_path.display(),
        zip_path.display(),
        extract_dir.display()
    );

    let dl_out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &dl_cmd])
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| format!("Failed to launch download helper: {e}"))?;

    if !dl_out.status.success() {
        let err = String::from_utf8_lossy(&dl_out.stderr);
        return Err(format!("Failed to download/extract update: {err}"));
    }

    let install_dir = locate_install_dir();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| install_dir.clone());

    let ps1_path = base_dir.join("apply_update.ps1");
    let script = format!(
        r#"Start-Sleep -Seconds 2
foreach ($n in @('Marzanna', 'marzanna-peek', 'marzanna-daemon')) {{
    Get-Process -Name $n -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}}
Start-Sleep -Milliseconds 600
$srcRoot = '{}'
$nested = Get-ChildItem -Path $srcRoot -Directory | Select-Object -First 1
if ($nested -and ((Test-Path (Join-Path $nested.FullName 'Marzanna.exe')) -or (Test-Path (Join-Path $nested.FullName 'marzanna-daemon.exe')) -or (Test-Path (Join-Path $nested.FullName 'target\release\marzanna-daemon.exe')))) {{
    $srcRoot = $nested.FullName
}}
$binSrc = $srcRoot
if (Test-Path (Join-Path $srcRoot 'target\release\marzanna-daemon.exe')) {{
    $binSrc = Join-Path $srcRoot 'target\release'
}}
$binDst = '{}'
$instDst = '{}'
foreach ($bin in @('Marzanna.exe', 'Marzanna.pck', 'marzanna-daemon.exe', 'marzanna-peek.exe', 'marzanna_gdext.dll')) {{
    $s = Join-Path $binSrc $bin
    if (-not (Test-Path $s)) {{ $s = Join-Path $srcRoot $bin }}
    if (Test-Path $s) {{ Copy-Item $s (Join-Path $binDst $bin) -Force }}
}}
foreach ($extra in @('Marzanna-QuickPeek.cmd', 'Marzanna-Tray.cmd', 'Marzanna-Stop.cmd', 'README.md', 'CHANGELOG.md')) {{
    $s = Join-Path $srcRoot $extra
    if (Test-Path $s) {{ Copy-Item $s (Join-Path $instDst $extra) -Force }}
}}
if ((Test-Path (Join-Path $instDst 'godot')) -and (Test-Path (Join-Path $srcRoot 'godot'))) {{
    Copy-Item (Join-Path $srcRoot 'godot\*') (Join-Path $instDst 'godot') -Recurse -Force
}}
if (Test-Path (Join-Path $srcRoot 'scripts')) {{
    New-Item -ItemType Directory -Force -Path (Join-Path $instDst 'scripts') | Out-Null
    Copy-Item (Join-Path $srcRoot 'scripts\*') (Join-Path $instDst 'scripts') -Recurse -Force
}}
$daemon = Join-Path $binDst 'marzanna-daemon.exe'
if (Test-Path $daemon) {{
    Start-Process -FilePath $daemon -WorkingDirectory $instDst -WindowStyle Hidden
}}
$standalone = Join-Path $binDst 'Marzanna.exe'
if (Test-Path $standalone) {{
    Start-Process -FilePath $standalone -WorkingDirectory $instDst
}}
"#,
        extract_dir.display(),
        exe_dir.display(),
        install_dir.display()
    );

    std::fs::write(&ps1_path, script)
        .map_err(|e| format!("Failed to write apply_update.ps1: {e}"))?;

    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &ps1_path.to_string_lossy(),
        ])
        .creation_flags(CREATE_NO_WINDOW_DETACHED)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn updater script: {e}"))?;

    Ok("Prophecy of Renewal staged — restarting daemon into the new release...".to_string())
}

fn locate_install_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().take(5) {
            if anc.join("godot").join("project.godot").exists() {
                return anc.to_path_buf();
            }
        }
        if let Some(p) = exe.parent() {
            return p.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
