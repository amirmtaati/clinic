//! Native, local-only clinic IPC.
#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use clinic_db::{
    api::{Command, Reply},
    Clinic, Error,
};
use std::{
    sync::{Arc, Mutex},
    time::SystemTime,
};
use tauri::{Manager, State};
use zeroize::Zeroizing;

type Host = Arc<Mutex<Option<Clinic>>>;

#[cfg(target_os = "linux")]
fn machine_id() -> Option<String> {
    std::fs::read_to_string("/etc/machine-id").ok()
}
#[cfg(target_os = "windows")]
fn machine_id() -> Option<String> {
    let output = std::process::Command::new("reg.exe")
        .args([
            "query",
            r"HKLM\SOFTWARE\Microsoft\Cryptography",
            "/v",
            "MachineGuid",
            "/reg:64",
        ])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    text.lines()
        .find(|s| s.contains("MachineGuid"))?
        .split_whitespace()
        .last()
        .map(str::to_owned)
}
#[cfg(target_os = "macos")]
fn machine_id() -> Option<String> {
    let output = std::process::Command::new("/usr/sbin/ioreg")
        .args(["-rd1", "-c", "IOPlatformExpertDevice"])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let line = text.lines().find(|s| s.contains("\"IOPlatformUUID\""))?;
    Some(line.split_once('=')?.1.trim().trim_matches('"').to_owned())
}

fn pinned_keys() -> Option<Vec<(String, [u8; 32])>> {
    option_env!("CLINIC_LICENSE_KEYS")
        .unwrap_or_default()
        .split_whitespace()
        .map(|item| {
            let (id, encoded) = item.split_once('=')?;
            if id.is_empty() || (id == "dev" && !cfg!(debug_assertions)) {
                return None;
            }
            Some((
                id.to_owned(),
                URL_SAFE_NO_PAD.decode(encoded).ok()?.try_into().ok()?,
            ))
        })
        .collect()
}

#[tauri::command]
async fn clinic(state: State<'_, Host>, payload: String) -> Result<Reply, &'static str> {
    let host = Arc::clone(&state);
    let payload = Zeroizing::new(payload);
    if payload.len() > 262_144 {
        return Err("request_too_large");
    }
    tauri::async_runtime::spawn_blocking(move || {
        let input: Command = serde_json::from_str(&payload).map_err(|_| "invalid_request")?;
        let mut guard = host.lock().map_err(|_| "unavailable")?;
        let runtime = guard.as_mut().ok_or("unavailable")?;
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(|_| "clock_error")?;
        runtime
            .call(
                input,
                i64::try_from(now.as_secs()).map_err(|_| "clock_error")?,
            )
            .map_err(|e| match e {
                Error::Rule(code) => code,
                _ => "storage_error",
            })
    })
    .await
    .map_err(|_| "unavailable")?
}

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let host = machine_id()
                .filter(|s| !s.trim().is_empty())
                .and_then(|id| {
                    Some(Clinic::new(
                        app.path().app_local_data_dir().ok()?,
                        clinic_license::fingerprint(&id),
                        pinned_keys()?,
                    ))
                });
            app.manage(Arc::new(Mutex::new(host)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![clinic])
        .run(tauri::generate_context!())
}
