//! MCP JSON-RPC stdio server, tool catalog, and dispatcher extracted from `main.rs`.

use serde_json::{json, Value};
use vmcraft_core::{commands_catalog, describe_command, dispatch, parse_command, Command};

pub(crate) fn tools_list() -> Value {
    json!({"tools": [
        {"name": "vmcraft.commands", "description": "Command bus catalog for automation"},
        {"name": "vmcraft.describe", "description": "Describe command parameters and semantics"},
        {"name": "vmcraft.run", "description": "Execute command bus instruction"},
        {"name": "vmcraft.status", "description": "Daemon status + hypervisor presence"},
        {"name": "vmcraft_vm_list", "description": "List VirtualBox and Hyper-V VMs (read-only)"},
        {"name": "vmcraft_vm_info", "description": "VM info (read-only)"},
        {"name": "vmcraft_vm_create", "description": "Create+register VM (needs --yes / allow)"},
        {"name": "vmcraft_vm_start", "description": "Start VM headless (needs --yes / allow)"},
        {"name": "vmcraft_vm_stop", "description": "Stop VM poweroff|acpi (needs --yes / allow)"},
        {"name": "vmcraft_vm_delete", "description": "Unregister+delete VM (needs --yes / allow)"},
        {"name": "vmcraft_snapshot_list", "description": "Snapshot list (read-only)"},
        {"name": "vmcraft_snapshot_create", "description": "Take snapshot (needs --yes / allow)"},
        {"name": "vmcraft_snapshot_restore", "description": "Restore snapshot (needs --yes / allow)"},
        {"name": "vmcraft_snapshot_delete", "description": "Delete snapshot (needs --yes / allow)"},
        {"name": "vmcraft_network_list", "description": "Host-only networks (read-only)"},
        {"name": "vmcraft_network_create", "description": "Create hostonlyif + ipconfig (needs --yes / allow)"},
        {"name": "vmcraft_network_remove", "description": "Remove hostonlyif (needs --yes / allow)"},
        {"name": "vmcraft_disk_list", "description": "List virtual disks (read-only)"},
        {"name": "vmcraft_disk_create", "description": "Create .vdi (needs --yes / allow)"},
        {"name": "vmcraft_vm_shot", "description": "Screenshot running VM to PNG (read-only, VM must run)"},
        {"name": "vmcraft.vm_clone", "description": "Clone a VirtualBox VM (full or linked from snapshot; needs --yes / allow)"},
        {"name": "vmcraft.vm_ip", "description": "Query guest IPv4 address via VirtualBox Guest Additions or Hyper-V KVP (read-only)"},
        {"name": "vmcraft.vm_portforward", "description": "Add or delete a VirtualBox NAT port-forwarding rule (needs --yes / allow)"},
        {"name": "vmcraft.vm_configure", "description": "Configure VM vCPUs, EFI, TPM 2.0, or grow primary disk (needs --yes / allow)"},
        {"name": "vmcraft_host_info", "description": "Host info (read-only)"},
        {"name": "vmcraft_sandbox_run", "description": "Ephemeral code run, 30s timeout"},
        {"name": "vmcraft.hyperv_list", "description": "List Hyper-V VMs (read-only)"},
        {"name": "vmcraft.hyperv_start", "description": "Start Hyper-V VM (needs --yes / allow)"},
        {"name": "vmcraft.hyperv_stop", "description": "Stop Hyper-V VM (needs --yes / allow)"},
        {"name": "vmcraft.hyperv_snapshot_list", "description": "List Hyper-V VM checkpoints (read-only)"},
        {"name": "vmcraft.hyperv_snapshot_create", "description": "Create Hyper-V VM checkpoint (needs --yes / allow)"},
        {"name": "vmcraft.hyperv_snapshot_restore", "description": "Restore Hyper-V VM checkpoint (needs --yes / allow)"},
        {"name": "vmcraft.hyperv_snapshot_delete", "description": "Delete Hyper-V VM checkpoint (needs --yes / allow)"},
        {"name": "vmcraft.hyperv_guest_exec", "description": "Execute command inside running Hyper-V guest via PowerShell Direct (needs --yes / allow)"},
        {"name": "vmcraft.airgap_set", "description": "Set airgap network/clipboard block on VM"},
        {"name": "vmcraft.guest_exec", "description": "Execute binary inside isolated guest via Guest Additions"},
        {"name": "vmcraft.guest_copyto", "description": "Copy file from host into guest filesystem"},
        {"name": "vmcraft.guest_copyfrom", "description": "Extract file from guest back to host"},
        {"name": "vmcraft.pipeline_detonate", "description": "Clean-room keygen/untrusted detonation, in-guest disassembly, clean extraction, and auto-nuke"},
        {"name": "vmcraft.pipeline_naked_install", "description": "Automated clean-room consumer install test for repo"},
        {"name": "vmcraft.iso_catalog", "description": "List curated Linux, UEFI Shell, and external-Fido Windows ISO entries (read-only)"},
        {"name": "vmcraft.iso_list", "description": "Scan local ISO library directory (~/.vmcraft/isos) (read-only)"},
        {"name": "vmcraft.iso_verify", "description": "Stream SHA-256 verify a local ISO image (read-only)"},
        {"name": "vmcraft.iso_fetch", "description": "Resolve URL or download Linux/UEFI/Fido-Windows ISO (needs --yes / allow for download)"},
        {"name": "vmcraft.iso_attach", "description": "Attach local ISO to a VirtualBox VM optical drive (needs --yes / allow)"},
        {"name": "vmcraft.qemu_probe", "description": "Probe QEMU binaries and Linux /dev/kvm availability (read-only)"},
        {"name": "vmcraft.qemu_list", "description": "List QEMU .qcow2 images and running PIDs in ~/.vmcraft/qemu (read-only)"},
        {"name": "vmcraft.qemu_disk_create", "description": "Create sparse .qcow2 disk via qemu-img (needs --yes / allow)"},
        {"name": "vmcraft.qemu_start", "description": "Launch headless QEMU/KVM VM (needs --yes / allow)"},
        {"name": "vmcraft.qemu_stop", "description": "Stop running QEMU VM by pidfile (needs --yes / allow)"},
        {"name": "vmcraft_skill_read", "description": "Read a bundled vmcraft agent skill (SKILL.md) by name or URI (read-only)"}
    ]})
}

fn b(args: &Value, k: &str) -> bool {
    args.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}

pub(crate) async fn call_tool(name: &str, args: &Value) -> Value {
    let s = |k: &str| {
        args.get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let u = |k: &str| {
        args.get(k)
            .and_then(serde_json::Value::as_u64)
            .map(|v| v as u32)
    };
    match name {
        "vmcraft.status" | "vmcraft_status" => dispatch(Command::Status).await,
        "vmcraft_vm_list" | "vmcraft.vm_list" | "vm_management"
            if args
                .get("operation")
                .and_then(|v| v.as_str())
                .unwrap_or("list")
                == "list" =>
        {
            dispatch(Command::VmList { limit: u("limit") }).await
        }
        "vmcraft_vm_info" | "vmcraft.vm_info" => dispatch(Command::VmInfo { vm: s("vm") }).await,
        "vmcraft_vm_create" | "vmcraft.vm_create" => {
            dispatch(Command::VmCreate {
                vm: s("vm"),
                ostype: if s("ostype").is_empty() {
                    "Ubuntu_64".to_string()
                } else {
                    s("ostype")
                },
                memory_mb: u("memory_mb").unwrap_or(4096),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_vm_start" | "vmcraft.vm_start" => {
            dispatch(Command::VmStart {
                vm: s("vm"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_vm_stop" | "vmcraft.vm_stop" => {
            dispatch(Command::VmStop {
                vm: s("vm"),
                force: b(args, "force"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_vm_delete" | "vmcraft.vm_delete" => {
            dispatch(Command::VmDelete {
                vm: s("vm"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_snapshot_list" | "vmcraft.snapshot_list" | "snapshot_management"
            if args.get("snap").is_none() =>
        {
            dispatch(Command::SnapshotList { vm: s("vm") }).await
        }
        "vmcraft_snapshot_create" | "vmcraft.snapshot_create" | "snapshot_management" => {
            dispatch(Command::SnapshotCreate {
                vm: s("vm"),
                snap: s("snap"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_snapshot_restore" | "vmcraft.snapshot_restore" => {
            dispatch(Command::SnapshotRestore {
                vm: s("vm"),
                snap: s("snap"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_snapshot_delete" | "vmcraft.snapshot_delete" => {
            dispatch(Command::SnapshotDelete {
                vm: s("vm"),
                snap: s("snap"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_network_list" | "vmcraft.network_list" | "network_management"
            if args.get("ip").is_none() && args.get("net").is_none() =>
        {
            dispatch(Command::NetworkList).await
        }
        "vmcraft_network_create" | "vmcraft.network_create" => {
            dispatch(Command::NetworkCreate {
                ip: s("ip"),
                netmask: if s("netmask").is_empty() {
                    "255.255.255.0".to_string()
                } else {
                    s("netmask")
                },
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_network_remove" | "vmcraft.network_remove" => {
            dispatch(Command::NetworkRemove {
                net: s("net"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_disk_list" | "vmcraft.disk_list" => dispatch(Command::DiskList).await,
        "vmcraft_disk_create" | "vmcraft.disk_create" => {
            dispatch(Command::DiskCreate {
                path: s("path"),
                size_gb: u("size_gb").unwrap_or(20),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_vm_shot" | "vmcraft.vm_shot" => {
            dispatch(Command::VmShot {
                vm: s("vm"),
                out: s("out"),
            })
            .await
        }
        "vmcraft.vm_clone" | "vmcraft_vm_clone" => {
            dispatch(Command::VmClone {
                vm: s("vm"),
                new_name: s("new_name"),
                snapshot: args
                    .get("snapshot")
                    .and_then(|v| v.as_str())
                    .filter(|v| !v.is_empty())
                    .map(String::from),
                linked: b(args, "linked"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.vm_ip" | "vmcraft_vm_ip" => dispatch(Command::VmIp { vm: s("vm") }).await,
        "vmcraft.vm_portforward" | "vmcraft_vm_portforward" => {
            let action = s("action");
            let proto = s("proto");
            dispatch(Command::VmPortforward {
                vm: s("vm"),
                action: if action.is_empty() {
                    "add".to_string()
                } else {
                    action
                },
                name: s("name"),
                proto: if proto.is_empty() {
                    "tcp".to_string()
                } else {
                    proto
                },
                host_port: u("host_port").unwrap_or(0) as u16,
                guest_port: u("guest_port").unwrap_or(0) as u16,
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.vm_configure" | "vmcraft_vm_configure" => {
            dispatch(Command::VmConfigure {
                vm: s("vm"),
                cpus: u("cpus"),
                efi: b(args, "efi"),
                tpm2: b(args, "tpm2"),
                disk_gb: u("disk_gb"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft_host_info" | "vmcraft.host_info" | "system_management" => {
            dispatch(Command::HostInfo).await
        }
        "vmcraft_sandbox_run" | "vmcraft.sandbox_run" | "sandbox_management" => {
            dispatch(Command::SandboxRun {
                lang: s("lang"),
                code: s("code"),
            })
            .await
        }
        "vmcraft.commands" => commands_catalog(),
        "vmcraft_skill_read" | "vmcraft.skill_read" => {
            let name = s("name");
            let query = if name.is_empty() { s("uri") } else { name };
            let target = if query.is_empty() {
                "vmcraft-workflow".to_string()
            } else {
                query
            };
            match vmcraft_core::skills::find_by_name(&target) {
                Some(sk) => json!({
                    "tool": "vmcraft_skill_read",
                    "status": "ok",
                    "name": sk.name,
                    "uri": sk.uri,
                    "description": sk.description,
                    "markdown": sk.markdown,
                }),
                None => json!({
                    "tool": "vmcraft_skill_read",
                    "status": "error",
                    "reason": format!("unknown skill: {target}"),
                }),
            }
        }
        "vmcraft.describe" => {
            let cmd_name = s("cmd");
            match describe_command(&cmd_name) {
                Some(d) => d,
                None => {
                    json!({"status": "error", "reason": format!("command not found: {cmd_name}")})
                }
            }
        }
        "vmcraft.run" => {
            let cmd_name = s("cmd");
            let params = args.get("params").cloned().unwrap_or(json!({}));
            match parse_command(&cmd_name, &params) {
                Ok(c) => dispatch(c).await,
                Err(e) => json!({"status": "error", "reason": e}),
            }
        }
        "vmcraft.hyperv_list" | "vmcraft_hyperv_list" => dispatch(Command::HypervList).await,
        "vmcraft.hyperv_start" | "vmcraft_hyperv_start" => {
            dispatch(Command::HypervStart {
                vm: s("vm"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.hyperv_stop" | "vmcraft_hyperv_stop" => {
            dispatch(Command::HypervStop {
                vm: s("vm"),
                force: b(args, "force"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.hyperv_snapshot_list" | "vmcraft_hyperv_snapshot_list" => {
            dispatch(Command::HypervSnapshotList { vm: s("vm") }).await
        }
        "vmcraft.hyperv_snapshot_create" | "vmcraft_hyperv_snapshot_create" => {
            dispatch(Command::HypervSnapshotCreate {
                vm: s("vm"),
                snap: s("snap"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.hyperv_snapshot_restore" | "vmcraft_hyperv_snapshot_restore" => {
            dispatch(Command::HypervSnapshotRestore {
                vm: s("vm"),
                snap: s("snap"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.hyperv_snapshot_delete" | "vmcraft_hyperv_snapshot_delete" => {
            dispatch(Command::HypervSnapshotDelete {
                vm: s("vm"),
                snap: s("snap"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.hyperv_guest_exec" | "vmcraft_hyperv_guest_exec" => {
            let cmd_args: Vec<String> = args
                .get("args")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let timeout_secs = args
                .get("timeout_secs")
                .or_else(|| args.get("timeout"))
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(60);
            dispatch(Command::HypervGuestExec {
                vm: s("vm"),
                user: s("user"),
                pass: s("pass"),
                exe: s("exe"),
                args: cmd_args,
                timeout_secs,
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "hyperv_management" => {
            let op = args
                .get("operation")
                .and_then(|v| v.as_str())
                .unwrap_or("list");
            match op {
                "list" => dispatch(Command::HypervList).await,
                "start" => {
                    dispatch(Command::HypervStart {
                        vm: s("vm"),
                        confirm: b(args, "confirm") || b(args, "yes"),
                    })
                    .await
                }
                "stop" => {
                    dispatch(Command::HypervStop {
                        vm: s("vm"),
                        force: b(args, "force"),
                        confirm: b(args, "confirm") || b(args, "yes"),
                    })
                    .await
                }
                _ => {
                    json!({"status": "error", "reason": format!("unknown hyperv operation: {op}")})
                }
            }
        }
        "vmcraft.airgap_set" | "airgap_set" => {
            dispatch(Command::AirgapSet {
                vm: s("vm"),
                disconnect: args
                    .get("disconnect")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
            })
            .await
        }
        "vmcraft.guest_exec" | "guest_exec" => {
            let cmd_args = args
                .get("args")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            dispatch(Command::GuestExec {
                vm: s("vm"),
                user: s("user"),
                pass: s("pass"),
                exe: s("exe"),
                args: cmd_args,
                timeout_secs: args.get("timeout_secs").and_then(|v| v.as_u64()),
            })
            .await
        }
        "vmcraft.guest_copyto" | "guest_copyto" => {
            dispatch(Command::GuestCopyTo {
                vm: s("vm"),
                user: s("user"),
                pass: s("pass"),
                host_src: s("host_src"),
                guest_dest: s("guest_dest"),
            })
            .await
        }
        "vmcraft.guest_copyfrom" | "guest_copyfrom" => {
            dispatch(Command::GuestCopyFrom {
                vm: s("vm"),
                user: s("user"),
                pass: s("pass"),
                guest_src: s("guest_src"),
                host_dest: s("host_dest"),
            })
            .await
        }
        "vmcraft.pipeline_detonate" | "pipeline_detonate" => {
            let disasm_args = args
                .get("disassembler_args")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            dispatch(Command::PipelineDetonate {
                vm: s("vm"),
                user: s("user"),
                pass: s("pass"),
                keygen: if s("keygen").is_empty() {
                    None
                } else {
                    Some(s("keygen"))
                },
                target_binary: s("target_binary"),
                disassembler_exe: if s("disassembler_exe").is_empty() {
                    "ida64.exe".to_string()
                } else {
                    s("disassembler_exe")
                },
                disassembler_args: disasm_args,
                guest_output: s("guest_output"),
                host_output: s("host_output"),
                screenshot: if s("screenshot").is_empty() {
                    None
                } else {
                    Some(s("screenshot"))
                },
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.pipeline_naked_install" | "pipeline_naked_install" => {
            dispatch(Command::PipelineNakedInstall {
                repo: s("repo"),
                baseline_vm: if s("baseline_vm").is_empty() {
                    None
                } else {
                    Some(s("baseline_vm"))
                },
                user: s("user"),
                pass: s("pass"),
                snapshot: if s("snapshot").is_empty() {
                    None
                } else {
                    Some(s("snapshot"))
                },
                command: if s("command").is_empty() {
                    None
                } else {
                    Some(s("command"))
                },
                linux: b(args, "linux"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.firecracker_probe" | "firecracker_probe" => {
            dispatch(Command::FirecrackerProbe).await
        }
        "vmcraft.firecracker_list" | "firecracker_list" => dispatch(Command::FirecrackerList).await,
        "vmcraft.firecracker_spawn" | "firecracker_spawn" => {
            dispatch(Command::FirecrackerSpawn {
                vm_id: s("vm_id"),
                vcpu_count: args
                    .get("vcpu")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as u32)
                    .unwrap_or(1),
                mem_size_mib: args
                    .get("mem_size_mib")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as u32)
                    .unwrap_or(256),
                kernel_path: s("kernel_path"),
                rootfs_path: s("rootfs_path"),
                boot_args: if s("boot_args").is_empty() {
                    None
                } else {
                    Some(s("boot_args"))
                },
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.firecracker_kill" | "firecracker_kill" => {
            dispatch(Command::FirecrackerKill {
                vm_id: s("vm_id"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.iso_catalog" | "iso_catalog" => {
            let category = s("category");
            dispatch(Command::IsoCatalog {
                category: if category.is_empty() {
                    None
                } else {
                    Some(category)
                },
            })
            .await
        }
        "vmcraft.iso_list" | "iso_list" => {
            let dir = s("dir");
            dispatch(Command::IsoList {
                dir: if dir.is_empty() { None } else { Some(dir) },
            })
            .await
        }
        "vmcraft.iso_verify" | "iso_verify" => {
            let expected = s("expected_sha256");
            dispatch(Command::IsoVerify {
                path: s("path"),
                expected_sha256: if expected.is_empty() {
                    None
                } else {
                    Some(expected)
                },
            })
            .await
        }
        "vmcraft.iso_fetch" | "iso_fetch" => {
            let opt = |k: &str| {
                let v = s(k);
                if v.is_empty() {
                    None
                } else {
                    Some(v)
                }
            };
            dispatch(Command::IsoFetch {
                id: opt("id"),
                url: opt("url"),
                dest_dir: opt("dest_dir"),
                fido_script: opt("fido_script"),
                win_version: opt("win_version"),
                lang: opt("lang"),
                arch: opt("arch"),
                url_only: b(args, "url_only"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.iso_attach" | "iso_attach" => {
            dispatch(Command::IsoAttach {
                vm: s("vm"),
                iso_path: s("iso_path"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.qemu_probe" | "qemu_probe" => dispatch(Command::QemuProbe).await,
        "vmcraft.qemu_list" | "qemu_list" => dispatch(Command::QemuList).await,
        "vmcraft.qemu_disk_create" | "qemu_disk_create" => {
            dispatch(Command::QemuDiskCreate {
                name: s("name"),
                size_gb: u("size_gb").unwrap_or(20),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.qemu_start" | "qemu_start" => {
            let opt = |k: &str| {
                let v = s(k);
                if v.trim().is_empty() {
                    None
                } else {
                    Some(v)
                }
            };
            dispatch(Command::QemuStart {
                name: s("name"),
                disk_path: opt("disk_path"),
                iso_path: opt("iso_path"),
                memory_mb: u("memory_mb").unwrap_or(2048),
                cpus: u("cpus").unwrap_or(2),
                ssh_port: u("ssh_port").and_then(|v| u16::try_from(v).ok()),
                enable_kvm: args
                    .get("enable_kvm")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        "vmcraft.qemu_stop" | "qemu_stop" => {
            dispatch(Command::QemuStop {
                name: s("name"),
                confirm: b(args, "confirm") || b(args, "yes"),
            })
            .await
        }
        _ => {
            json!({"content": [{"type": "text", "text": format!("unknown tool: {name}")}], "isError": true})
        }
    }
}

/// Newest MCP revision this server speaks.
pub(crate) const PROTOCOL_VERSION: &str = "2026-07-28";
/// Revisions this server can answer in. On `initialize` the client's requested version is
/// echoed when listed, else [`PROTOCOL_VERSION`] (MCP version negotiation, as in devcraft).
/// Claude Code rejected a fixed 2026-07-28 reply ("protocol version is not supported"), BUG-098.
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[
    PROTOCOL_VERSION,
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

pub(crate) fn negotiate_protocol(params: Option<&serde_json::Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(serde_json::Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

pub(crate) async fn run_mcp_stdio() -> Result<(), String> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let stdin = tokio::io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut stdout = tokio::io::stdout();
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .await
            .map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let resp = json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": format!("parse error: {e}")}});
                let out = serde_json::to_string(&resp).unwrap_or_else(|_| "{}".to_string());
                stdout
                    .write_all(out.as_bytes())
                    .await
                    .map_err(|e| e.to_string())?;
                stdout.write_all(b"\n").await.map_err(|e| e.to_string())?;
                stdout.flush().await.map_err(|e| e.to_string())?;
                continue;
            }
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req
            .get("method")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let resp = match method.as_str() {
            "initialize" => {
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocolVersion": negotiate_protocol(req.get("params")),
                        "capabilities": {
                            "tools": {},
                            "resources": {}
                        },
                        "serverInfo": {"name": "vmcraft-mcp", "version": env!("CARGO_PKG_VERSION")}
                    }
                })
            }
            "resources/list" => {
                json!({"jsonrpc": "2.0", "id": id, "result": vmcraft_core::skills::mcp_resources_list()})
            }
            "resources/read" => {
                let uri = req
                    .get("params")
                    .and_then(|p| p.get("uri"))
                    .and_then(|u| u.as_str())
                    .unwrap_or("");
                match vmcraft_core::skills::mcp_resources_read(uri) {
                    Ok(res) => json!({"jsonrpc": "2.0", "id": id, "result": res}),
                    Err((code, msg)) => {
                        json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": msg}})
                    }
                }
            }
            "tools/list" => json!({"jsonrpc": "2.0", "id": id, "result": tools_list()}),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(json!({}));
                let tool = params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let result = call_tool(&tool, &args).await;
                json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": result.to_string()}]}})
            }
            _ => {
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}})
            }
        };
        let out = serde_json::to_string(&resp).unwrap_or_else(|_| "{}".to_string());
        stdout
            .write_all(out.as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        stdout.write_all(b"\n").await.map_err(|e| e.to_string())?;
        stdout.flush().await.map_err(|e| e.to_string())?;
    }
    Ok(())
}
