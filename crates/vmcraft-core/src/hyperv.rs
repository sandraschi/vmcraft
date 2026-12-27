//! Windows Hyper-V lifecycle, checkpoints, and PowerShell Direct guest exec extracted from `vm.rs`.

use crate::vm::{down, gate, run_capture, valid_name, NAME_RULE};
use serde_json::{json, Value};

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
