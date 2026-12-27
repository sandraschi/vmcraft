//! Cross-platform QEMU / Linux KVM provider (`qemu-system-x86_64`, `qemu-img`).
//!
//! Read-only verbs (`qemu_probe`, `qemu_list`) run without confirmation and return
//! structured `status: down` JSON when QEMU is not installed. Mutating verbs
//! (`qemu_disk_create`, `qemu_start`, `qemu_stop`) require `confirm: true` / `--yes`
//! / `VMCRAFT_ALLOW_MUTATE=1`.

use crate::vm::{down, gate, run_capture, valid_name, NAME_RULE};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn qemu_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    home.join(".vmcraft").join("qemu")
}

fn qemu_system_bin() -> &'static str {
    if cfg!(windows) {
        "qemu-system-x86_64.exe"
    } else {
        "qemu-system-x86_64"
    }
}

fn qemu_img_bin() -> &'static str {
    if cfg!(windows) {
        "qemu-img.exe"
    } else {
        "qemu-img"
    }
}

/// Pure argument builder for `qemu-system-x86_64` (tested without spawning QEMU).
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_qemu_start_args(
    name: &str,
    disk_path: &str,
    iso_path: Option<&str>,
    memory_mb: u32,
    cpus: u32,
    ssh_port: Option<u16>,
    enable_kvm: bool,
    pidfile: &Path,
) -> Result<Vec<String>, String> {
    if !valid_name(name, 64) {
        return Err(format!("vm {NAME_RULE}"));
    }
    if disk_path.trim().is_empty() {
        return Err("disk_path must be non-empty".to_string());
    }
    if !(256..=262_144).contains(&memory_mb) {
        return Err("memory_mb must be in 256..=262144".to_string());
    }
    if !(1..=64).contains(&cpus) {
        return Err("cpus must be in 1..=64".to_string());
    }
    if let Some(p) = ssh_port {
        if p < 1024 {
            return Err("ssh_port must be >= 1024 (unprivileged loopback port)".to_string());
        }
    }

    let mut args = vec![
        "-name".to_string(),
        name.trim().to_string(),
        "-m".to_string(),
        memory_mb.to_string(),
        "-smp".to_string(),
        cpus.to_string(),
        "-drive".to_string(),
        format!("file={},format=qcow2,if=virtio", disk_path.trim()),
        "-display".to_string(),
        "none".to_string(),
        "-pidfile".to_string(),
        pidfile.display().to_string(),
    ];

    if enable_kvm {
        args.push("-enable-kvm".to_string());
        args.push("-cpu".to_string());
        args.push("host".to_string());
    }

    if let Some(iso) = iso_path.map(str::trim).filter(|s| !s.is_empty()) {
        args.push("-cdrom".to_string());
        args.push(iso.to_string());
        args.push("-boot".to_string());
        args.push("d".to_string());
    }

    if let Some(port) = ssh_port {
        args.push("-netdev".to_string());
        args.push(format!("user,id=net0,hostfwd=tcp:127.0.0.1:{port}-:22"));
        args.push("-device".to_string());
        args.push("virtio-net-pci,netdev=net0".to_string());
    }

    Ok(args)
}

/// Probe QEMU binary presence, version, and Linux `/dev/kvm` availability.
pub async fn qemu_probe() -> Value {
    let kvm_available = Path::new("/dev/kvm").exists();
    let sys_ver = run_capture(qemu_system_bin(), &["--version"], 10).await;
    let img_ver = run_capture(qemu_img_bin(), &["--version"], 10).await;
    match sys_ver {
        Ok(ver) => {
            let first_line = ver.lines().next().unwrap_or("").trim().to_string();
            json!({
                "tool": "qemu_probe",
                "status": "ok",
                "installed": true,
                "qemu_version": first_line,
                "qemu_img_installed": img_ver.is_ok(),
                "kvm_available": kvm_available,
                "storage_dir": qemu_dir().display().to_string(),
            })
        }
        Err(e) => json!({
            "tool": "qemu_probe",
            "status": "down",
            "installed": false,
            "qemu_img_installed": img_ver.is_ok(),
            "kvm_available": kvm_available,
            "reason": format!("QEMU not found in PATH: {e}"),
        }),
    }
}

/// List `.qcow2` VM images and PID files in `~/.vmcraft/qemu`.
pub async fn qemu_list() -> Value {
    let dir = qemu_dir();
    let mut vms = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("qcow2") {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let pid_path = dir.join(format!("{name}.pid"));
                let pid = std::fs::read_to_string(&pid_path)
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok());
                let size_bytes = entry.metadata().ok().map(|m| m.len()).unwrap_or(0);
                vms.push(json!({
                    "name": name,
                    "provider": "qemu",
                    "disk": path.display().to_string(),
                    "size_bytes": size_bytes,
                    "pid": pid,
                    "state": if pid.is_some() { "running" } else { "off" },
                }));
            }
        }
    }
    json!({
        "tool": "qemu_list",
        "status": "ok",
        "storage_dir": dir.display().to_string(),
        "count": vms.len(),
        "vms": vms,
    })
}

/// Create a sparse `.qcow2` disk in `~/.vmcraft/qemu/<name>.qcow2` via `qemu-img`.
pub async fn qemu_disk_create(name: &str, size_gb: u32, confirm: bool) -> Value {
    if let Some(g) = gate("qemu_disk_create", confirm) {
        return g;
    }
    if !valid_name(name, 64) {
        return json!({"tool": "qemu_disk_create", "status": "error", "reason": format!("name {NAME_RULE}")});
    }
    if !(1..=2048).contains(&size_gb) {
        return json!({"tool": "qemu_disk_create", "status": "error", "reason": "size_gb must be in 1..=2048"});
    }
    let dir = qemu_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return json!({"tool": "qemu_disk_create", "status": "error", "reason": format!("mkdir {}: {e}", dir.display())});
    }
    let disk_path = dir.join(format!("{}.qcow2", name.trim()));
    let size_arg = format!("{size_gb}G");
    let path_str = disk_path.display().to_string();
    match run_capture(
        qemu_img_bin(),
        &["create", "-f", "qcow2", &path_str, &size_arg],
        30,
    )
    .await
    {
        Ok(out) => json!({
            "tool": "qemu_disk_create",
            "status": "ok",
            "name": name.trim(),
            "disk": path_str,
            "size_gb": size_gb,
            "output": out.trim(),
        }),
        Err(e) => down("qemu_disk_create", &format!("qemu-img failed: {e}")),
    }
}

/// Start a headless QEMU/KVM VM.
#[allow(clippy::too_many_arguments)]
pub async fn qemu_start(
    name: &str,
    disk_path: Option<&str>,
    iso_path: Option<&str>,
    memory_mb: u32,
    cpus: u32,
    ssh_port: Option<u16>,
    enable_kvm: bool,
    confirm: bool,
) -> Value {
    if let Some(g) = gate("qemu_start", confirm) {
        return g;
    }
    let dir = qemu_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return json!({"tool": "qemu_start", "status": "error", "reason": format!("mkdir {}: {e}", dir.display())});
    }
    let resolved_disk = disk_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .unwrap_or_else(|| {
            dir.join(format!("{}.qcow2", name.trim()))
                .display()
                .to_string()
        });
    let pidfile = dir.join(format!("{}.pid", name.trim()));
    let use_kvm = enable_kvm && Path::new("/dev/kvm").exists();
    let args = match build_qemu_start_args(
        name,
        &resolved_disk,
        iso_path,
        memory_mb,
        cpus,
        ssh_port,
        use_kvm,
        &pidfile,
    ) {
        Ok(a) => a,
        Err(e) => return json!({"tool": "qemu_start", "status": "error", "reason": e}),
    };

    let mut cmd = tokio::process::Command::new(qemu_system_bin());
    cmd.args(&args);
    #[cfg(unix)]
    cmd.arg("-daemonize");
    match cmd.spawn() {
        Ok(child) => json!({
            "tool": "qemu_start",
            "status": "ok",
            "name": name.trim(),
            "pid": child.id(),
            "kvm": use_kvm,
            "disk": resolved_disk,
            "ssh_port": ssh_port,
        }),
        Err(e) => down("qemu_start", &format!("spawn {}: {e}", qemu_system_bin())),
    }
}

/// Stop a running QEMU VM tracked by `~/.vmcraft/qemu/<name>.pid`.
pub async fn qemu_stop(name: &str, confirm: bool) -> Value {
    if let Some(g) = gate("qemu_stop", confirm) {
        return g;
    }
    if !valid_name(name, 64) {
        return json!({"tool": "qemu_stop", "status": "error", "reason": format!("name {NAME_RULE}")});
    }
    let pidfile = qemu_dir().join(format!("{}.pid", name.trim()));
    let pid_str = match std::fs::read_to_string(&pidfile) {
        Ok(s) => s.trim().to_string(),
        Err(_) => {
            return json!({"tool": "qemu_stop", "status": "error", "reason": format!("no pidfile for '{}'", name.trim())});
        }
    };
    let res = if cfg!(windows) {
        run_capture("taskkill", &["/PID", &pid_str, "/F"], 15).await
    } else {
        run_capture("kill", &["-TERM", &pid_str], 15).await
    };
    let _ = std::fs::remove_file(&pidfile);
    match res {
        Ok(_) => json!({"tool": "qemu_stop", "status": "ok", "name": name.trim(), "pid": pid_str}),
        Err(e) => json!({"tool": "qemu_stop", "status": "error", "name": name.trim(), "reason": e}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::mutate_allowed;

    #[test]
    fn qemu_start_args_validate_and_bind_loopback_ssh() {
        let pid = Path::new("/tmp/dev.pid");
        let args = build_qemu_start_args(
            "dev-linux",
            "/tmp/dev.qcow2",
            Some("/tmp/alpine.iso"),
            4096,
            4,
            Some(2222),
            true,
            pid,
        )
        .unwrap_or_default();
        assert!(args.contains(&"-enable-kvm".to_string()));
        assert!(args.contains(&"user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22".to_string()));
        assert!(args.contains(&"-cdrom".to_string()));

        assert!(
            build_qemu_start_args("bad;name", "/tmp/a.qcow2", None, 2048, 2, None, false, pid)
                .is_err()
        );
        assert!(build_qemu_start_args("dev", "", None, 2048, 2, None, false, pid).is_err());
        assert!(
            build_qemu_start_args("dev", "/tmp/a.qcow2", None, 128, 2, None, false, pid).is_err()
        );
        assert!(
            build_qemu_start_args("dev", "/tmp/a.qcow2", None, 2048, 0, None, false, pid).is_err()
        );
        assert!(
            build_qemu_start_args("dev", "/tmp/a.qcow2", None, 2048, 2, Some(22), false, pid)
                .is_err()
        );
    }

    #[tokio::test]
    async fn qemu_mutating_verbs_refuse_without_confirm() {
        if mutate_allowed() {
            return;
        }
        let d = qemu_disk_create("q1", 20, false).await;
        let s = qemu_start(
            "q1",
            Some("/tmp/q1.qcow2"),
            None,
            2048,
            2,
            Some(2222),
            false,
            false,
        )
        .await;
        let k = qemu_stop("q1", false).await;
        for v in [d, s, k] {
            let reason = v.get("reason").and_then(|r| r.as_str()).unwrap_or("");
            assert!(reason.contains("--yes"), "ungated qemu verb: {v}");
        }
    }
}
