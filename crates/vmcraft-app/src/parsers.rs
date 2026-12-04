//! Data view-models and human-readable parsers for VBoxManage / sandbox / command bus outputs.

#[derive(Clone, Debug)]
pub struct VmItem {
    pub name: String,
    pub uuid: String,
    pub provider: String,
    pub state: String,
}

#[derive(Clone, Debug)]
pub struct SnapshotItem {
    pub name: String,
    pub uuid: String,
    pub description: String,
}

#[derive(Clone, Debug)]
pub struct NetworkItem {
    pub name: String,
    pub ip: String,
    pub mask: String,
    pub status: String,
}

#[derive(Clone, Debug)]
pub struct DiskItem {
    pub uuid: String,
    pub state: String,
    pub format: String,
    pub capacity: String,
    pub location: String,
}

#[derive(Clone, Debug)]
pub struct FirecrackerInstance {
    pub pid: String,
    pub binary: String,
}

/// Parse `VM Info` JSON response into human-readable `(label, value)` pairs.
pub fn parse_vm_info_fields(val: &serde_json::Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(reason) = val.get("reason").and_then(|v| v.as_str()) {
        out.push(("Error".to_string(), reason.to_string()));
        return out;
    }
    let Some(raw) = val.get("info").and_then(|v| v.as_str()) else {
        if let Some(vm) = val.get("vm").and_then(|v| v.as_str()) {
            out.push(("VM".to_string(), vm.to_string()));
        }
        return out;
    };

    let mut kv: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim().trim_matches('"').to_string();
            let val_str = v.trim().trim_matches('"').to_string();
            kv.insert(key, val_str);
        }
    }

    let mappings: &[(&str, &str, &str)] = &[
        ("name", "Name", ""),
        ("ostype", "OS Type", ""),
        ("VMState", "State", ""),
        ("cpus", "CPUs", ""),
        ("memory", "Memory", " MB"),
        ("vram", "VRAM", " MB"),
        ("graphicscontroller", "Graphics", ""),
        ("nic1", "Network (NIC 1)", ""),
        ("vrde", "VRDE Remote", ""),
        ("vrdeports", "VRDE Port", ""),
        ("CurrentSnapshotName", "Current Snapshot", ""),
        ("UUID", "UUID", ""),
        ("CfgFile", "Config File", ""),
    ];

    for (key, label, suffix) in mappings {
        if let Some(v) = kv.get(*key) {
            if !v.is_empty() && v != "none" {
                out.push(((*label).to_string(), format!("{v}{suffix}")));
            }
        }
    }
    out
}

/// Filter registered ArtCraft command bus entries for the Command Palette.
pub fn filter_palette_commands(query: &str) -> Vec<(String, String, String)> {
    let q = query.trim().to_lowercase();
    let catalog = vmcraft_core::commands_catalog();
    let Some(arr) = catalog.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            let id = item.get("id").and_then(|v| v.as_str())?.to_string();
            let label = item
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let desc = item
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if q.is_empty()
                || id.to_lowercase().contains(&q)
                || label.to_lowercase().contains(&q)
                || desc.to_lowercase().contains(&q)
            {
                Some((id, label, desc))
            } else {
                None
            }
        })
        .collect()
}

pub fn parse_kv_blocks(raw: &str) -> Vec<std::collections::HashMap<String, String>> {
    let mut blocks = Vec::new();
    let mut cur = std::collections::HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !cur.is_empty() {
                blocks.push(cur);
                cur = std::collections::HashMap::new();
            }
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            cur.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    if !cur.is_empty() {
        blocks.push(cur);
    }
    blocks
}

pub fn parse_network_blocks(raw: &str) -> Vec<NetworkItem> {
    parse_kv_blocks(raw)
        .into_iter()
        .filter_map(|m| {
            let name = m.get("Name")?.clone();
            Some(NetworkItem {
                name,
                ip: m.get("IPAddress").cloned().unwrap_or_default(),
                mask: m.get("NetworkMask").cloned().unwrap_or_default(),
                status: m.get("Status").cloned().unwrap_or_default(),
            })
        })
        .collect()
}

pub fn parse_disk_blocks(raw: &str) -> Vec<DiskItem> {
    parse_kv_blocks(raw)
        .into_iter()
        .filter_map(|m| {
            let uuid = m.get("UUID")?.clone();
            Some(DiskItem {
                uuid,
                state: m.get("State").cloned().unwrap_or_default(),
                format: m.get("Storage format").cloned().unwrap_or_default(),
                capacity: m.get("Capacity").cloned().unwrap_or_default(),
                location: m.get("Location").cloned().unwrap_or_default(),
            })
        })
        .collect()
}

pub fn format_sandbox_output(val: &serde_json::Value) -> String {
    let status = val
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    if let Some(reason) = val.get("reason").and_then(|v| v.as_str()) {
        return format!("Status: {status}\nError: {reason}");
    }
    let exit = val.get("exit").and_then(|v| v.as_i64()).unwrap_or(-1);
    let stdout = val.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
    let stderr = val.get("stderr").and_then(|v| v.as_str()).unwrap_or("");
    let mut out = format!("Status: {status} (exit {exit})");
    if !stdout.trim().is_empty() {
        out.push_str("\n\n--- stdout ---\n");
        out.push_str(stdout.trim_end());
    }
    if !stderr.trim().is_empty() {
        out.push_str("\n\n--- stderr ---\n");
        out.push_str(stderr.trim_end());
    }
    out
}

pub fn format_action_summary(title: &str, val: &serde_json::Value) -> String {
    let status = val
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    if let Some(reason) = val.get("reason").and_then(|v| v.as_str()) {
        return format!("{title}: {status} - {reason}");
    }
    if let Some(path) = val.get("path").and_then(|v| v.as_str()) {
        return format!("{title}: {status} ({path})");
    }
    format!("{title}: {status}")
}
