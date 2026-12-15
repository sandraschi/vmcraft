//! VM/hypervisor protocol: VBoxManage subprocess + Hyper-V probe + sandbox exec.
//! Read-only by default. Mutating ops are NOT in Tier 1 (gated behind --yes in L2).

use crate::creds::with_timeout_secs;
use serde_json::{json, Value};
use std::time::Duration;

pub(crate) fn vboxmanage_candidates() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(p) = std::env::var("VBOXMANAGE_PATH") {
        let t = p.trim().to_string();
        if !t.is_empty() {
            out.push(t);
        }
    }
    let default_win = r"C:\Program Files\Oracle\VirtualBox\VBoxManage.exe";
    if std::path::Path::new(default_win).exists() {
        out.push(default_win.to_string());
    }
    out.push("VBoxManage".to_string());
    if !out.iter().any(|s| s == default_win) {
        out.push(default_win.to_string());
    }
    out
}

pub(crate) async fn run_capture(prog: &str, args: &[&str], secs: u64) -> Result<String, String> {
    let fut = async {
        let mut cmd = tokio::process::Command::new(prog);
        cmd.args(args);
        cmd.kill_on_drop(true);
        let output = cmd
            .output()
            .await
            .map_err(|e| format!("spawn {prog}: {e}"))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(format!(
                "exit {}: {}",
                output.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&output.stderr)
                    .chars()
                    .take(500)
                    .collect::<String>()
            ))
        }
    };
    with_timeout_secs("vbox", secs, fut)
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn down(tool: &str, reason: &str) -> Value {
    json!({"tool": tool, "status": "down", "reason": reason})
}

pub(crate) fn gate(tool: &str, confirm: bool) -> Option<Value> {
    if confirm || mutate_allowed() {
        None
    } else {
        Some(
            json!({"tool": tool, "status": "error", "reason": "mutating op requires --yes or VMCRAFT_ALLOW_MUTATE=1"}),
        )
    }
}

pub(crate) fn valid_name(value: &str, max: usize) -> bool {
    let t = value.trim();
    if t.is_empty() || t.chars().count() > max {
        return false;
    }
    t.chars().all(|c| {
        c.is_ascii_alphanumeric()
            || c == ' '
            || c == '_'
            || c == '-'
            || c == '.'
            || c == '('
            || c == ')'
    })
}

fn valid_token(value: &str, max: usize) -> bool {
    let t = value.trim();
    if t.is_empty() || t.chars().count() > max {
        return false;
    }
    t.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
}

fn valid_ipv4(value: &str) -> bool {
    let parts: Vec<&str> = value.trim().split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    parts.iter().all(|p| {
        !p.is_empty()
            && p.len() <= 3
            && p.chars().all(|c| c.is_ascii_digit())
            && p.parse::<u8>().is_ok()
    })
}

/// True when `run_capture` failed to start the process at all (as opposed to
/// the process running and exiting non-zero or timing out).
pub(crate) fn is_spawn_failure(err: &str) -> bool {
    err.starts_with("spawn ")
}

/// Run VBoxManage, trying each candidate path. Only a spawn failure moves on to
/// the next candidate: a real VBoxManage failure is returned as is, so the
/// reason is not masked and a mutating command is never run twice.
async fn run_vbox(args: &[&str], secs: u64) -> Result<String, String> {
    let mut last_err = String::from("no VBoxManage candidate");
    for cand in vboxmanage_candidates() {
        match run_capture(&cand, args, secs).await {
            Ok(out) => return Ok(out),
            Err(e) if is_spawn_failure(&e) => last_err = e,
            Err(e) => return Err(e),
        }
    }
    Err(last_err)
}

pub async fn status() -> Value {
    let vbox = vbox_probe().await;
    let hyperv = hyperv_probe().await;
    json!({
        "tool": "vmcraft.status",
        "status": "ok",
        "vbox_present": vbox,
        "hyperv_present": hyperv,
        "mutate_allowed": mutate_allowed(),
        "note": "Tier-3 live multi-hypervisor + craft command bus. Mutating verbs gated behind --yes / VMCRAFT_ALLOW_MUTATE=1."
    })
}

pub fn mutate_allowed() -> bool {
    std::env::var("VMCRAFT_ALLOW_MUTATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

async fn vbox_probe() -> bool {
    for cand in vboxmanage_candidates() {
        if run_capture(&cand, &["--version"], 8).await.is_ok() {
            return true;
        }
    }
    false
}

pub async fn hyperv_probe() -> bool {
    let output = run_capture(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "if (Get-Command Get-VM -ErrorAction SilentlyContinue) { Write-Output 'HV_OK' }",
        ],
        5,
    )
    .await;
    match output {
        Ok(t) => t.trim().contains("HV_OK"),
        Err(_) => false,
    }
}

pub async fn hyperv_list() -> Value {
    let output = run_capture(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", "Get-VM -ErrorAction SilentlyContinue | Select-Object Name, State, Id | ConvertTo-Json -Compress"],
        10,
    ).await;
    match output {
        Ok(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return json!({"tool": "hyperv_list", "status": "ok", "count": 0, "vms": []});
            }
            let parsed: Value =
                serde_json::from_str(trimmed).unwrap_or_else(|_| Value::Array(Vec::new()));
            let list = match parsed {
                Value::Array(arr) => arr,
                Value::Object(obj) => vec![Value::Object(obj)],
                _ => Vec::new(),
            };
            let mut vms = Vec::new();
            for item in list {
                let name = item
                    .get("Name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let id = item
                    .get("Id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let state_code = item.get("State").and_then(|v| v.as_u64()).unwrap_or(0);
                let state = match state_code {
                    2 => "running",
                    3 => "off",
                    4 => "stopping",
                    6 => "saved",
                    9 => "paused",
                    _ => "unknown",
                };
                if !name.is_empty() {
                    vms.push(
                        json!({"name": name, "uuid": id, "state": state, "provider": "hyperv"}),
                    );
                }
            }
            json!({"tool": "hyperv_list", "status": "ok", "count": vms.len(), "vms": vms})
        }
        Err(e) => down("hyperv_list", &format!("Hyper-V query failed: {e}")),
    }
}

pub async fn hyperv_start(vm: &str, confirm: bool) -> Value {
    if let Some(g) = gate("hyperv_start", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return json!({"tool": "hyperv_start", "status": "error", "reason": "vm must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    let script = format!("Start-VM -Name '{}'", vm.replace('\'', "''"));
    match run_capture(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", &script],
        30,
    )
    .await
    {
        Ok(_) => json!({"tool": "hyperv_start", "status": "ok", "vm": vm, "action": "start"}),
        Err(e) => json!({"tool": "hyperv_start", "status": "error", "vm": vm, "reason": e}),
    }
}

pub async fn hyperv_stop(vm: &str, force: bool, confirm: bool) -> Value {
    if let Some(g) = gate("hyperv_stop", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return json!({"tool": "hyperv_stop", "status": "error", "reason": "vm must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    let flag = if force { " -TurnOff" } else { " -Save" };
    let script = format!("Stop-VM -Name '{}'{}", vm.replace('\'', "''"), flag);
    match run_capture(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", &script],
        30,
    )
    .await
    {
        Ok(_) => json!({"tool": "hyperv_stop", "status": "ok", "vm": vm, "action": "stop"}),
        Err(e) => json!({"tool": "hyperv_stop", "status": "error", "vm": vm, "reason": e}),
    }
}

const NAME_RULE: &str = "must be 1..64 chars [A-Za-z0-9 _-.()]";

fn err_name(tool: &str, what: &str) -> Value {
    json!({"tool": tool, "status": "error", "reason": format!("{what} {NAME_RULE}")})
}

fn to_strings(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_string()).collect()
}

async fn run_vbox_owned(args: &[String], secs: u64) -> Result<String, String> {
    let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    run_vbox(&refs, secs).await
}

/// Parse `VBoxManage guestproperty get` output; None when unset or not IPv4.
pub(crate) fn parse_guest_ip(output: &str) -> Option<String> {
    output
        .lines()
        .find_map(|l| l.trim().strip_prefix("Value:"))
        .map(|v| v.trim().to_string())
        .filter(|v| valid_ipv4(v))
}

/// Guest IPv4 as reported by Guest Additions (read-only). For NAT guests this is
/// the guest-internal address; use `vm.portforward` to reach it from the host.
pub async fn vm_ip(vm: &str) -> Value {
    if !valid_name(vm, 64) {
        return err_name("vm_ip", "vm");
    }
    let args = to_strings(&[
        "guestproperty",
        "get",
        vm.trim(),
        "/VirtualBox/GuestInfo/Net/0/V4/IP",
    ]);
    match run_vbox_owned(&args, 15).await {
        Ok(out) => match parse_guest_ip(&out) {
            Some(ip) => json!({"tool": "vm_ip", "status": "ok", "vm": vm.trim(), "ip": ip}),
            None => json!({"tool": "vm_ip", "status": "error", "vm": vm.trim(),
                "reason": "no IPv4 reported (VM off, Guest Additions missing, or no address yet)"}),
        },
        Err(e) => json!({"tool": "vm_ip", "status": "error", "vm": vm.trim(), "reason": e}),
    }
}

/// NAT port-forward rule bound to host loopback only; privileged host ports refused.
pub(crate) fn natpf_rule(
    name: &str,
    proto: &str,
    host_port: u16,
    guest_port: u16,
) -> Result<String, String> {
    let name = name.trim();
    if !valid_token(name, 32) {
        return Err("rule name must be 1..32 chars [A-Za-z0-9_.-]".to_string());
    }
    if proto != "tcp" && proto != "udp" {
        return Err("proto must be tcp or udp".to_string());
    }
    if host_port < 1024 {
        return Err("host_port must be 1024..65535 (privileged ports refused)".to_string());
    }
    if guest_port == 0 {
        return Err("guest_port must be 1..65535".to_string());
    }
    Ok(format!(
        "{name},{proto},127.0.0.1,{host_port},,{guest_port}"
    ))
}

pub(crate) fn portforward_args(
    vm: &str,
    running: bool,
    action: &str,
    rule_or_name: &str,
) -> Vec<String> {
    let mut v = if running {
        to_strings(&["controlvm", vm, "natpf1"])
    } else {
        to_strings(&["modifyvm", vm, "--natpf1"])
    };
    if action == "remove" {
        v.push("delete".to_string());
    }
    v.push(rule_or_name.to_string());
    v
}

pub(crate) fn parse_vm_running(info: &str) -> bool {
    info.lines().any(|l| l.trim() == "VMState=\"running\"")
}

/// Directory holding the VM settings file, from `showvminfo --machinereadable`.
pub(crate) fn parse_cfg_dir(info: &str) -> Option<String> {
    let line = info
        .lines()
        .find_map(|l| l.trim().strip_prefix("CfgFile=\""))?;
    let path = line.strip_suffix('"')?.replace("\\\\", "\\");
    let idx = path.rfind(['\\', '/'])?;
    path.get(..idx).map(|s| s.to_string())
}

async fn vm_info_text(vm: &str) -> Result<String, String> {
    run_vbox(&["showvminfo", vm, "--machinereadable"], 20).await
}

/// Add or remove a NAT port forward (loopback only). Works running or powered off.
pub async fn vm_portforward(
    vm: &str,
    action: &str,
    name: &str,
    proto: &str,
    host_port: u16,
    guest_port: u16,
    confirm: bool,
) -> Value {
    if let Some(g) = gate("vm_portforward", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return err_name("vm_portforward", "vm");
    }
    let spec = match action {
        "add" => natpf_rule(name, proto, host_port, guest_port),
        "remove" if valid_token(name.trim(), 32) => Ok(name.trim().to_string()),
        "remove" => Err("rule name must be 1..32 chars [A-Za-z0-9_.-]".to_string()),
        _ => Err("action must be add or remove".to_string()),
    };
    let spec = match spec {
        Ok(s) => s,
        Err(e) => return json!({"tool": "vm_portforward", "status": "error", "reason": e}),
    };
    let running = match vm_info_text(vm.trim()).await {
        Ok(t) => parse_vm_running(&t),
        Err(e) => return json!({"tool": "vm_portforward", "status": "error", "reason": e}),
    };
    let args = portforward_args(vm.trim(), running, action, &spec);
    match run_vbox_owned(&args, 30).await {
        Ok(_) => json!({"tool": "vm_portforward", "status": "ok", "vm": vm.trim(),
            "action": action, "rule": spec, "live": running}),
        Err(e) => {
            json!({"tool": "vm_portforward", "status": "error", "vm": vm.trim(), "reason": e})
        }
    }
}

pub(crate) fn clone_args(
    vm: &str,
    new_name: &str,
    snapshot: Option<&str>,
    linked: bool,
) -> Result<Vec<String>, String> {
    if !valid_name(vm, 64) || !valid_name(new_name, 64) {
        return Err(format!("vm and new_name {NAME_RULE}"));
    }
    if vm.trim() == new_name.trim() {
        return Err("new_name must differ from the source vm".to_string());
    }
    if linked && snapshot.is_none() {
        return Err("a linked clone needs a snapshot".to_string());
    }
    let mut v = to_strings(&[
        "clonevm",
        vm.trim(),
        "--name",
        new_name.trim(),
        "--register",
        "--mode",
        "machine",
    ]);
    if let Some(s) = snapshot {
        if !valid_name(s, 64) {
            return Err(format!("snapshot {NAME_RULE}"));
        }
        v.push("--snapshot".to_string());
        v.push(s.trim().to_string());
    }
    if linked {
        v.push("--options".to_string());
        v.push("link".to_string());
    }
    Ok(v)
}

/// Clone a VM (full by default; linked needs a snapshot). The source is never modified.
pub async fn vm_clone(
    vm: &str,
    new_name: &str,
    snapshot: Option<&str>,
    linked: bool,
    confirm: bool,
) -> Value {
    if let Some(g) = gate("vm_clone", confirm) {
        return g;
    }
    let args = match clone_args(vm, new_name, snapshot, linked) {
        Ok(a) => a,
        Err(e) => return json!({"tool": "vm_clone", "status": "error", "reason": e}),
    };
    match run_vbox_owned(&args, 1800).await {
        Ok(out) => json!({"tool": "vm_clone", "status": "ok", "vm": vm.trim(),
            "new_name": new_name.trim(), "linked": linked,
            "output": out.chars().take(1000).collect::<String>()}),
        Err(e) => json!({"tool": "vm_clone", "status": "error", "vm": vm.trim(), "reason": e}),
    }
}

/// Ordered VBoxManage argument lists to configure a powered-off VM.
pub(crate) fn configure_steps(
    vm: &str,
    cpus: Option<u32>,
    efi: bool,
    tpm2: bool,
    disk: Option<(&str, u32)>,
) -> Result<Vec<Vec<String>>, String> {
    if !valid_name(vm, 64) {
        return Err(format!("vm {NAME_RULE}"));
    }
    if cpus.is_none() && !efi && !tpm2 && disk.is_none() {
        return Err("nothing to configure (give cpus, efi, tpm2 or disk_gb)".to_string());
    }
    if let Some(c) = cpus {
        if !(1..=64).contains(&c) {
            return Err("cpus must be 1..64".to_string());
        }
    }
    let vm = vm.trim();
    let mut steps: Vec<Vec<String>> = Vec::new();
    if cpus.is_some() || efi || tpm2 {
        let mut m = to_strings(&["modifyvm", vm]);
        if let Some(c) = cpus {
            m.push("--cpus".to_string());
            m.push(c.to_string());
        }
        if efi {
            m.push("--firmware".to_string());
            m.push("efi".to_string());
        }
        if tpm2 {
            m.push("--tpm-type".to_string());
            m.push("2.0".to_string());
        }
        steps.push(m);
    }
    if let Some((dir, gb)) = disk {
        if !(1..=2048).contains(&gb) {
            return Err("disk_gb must be 1..2048".to_string());
        }
        let sep = if dir.contains('\\') || !dir.contains('/') {
            '\\'
        } else {
            '/'
        };
        let path = format!("{}{}{}.vdi", dir.trim_end_matches(['\\', '/']), sep, vm);
        let mb = (u64::from(gb) * 1024).to_string();
        steps.push(vec![
            "createmedium".to_string(),
            "disk".to_string(),
            "--filename".to_string(),
            path.clone(),
            "--size".to_string(),
            mb,
            "--format".to_string(),
            "VDI".to_string(),
        ]);
        steps.push(to_strings(&[
            "storagectl",
            vm,
            "--name",
            "SATA",
            "--add",
            "sata",
            "--controller",
            "IntelAhci",
        ]));
        steps.push(vec![
            "storageattach".to_string(),
            vm.to_string(),
            "--storagectl".to_string(),
            "SATA".to_string(),
            "--port".to_string(),
            "0".to_string(),
            "--device".to_string(),
            "0".to_string(),
            "--type".to_string(),
            "hdd".to_string(),
            "--medium".to_string(),
            path,
        ]);
    }
    Ok(steps)
}

/// Configure a powered-off VM: CPUs, EFI firmware, TPM 2.0 (Windows 11), and a new
/// system disk created next to the VM settings file. Stops at the first failing step.
pub async fn vm_configure(
    vm: &str,
    cpus: Option<u32>,
    efi: bool,
    tpm2: bool,
    disk_gb: Option<u32>,
    confirm: bool,
) -> Value {
    if let Some(g) = gate("vm_configure", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return err_name("vm_configure", "vm");
    }
    let info = match vm_info_text(vm.trim()).await {
        Ok(t) => t,
        Err(e) => return json!({"tool": "vm_configure", "status": "error", "reason": e}),
    };
    if parse_vm_running(&info) {
        return json!({"tool": "vm_configure", "status": "error",
            "reason": "vm must be powered off to configure it"});
    }
    let dir = if disk_gb.is_some() {
        match parse_cfg_dir(&info) {
            Some(d) => Some(d),
            None => {
                return json!({"tool": "vm_configure", "status": "error",
                    "reason": "could not determine the VM folder from showvminfo"})
            }
        }
    } else {
        None
    };
    let disk = match (&dir, disk_gb) {
        (Some(d), Some(g)) => Some((d.as_str(), g)),
        _ => None,
    };
    let steps = match configure_steps(vm, cpus, efi, tpm2, disk) {
        Ok(s) => s,
        Err(e) => return json!({"tool": "vm_configure", "status": "error", "reason": e}),
    };
    let total = steps.len();
    for (i, step) in steps.iter().enumerate() {
        if let Err(e) = run_vbox_owned(step, 120).await {
            return json!({"tool": "vm_configure", "status": "error", "vm": vm.trim(),
                "reason": e, "failed_step": i + 1, "steps_total": total});
        }
    }
    json!({"tool": "vm_configure", "status": "ok", "vm": vm.trim(), "steps": total})
}

pub(crate) fn hyperv_snapshot_script(op: &str, vm: &str, snap: &str) -> Result<String, String> {
    if !valid_name(vm, 64) {
        return Err(format!("vm {NAME_RULE}"));
    }
    let v = vm.trim().replace('\'', "''");
    if op == "list" {
        return Ok(format!(
            "Get-VMSnapshot -VMName '{v}' | Select-Object Name,CreationTime,ParentSnapshotName | ConvertTo-Json -Compress"
        ));
    }
    if !valid_name(snap, 64) {
        return Err(format!("snap {NAME_RULE}"));
    }
    let s = snap.trim().replace('\'', "''");
    match op {
        "create" => Ok(format!("Checkpoint-VM -Name '{v}' -SnapshotName '{s}'")),
        "restore" => Ok(format!(
            "Restore-VMSnapshot -VMName '{v}' -Name '{s}' -Confirm:$false"
        )),
        "delete" => Ok(format!(
            "Remove-VMSnapshot -VMName '{v}' -Name '{s}' -Confirm:$false"
        )),
        _ => Err("op must be list, create, restore or delete".to_string()),
    }
}

async fn hyperv_snapshot_run(tool: &str, op: &str, vm: &str, snap: &str) -> Value {
    let script = match hyperv_snapshot_script(op, vm, snap) {
        Ok(s) => s,
        Err(e) => return json!({"tool": tool, "status": "error", "reason": e}),
    };
    match run_capture(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", &script],
        120,
    )
    .await
    {
        Ok(out) => {
            json!({"tool": tool, "status": "ok", "vm": vm.trim(), "snap": snap.trim(),
                "output": out.chars().take(2000).collect::<String>()})
        }
        Err(e) => json!({"tool": tool, "status": "error", "vm": vm.trim(), "reason": e}),
    }
}

pub async fn hyperv_snapshot_list(vm: &str) -> Value {
    hyperv_snapshot_run("hyperv_snapshot_list", "list", vm, "").await
}

pub async fn hyperv_snapshot_create(vm: &str, snap: &str, confirm: bool) -> Value {
    if let Some(g) = gate("hyperv_snapshot_create", confirm) {
        return g;
    }
    hyperv_snapshot_run("hyperv_snapshot_create", "create", vm, snap).await
}

pub async fn hyperv_snapshot_restore(vm: &str, snap: &str, confirm: bool) -> Value {
    if let Some(g) = gate("hyperv_snapshot_restore", confirm) {
        return g;
    }
    hyperv_snapshot_run("hyperv_snapshot_restore", "restore", vm, snap).await
}

pub async fn hyperv_snapshot_delete(vm: &str, snap: &str, confirm: bool) -> Value {
    if let Some(g) = gate("hyperv_snapshot_delete", confirm) {
        return g;
    }
    hyperv_snapshot_run("hyperv_snapshot_delete", "delete", vm, snap).await
}

fn valid_ps_inline(s: &str, max_len: usize) -> bool {
    let t = s.trim();
    !t.is_empty() && t.len() <= max_len && !t.chars().any(|c| matches!(c, '\r' | '\n' | '\0'))
}

pub(crate) fn hyperv_guest_exec_script(
    vm: &str,
    user: &str,
    pass: &str,
    exe: &str,
    args: &[String],
) -> Result<String, String> {
    if !valid_name(vm, 64) {
        return Err(format!("vm {NAME_RULE}"));
    }
    if !valid_ps_inline(user, 128) {
        return Err("user must be non-empty, <= 128 chars, single-line".to_string());
    }
    if pass.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) {
        return Err("pass must not contain control newlines or NUL".to_string());
    }
    if !valid_ps_inline(exe, 512) {
        return Err("exe must be non-empty, <= 512 chars, single-line".to_string());
    }
    for a in args {
        if a.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) {
            return Err("args must not contain newlines or NUL".to_string());
        }
    }
    let q = |raw: &str| raw.replace('\'', "''");
    let v = q(vm.trim());
    let u = q(user.trim());
    let p = q(pass);
    let e = q(exe.trim());
    let quoted_args: Vec<String> = args.iter().map(|a| format!("'{}'", q(a))).collect();
    let invoke = if quoted_args.is_empty() {
        format!("& '{e}'")
    } else {
        format!("& '{e}' {}", quoted_args.join(" "))
    };
    Ok(format!(
        "$sec = ConvertTo-SecureString '{p}' -AsPlainText -Force; \
         $cred = New-Object System.Management.Automation.PSCredential('{u}', $sec); \
         Invoke-Command -VMName '{v}' -Credential $cred -ScriptBlock {{ {invoke} }}"
    ))
}

/// Execute a command inside a running Hyper-V guest via PowerShell Direct (`Invoke-Command -VMName`).
pub async fn hyperv_guest_exec(
    vm: &str,
    user: &str,
    pass: &str,
    exe: &str,
    args: &[String],
    timeout_secs: u64,
    confirm: bool,
) -> Value {
    if let Some(g) = gate("hyperv_guest_exec", confirm) {
        return g;
    }
    let script = match hyperv_guest_exec_script(vm, user, pass, exe, args) {
        Ok(s) => s,
        Err(e) => return json!({"tool": "hyperv_guest_exec", "status": "error", "reason": e}),
    };
    let timeout = timeout_secs.clamp(5, 600);
    match run_capture(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", &script],
        timeout,
    )
    .await
    {
        Ok(out) => json!({
            "tool": "hyperv_guest_exec",
            "status": "ok",
            "vm": vm.trim(),
            "exe": exe.trim(),
            "output": out.chars().take(4000).collect::<String>(),
        }),
        Err(e) => json!({
            "tool": "hyperv_guest_exec",
            "status": "error",
            "vm": vm.trim(),
            "exe": exe.trim(),
            "reason": e,
        }),
    }
}

fn parse_vbox_vm_lines(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        // Format: "Name" {uuid}
        let (name, id) = if let Some(pos) = t.rfind('{') {
            (
                t[..pos].trim().trim_matches('"').to_string(),
                t[pos..].to_string(),
            )
        } else {
            (t.to_string(), String::new())
        };
        out.push((name, id));
    }
    out
}

pub async fn vm_list(limit: Option<u32>) -> Value {
    let mut all_vms: Vec<Value> = Vec::new();
    let mut vbox_found = false;

    for cand in vboxmanage_candidates() {
        if let Ok(text) = run_capture(&cand, &["list", "vms"], 15).await {
            vbox_found = true;
            let running_text = run_capture(&cand, &["list", "runningvms"], 10)
                .await
                .unwrap_or_default();
            let running_uuids: std::collections::HashSet<String> =
                parse_vbox_vm_lines(&running_text)
                    .into_iter()
                    .map(|(_, id)| id)
                    .filter(|id| !id.is_empty())
                    .collect();
            let running_names: std::collections::HashSet<String> =
                parse_vbox_vm_lines(&running_text)
                    .into_iter()
                    .map(|(name, _)| name)
                    .collect();

            for (name, id) in parse_vbox_vm_lines(&text) {
                let is_running = (!id.is_empty() && running_uuids.contains(&id))
                    || running_names.contains(&name);
                let state = if is_running { "running" } else { "off" };
                all_vms.push(json!({
                    "name": name,
                    "uuid": id,
                    "provider": "virtualbox",
                    "state": state,
                }));
                if let Some(lim) = limit {
                    if all_vms.len() >= lim as usize {
                        break;
                    }
                }
            }
            break;
        }
    }

    // Also include Hyper-V VMs if under limit
    if limit.map(|l| all_vms.len() < l as usize).unwrap_or(true) {
        let hv_res = hyperv_list().await;
        if let Some(arr) = hv_res.get("vms").and_then(|v| v.as_array()) {
            for v in arr {
                all_vms.push(v.clone());
                if let Some(lim) = limit {
                    if all_vms.len() >= lim as usize {
                        break;
                    }
                }
            }
        }
    }

    if vbox_found || !all_vms.is_empty() {
        return json!({"tool": "vm_list", "status": "ok", "count": all_vms.len(), "vms": all_vms});
    }

    down("vm_list", "No hypervisor found (VirtualBox or Hyper-V)")
}

pub async fn vm_info(vm: &str) -> Value {
    let name = vm.trim();
    if name.is_empty() || name.chars().count() > 256 {
        return json!({"tool": "vm_info", "status": "error", "reason": "vm must be 1..256 chars"});
    }
    for cand in vboxmanage_candidates() {
        match run_capture(&cand, &["showvminfo", name, "--machinereadable"], 15).await {
            Ok(text) => {
                return json!({"tool": "vm_info", "status": "ok", "vm": name, "raw_lines": text.lines().count(), "info": text.chars().take(4000).collect::<String>()});
            }
            Err(_) => continue,
        }
    }
    down("vm_info", "VBoxManage not runnable; cannot info VM")
}

pub async fn snapshot_list(vm: &str) -> Value {
    let name = vm.trim();
    if name.is_empty() || name.chars().count() > 256 {
        return json!({"tool": "snapshot_list", "status": "error", "reason": "vm must be 1..256 chars"});
    }
    for cand in vboxmanage_candidates() {
        match run_capture(&cand, &["snapshot", name, "list", "--machinereadable"], 15).await {
            Ok(text) => {
                let mut snapshots = Vec::new();
                let mut current_name = String::new();
                let mut current_uuid = String::new();
                let mut current_desc = String::new();

                for line in text.lines() {
                    let line = line.trim();
                    if let Some(pos) = line.find('=') {
                        let key = line[..pos].trim();
                        let val = line[pos + 1..].trim().trim_matches('"');
                        if key.starts_with("SnapshotName") && !key.starts_with("CurrentSnapshot") {
                            if !current_name.is_empty() {
                                snapshots.push(json!({
                                    "name": current_name,
                                    "uuid": current_uuid,
                                    "description": current_desc,
                                }));
                                current_uuid.clear();
                                current_desc.clear();
                            }
                            current_name = val.to_string();
                        } else if key.starts_with("SnapshotUUID")
                            && !key.starts_with("CurrentSnapshot")
                        {
                            current_uuid = val.to_string();
                        } else if key.starts_with("SnapshotDescription") {
                            current_desc = val.to_string();
                        }
                    }
                }
                if !current_name.is_empty() {
                    snapshots.push(json!({
                        "name": current_name,
                        "uuid": current_uuid,
                        "description": current_desc,
                    }));
                }

                return json!({
                    "tool": "snapshot_list",
                    "status": "ok",
                    "vm": name,
                    "count": snapshots.len(),
                    "snapshots": snapshots,
                    "raw": text.chars().take(4000).collect::<String>()
                });
            }
            Err(_) => continue,
        }
    }
    down(
        "snapshot_list",
        "VBoxManage not runnable; cannot list snapshots",
    )
}

pub async fn network_list() -> Value {
    for cand in vboxmanage_candidates() {
        match run_capture(&cand, &["list", "hostonlyifs"], 15).await {
            Ok(text) => {
                return json!({"tool": "network_list", "status": "ok", "raw": text.chars().take(4000).collect::<String>()});
            }
            Err(_) => continue,
        }
    }
    down(
        "network_list",
        "VBoxManage not runnable; cannot list host-only networks",
    )
}

pub async fn host_info() -> Value {
    for cand in vboxmanage_candidates() {
        let version = run_capture(&cand, &["--version"], 8)
            .await
            .unwrap_or_else(|_| "unknown".to_string());
        let ostypes = run_capture(&cand, &["list", "ostypes"], 10)
            .await
            .unwrap_or_default();
        if version != "unknown" {
            let count = ostypes.lines().filter(|l| l.starts_with("ID:")).count();
            return json!({"tool": "host_info", "status": "ok", "vbox_version": version.trim(), "ostype_count": count});
        }
    }
    down("host_info", "VBoxManage not runnable")
}

pub async fn vm_create(vm: &str, ostype: &str, memory_mb: u32, confirm: bool) -> Value {
    if let Some(g) = gate("vm_create", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return json!({"tool": "vm_create", "status": "error", "reason": "vm must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    if !valid_token(ostype, 32) {
        return json!({"tool": "vm_create", "status": "error", "reason": "ostype must be 1..32 chars [A-Za-z0-9_.-] e.g. Ubuntu_64"});
    }
    if !(512..=65536).contains(&memory_mb) {
        return json!({"tool": "vm_create", "status": "error", "reason": "memory_mb must be 512..65536"});
    }
    let name = vm.trim();
    let mem = memory_mb.to_string();
    match run_vbox(
        &[
            "createvm",
            "--name",
            name,
            "--ostype",
            ostype.trim(),
            "--register",
        ],
        60,
    )
    .await
    {
        Ok(out) => match run_vbox(&["modifyvm", name, "--memory", &mem, "--cpus", "2"], 60).await {
            Ok(modify) => {
                json!({"tool": "vm_create", "status": "ok", "vm": name, "ostype": ostype.trim(), "memory_mb": memory_mb, "create": out.chars().take(1000).collect::<String>(), "modify": modify.chars().take(1000).collect::<String>()})
            }
            Err(e) => {
                json!({"tool": "vm_create", "status": "error", "reason": format!("modifyvm failed: {e}"), "vm": name})
            }
        },
        Err(e) => json!({"tool": "vm_create", "status": "error", "reason": e, "vm": name}),
    }
}

pub async fn vm_start(vm: &str, confirm: bool) -> Value {
    if let Some(g) = gate("vm_start", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return json!({"tool": "vm_start", "status": "error", "reason": "vm must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    match run_vbox(&["startvm", vm.trim(), "--type", "headless"], 60).await {
        Ok(out) => {
            json!({"tool": "vm_start", "status": "ok", "vm": vm.trim(), "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "vm_start", "status": "error", "reason": e, "vm": vm.trim()}),
    }
}

pub async fn vm_stop(vm: &str, force: bool, confirm: bool) -> Value {
    if let Some(g) = gate("vm_stop", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return json!({"tool": "vm_stop", "status": "error", "reason": "vm must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    let action = if force { "poweroff" } else { "acpipowerbutton" };
    match run_vbox(&["controlvm", vm.trim(), action], 60).await {
        Ok(out) => {
            json!({"tool": "vm_stop", "status": "ok", "vm": vm.trim(), "action": action, "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "vm_stop", "status": "error", "reason": e, "vm": vm.trim()}),
    }
}

pub async fn vm_delete(vm: &str, confirm: bool) -> Value {
    if let Some(g) = gate("vm_delete", confirm) {
        return g;
    }
    if !valid_name(vm, 64) {
        return json!({"tool": "vm_delete", "status": "error", "reason": "vm must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    match run_vbox(&["unregistervm", vm.trim(), "--delete"], 60).await {
        Ok(out) => {
            json!({"tool": "vm_delete", "status": "ok", "vm": vm.trim(), "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "vm_delete", "status": "error", "reason": e, "vm": vm.trim()}),
    }
}

pub async fn snapshot_create(vm: &str, snap: &str, confirm: bool) -> Value {
    if let Some(g) = gate("snapshot_create", confirm) {
        return g;
    }
    if !valid_name(vm, 64) || !valid_name(snap, 64) {
        return json!({"tool": "snapshot_create", "status": "error", "reason": "vm and snap must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    match run_vbox(&["snapshot", vm.trim(), "take", snap.trim()], 60).await {
        Ok(out) => {
            json!({"tool": "snapshot_create", "status": "ok", "vm": vm.trim(), "snap": snap.trim(), "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "snapshot_create", "status": "error", "reason": e}),
    }
}

pub async fn snapshot_restore(vm: &str, snap: &str, confirm: bool) -> Value {
    if let Some(g) = gate("snapshot_restore", confirm) {
        return g;
    }
    if !valid_name(vm, 64) || !valid_name(snap, 64) {
        return json!({"tool": "snapshot_restore", "status": "error", "reason": "vm and snap must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    match run_vbox(&["snapshot", vm.trim(), "restore", snap.trim()], 60).await {
        Ok(out) => {
            json!({"tool": "snapshot_restore", "status": "ok", "vm": vm.trim(), "snap": snap.trim(), "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "snapshot_restore", "status": "error", "reason": e}),
    }
}

pub async fn snapshot_delete(vm: &str, snap: &str, confirm: bool) -> Value {
    if let Some(g) = gate("snapshot_delete", confirm) {
        return g;
    }
    if !valid_name(vm, 64) || !valid_name(snap, 64) {
        return json!({"tool": "snapshot_delete", "status": "error", "reason": "vm and snap must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    match run_vbox(&["snapshot", vm.trim(), "delete", snap.trim()], 60).await {
        Ok(out) => {
            json!({"tool": "snapshot_delete", "status": "ok", "vm": vm.trim(), "snap": snap.trim(), "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "snapshot_delete", "status": "error", "reason": e}),
    }
}

pub async fn network_create(ip: &str, netmask: &str, confirm: bool) -> Value {
    if let Some(g) = gate("network_create", confirm) {
        return g;
    }
    if !valid_ipv4(ip) || !valid_ipv4(netmask) {
        return json!({"tool": "network_create", "status": "error", "reason": "ip and netmask must be IPv4 dotted-quad"});
    }
    let created = match run_vbox(&["hostonlyif", "create"], 60).await {
        Ok(out) => out,
        Err(e) => return json!({"tool": "network_create", "status": "error", "reason": e}),
    };
    let iface = created
        .lines()
        .find_map(|l| {
            let t = l.trim();
            if t.starts_with('\'') && t.contains("was successfully created") {
                Some(
                    t.trim_matches('\'')
                        .split("' was")
                        .next()
                        .unwrap_or("")
                        .to_string(),
                )
            } else if t.contains("VirtualBox Host-Only") {
                Some(t.trim_matches(|c| c == '\'' || c == '"').to_string())
            } else {
                None
            }
        })
        .unwrap_or_default();
    if iface.is_empty() {
        return json!({"tool": "network_create", "status": "error", "reason": "created but could not parse interface name", "raw": created.chars().take(1000).collect::<String>()});
    }
    match run_vbox(
        &[
            "hostonlyif",
            "ipconfig",
            iface.trim(),
            "--ip",
            ip.trim(),
            "--netmask",
            netmask.trim(),
        ],
        60,
    )
    .await
    {
        Ok(out) => {
            json!({"tool": "network_create", "status": "ok", "iface": iface.trim(), "ip": ip.trim(), "netmask": netmask.trim(), "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => {
            json!({"tool": "network_create", "status": "error", "reason": e, "iface": iface.trim()})
        }
    }
}

pub async fn network_remove(net: &str, confirm: bool) -> Value {
    if let Some(g) = gate("network_remove", confirm) {
        return g;
    }
    if !valid_name(net, 64) {
        return json!({"tool": "network_remove", "status": "error", "reason": "net must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    match run_vbox(&["hostonlyif", "remove", net.trim()], 60).await {
        Ok(out) => {
            json!({"tool": "network_remove", "status": "ok", "net": net.trim(), "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "network_remove", "status": "error", "reason": e}),
    }
}

pub async fn disk_list() -> Value {
    match run_vbox(&["list", "hdds"], 15).await {
        Ok(out) => {
            json!({"tool": "disk_list", "status": "ok", "raw": out.chars().take(4000).collect::<String>()})
        }
        Err(e) => down("disk_list", &e),
    }
}

pub async fn disk_create(path: &str, size_gb: u32, confirm: bool) -> Value {
    if let Some(g) = gate("disk_create", confirm) {
        return g;
    }
    let p = path.trim();
    if p.is_empty() || p.chars().count() > 260 || !p.to_ascii_lowercase().ends_with(".vdi") {
        return json!({"tool": "disk_create", "status": "error", "reason": "path must be 1..260 chars ending in .vdi"});
    }
    if !(1..=2000).contains(&size_gb) {
        return json!({"tool": "disk_create", "status": "error", "reason": "size_gb must be 1..2000"});
    }
    if let Some(parent) = std::path::Path::new(p).parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return json!({"tool": "disk_create", "status": "error", "reason": "parent directory does not exist"});
        }
    }
    let size_mb = (size_gb as u64) * 1024;
    let size_str = size_mb.to_string();
    match run_vbox(
        &["createmedium", "disk", "--filename", p, "--size", &size_str],
        120,
    )
    .await
    {
        Ok(out) => {
            json!({"tool": "disk_create", "status": "ok", "path": p, "size_gb": size_gb, "output": out.chars().take(1000).collect::<String>()})
        }
        Err(e) => json!({"tool": "disk_create", "status": "error", "reason": e}),
    }
}

pub async fn vm_shot(vm: &str, out: &str) -> Value {
    if !valid_name(vm, 64) {
        return json!({"tool": "vm_shot", "status": "error", "reason": "vm must be 1..64 chars [A-Za-z0-9 _-.()]"});
    }
    let o = out.trim();
    if o.is_empty() || o.chars().count() > 260 || !o.to_ascii_lowercase().ends_with(".png") {
        return json!({"tool": "vm_shot", "status": "error", "reason": "out must be 1..260 chars ending in .png"});
    }
    if let Some(parent) = std::path::Path::new(o).parent() {
        if !parent.as_os_str().is_empty() && std::fs::create_dir_all(parent).is_err() {
            return json!({"tool": "vm_shot", "status": "error", "reason": "cannot create output dir"});
        }
    }
    match run_vbox(&["controlvm", vm.trim(), "screenshotpng", o], 30).await {
        Ok(raw) => match std::fs::read(o) {
            Ok(bytes) => {
                if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
                    return json!({"tool": "vm_shot", "status": "error", "reason": "output is not a valid PNG (VM running?)"});
                }
                let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
                let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
                json!({"tool": "vm_shot", "status": "ok", "vm": vm.trim(), "path": o, "bytes": bytes.len(), "width": w, "height": h, "output": raw.chars().take(500).collect::<String>()})
            }
            Err(e) => {
                json!({"tool": "vm_shot", "status": "error", "reason": format!("screenshot taken but cannot read file: {e}")})
            }
        },
        Err(e) => {
            json!({"tool": "vm_shot", "status": "error", "reason": e, "hint": "VM must be running for screenshotpng"})
        }
    }
}

pub async fn sandbox_run(lang: &str, code: &str) -> Value {
    let l = lang.trim().to_ascii_lowercase();
    if l != "python" && l != "pwsh" && l != "powershell" {
        return json!({"tool": "sandbox_run", "status": "error", "reason": "lang must be python|pwsh (Tier-1)"});
    }
    if code.trim().is_empty() || code.chars().count() > 8000 {
        return json!({"tool": "sandbox_run", "status": "error", "reason": "code must be 1..8000 chars"});
    }
    let dir = std::env::temp_dir().join("vmcraft-sandbox");
    if std::fs::create_dir_all(&dir).is_err() {
        return json!({"tool": "sandbox_run", "status": "error", "reason": "cannot create temp dir"});
    }
    let (prog, args, fname): (&str, Vec<&str>, &str) = if l == "python" {
        ("python", vec![], "run.py")
    } else {
        (
            "powershell.exe",
            vec!["-NoProfile", "-NonInteractive"],
            "run.ps1",
        )
    };
    let fpath = dir.join(fname);
    if std::fs::write(&fpath, code).is_err() {
        return json!({"tool": "sandbox_run", "status": "error", "reason": "cannot write temp file"});
    }
    let fstr = fpath.to_string_lossy().to_string();
    let fut = async {
        let out = if l == "python" {
            let mut last_err = String::from("no python interpreter found");
            let mut found = None;
            for cand in ["python", "py", "python3"] {
                let mut cmd = tokio::process::Command::new(cand);
                cmd.arg(&fstr);
                cmd.kill_on_drop(true);
                match cmd.output().await {
                    Ok(o) => {
                        found = Some(o);
                        break;
                    }
                    Err(e) => {
                        last_err = format!("spawn {cand}: {e}");
                    }
                }
            }
            match found {
                Some(o) => o,
                None => return Err(last_err),
            }
        } else {
            let mut cmd = tokio::process::Command::new(prog);
            for a in args {
                cmd.arg(a);
            }
            cmd.arg("-File");
            cmd.arg(&fstr);
            cmd.kill_on_drop(true);
            cmd.output()
                .await
                .map_err(|e| format!("spawn {prog}: {e}"))?
        };
        let stdout = String::from_utf8_lossy(&out.stdout)
            .chars()
            .take(4000)
            .collect::<String>();
        let stderr = String::from_utf8_lossy(&out.stderr)
            .chars()
            .take(2000)
            .collect::<String>();
        Ok::<Value, String>(
            json!({"tool": "sandbox_run", "status": if out.status.success() { "ok" } else { "error" }, "exit": out.status.code().unwrap_or(-1), "stdout": stdout, "stderr": stderr}),
        )
    };
    match with_timeout_secs("sandbox", 30, fut).await {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => json!({"tool": "sandbox_run", "status": "error", "reason": e}),
        Err(e) => json!({"tool": "sandbox_run", "status": "error", "reason": e.to_string()}),
    }
}

#[allow(dead_code)]
fn _use_duration() {
    let _ = Duration::from_secs(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vm_name_rejects_injection() {
        assert!(!valid_name("a; rm -rf /", 64));
        assert!(!valid_name("a&b", 64));
        assert!(!valid_name("", 64));
        assert!(valid_name("win11-automated", 64));
        assert!(valid_name("ubu 2404 (test)", 64));
    }

    #[test]
    fn ipv4_validation() {
        assert!(valid_ipv4("192.168.56.1"));
        assert!(!valid_ipv4("999.1.1.1"));
        assert!(!valid_ipv4("abc"));
    }

    #[tokio::test]
    async fn mutate_gate_refuses_without_confirm() {
        let v = vm_start("some-vm", false).await;
        let reason = v.get("reason").and_then(|r| r.as_str()).unwrap_or("");
        if !mutate_allowed() {
            assert!(reason.contains("--yes"));
        } else {
            assert!(v.get("tool").is_some());
        }
    }

    fn sv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn guest_ip_parses_value_line() {
        assert_eq!(
            parse_guest_ip("Value: 10.0.2.15\n"),
            Some("10.0.2.15".to_string())
        );
        assert_eq!(parse_guest_ip("No value set!\n"), None);
        assert_eq!(parse_guest_ip("Value: not-an-ip"), None);
    }

    #[test]
    fn natpf_rule_binds_loopback_and_rejects_bad_input() {
        assert_eq!(
            natpf_rule("ssh", "tcp", 2222, 22).ok(),
            Some("ssh,tcp,127.0.0.1,2222,,22".to_string())
        );
        assert!(natpf_rule("ssh", "icmp", 2222, 22).is_err());
        assert!(natpf_rule("ssh", "tcp", 80, 22).is_err());
        assert!(natpf_rule("a,b", "tcp", 2222, 22).is_err());
        assert!(natpf_rule("ssh", "tcp", 2222, 0).is_err());
    }

    #[test]
    fn portforward_args_use_controlvm_when_running_and_modifyvm_when_off() {
        let rule = "ssh,tcp,127.0.0.1,2222,,22";
        assert_eq!(
            portforward_args("v", true, "add", rule),
            sv(&["controlvm", "v", "natpf1", rule])
        );
        assert_eq!(
            portforward_args("v", false, "add", rule),
            sv(&["modifyvm", "v", "--natpf1", rule])
        );
        assert_eq!(
            portforward_args("v", true, "remove", "ssh"),
            sv(&["controlvm", "v", "natpf1", "delete", "ssh"])
        );
        assert_eq!(
            portforward_args("v", false, "remove", "ssh"),
            sv(&["modifyvm", "v", "--natpf1", "delete", "ssh"])
        );
    }

    #[test]
    fn clone_args_full_and_linked() {
        assert_eq!(
            clone_args("src", "dst", None, false).ok(),
            Some(sv(&[
                "clonevm",
                "src",
                "--name",
                "dst",
                "--register",
                "--mode",
                "machine"
            ]))
        );
        assert_eq!(
            clone_args("src", "dst", Some("clean"), true).ok(),
            Some(sv(&[
                "clonevm",
                "src",
                "--name",
                "dst",
                "--register",
                "--mode",
                "machine",
                "--snapshot",
                "clean",
                "--options",
                "link"
            ]))
        );
        assert!(clone_args("src", "dst", None, true).is_err());
        assert!(clone_args("src", "src", None, false).is_err());
        assert!(clone_args("src", "a;b", None, false).is_err());
    }

    #[test]
    fn vm_state_and_cfg_dir_parse_machine_readable_info() {
        let info = "name=\"w\"\nVMState=\"running\"\nCfgFile=\"C:\\\\VMs\\\\w\\\\w.vbox\"\n";
        assert!(parse_vm_running(info));
        assert!(!parse_vm_running("VMState=\"poweroff\"\n"));
        assert_eq!(parse_cfg_dir(info), Some("C:\\VMs\\w".to_string()));
        assert_eq!(parse_cfg_dir("name=\"w\"\n"), None);
    }

    #[test]
    fn spawn_failure_is_distinguished_from_real_vbox_errors() {
        assert!(is_spawn_failure("spawn VBoxManage: program not found"));
        assert!(is_spawn_failure(
            "spawn C:\\x\\VBoxManage.exe: access denied"
        ));
        assert!(!is_spawn_failure("exit 1: VERR_ALREADY_EXISTS"));
        assert!(!is_spawn_failure(""));
    }

    #[test]
    fn configure_steps_for_win11_guest() {
        let steps =
            configure_steps("w", Some(4), true, true, Some((r"C:\VMs\w", 80))).unwrap_or_default();
        assert_eq!(
            steps[0],
            sv(&[
                "modifyvm",
                "w",
                "--cpus",
                "4",
                "--firmware",
                "efi",
                "--tpm-type",
                "2.0"
            ])
        );
        assert_eq!(steps[1][0], "createmedium");
        assert!(steps[1].contains(&"81920".to_string()));
        assert_eq!(steps[2][0], "storagectl");
        assert_eq!(steps[3][0], "storageattach");
        assert_eq!(steps.len(), 4);
    }

    #[test]
    fn configure_rejects_out_of_range_and_empty() {
        assert!(configure_steps("w", Some(0), false, false, None).is_err());
        assert!(configure_steps("w", Some(65), false, false, None).is_err());
        assert!(configure_steps("w", None, false, false, Some((r"C:\VMs\w", 0))).is_err());
        assert!(configure_steps("w", None, false, false, Some((r"C:\VMs\w", 5000))).is_err());
        assert!(configure_steps("w", None, false, false, None).is_err());
    }

    #[test]
    fn hyperv_snapshot_scripts_quote_names_and_reject_bad_input() {
        assert_eq!(
            hyperv_snapshot_script("create", "v", "s").ok(),
            Some("Checkpoint-VM -Name 'v' -SnapshotName 's'".to_string())
        );
        assert_eq!(
            hyperv_snapshot_script("restore", "v", "s").ok(),
            Some("Restore-VMSnapshot -VMName 'v' -Name 's' -Confirm:$false".to_string())
        );
        assert_eq!(
            hyperv_snapshot_script("delete", "v", "s").ok(),
            Some("Remove-VMSnapshot -VMName 'v' -Name 's' -Confirm:$false".to_string())
        );
        assert!(hyperv_snapshot_script("list", "v", "")
            .unwrap_or_default()
            .starts_with("Get-VMSnapshot -VMName 'v'"));
        assert!(hyperv_snapshot_script("explode", "v", "s").is_err());
        assert!(hyperv_snapshot_script("create", "v'; x", "s").is_err());
    }

    #[test]
    fn hyperv_guest_exec_script_quotes_and_rejects_bad_input() {
        let s = hyperv_guest_exec_script(
            "win11-lab",
            "lab\\admin",
            "p'ass",
            "cmd.exe",
            &["/c".to_string(), "echo o'k".to_string()],
        )
        .unwrap_or_default();
        assert!(s.contains("-VMName 'win11-lab'"));
        assert!(s.contains("PSCredential('lab\\admin'"));
        assert!(s.contains("'p''ass'"));
        assert!(s.contains("& 'cmd.exe' '/c' 'echo o''k'"));

        assert!(hyperv_guest_exec_script("bad;vm", "u", "p", "cmd.exe", &[]).is_err());
        assert!(hyperv_guest_exec_script("win11-lab", "", "p", "cmd.exe", &[]).is_err());
        assert!(hyperv_guest_exec_script("win11-lab", "u", "p", "", &[]).is_err());
        assert!(hyperv_guest_exec_script("win11-lab", "u", "p\nline", "cmd.exe", &[]).is_err());
        assert!(hyperv_guest_exec_script(
            "win11-lab",
            "u",
            "p",
            "cmd.exe",
            &["bad\narg".to_string()],
        )
        .is_err());
    }

    #[tokio::test]
    async fn hyperv_guest_exec_refuses_without_confirm() {
        if mutate_allowed() {
            return;
        }
        let v = hyperv_guest_exec("win11-lab", "u", "p", "whoami", &[], 30, false).await;
        let reason = v.get("reason").and_then(|r| r.as_str()).unwrap_or("");
        assert!(reason.contains("--yes"), "ungated hyperv_guest_exec: {v}");
    }

    #[tokio::test]
    async fn new_mutating_verbs_refuse_without_confirm() {
        if mutate_allowed() {
            return;
        }
        let results = vec![
            vm_clone("a", "b", None, false, false).await,
            vm_portforward("a", "add", "ssh", "tcp", 2222, 22, false).await,
            vm_configure("a", Some(2), false, false, None, false).await,
            hyperv_snapshot_create("a", "s", false).await,
            hyperv_snapshot_restore("a", "s", false).await,
            hyperv_snapshot_delete("a", "s", false).await,
        ];
        for v in results {
            let reason = v.get("reason").and_then(|r| r.as_str()).unwrap_or("");
            assert!(reason.contains("--yes"), "ungated verb: {v}");
        }
    }

    #[tokio::test]
    async fn snapshot_gate_refuses_without_confirm() {
        let v = snapshot_create("vm", "snap", false).await;
        if !mutate_allowed() {
            assert!(v
                .get("reason")
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .contains("--yes"));
        }
    }
}
