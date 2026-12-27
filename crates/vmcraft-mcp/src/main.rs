//! vmcraft-mcp: CLI-first binary + MCP 2026-07-28 stdio server.
//! stdout = pure JSON-RPC. Logs on stderr only.

use clap::{Parser, Subcommand};
use serde_json::{json, Value};
use vmcraft_core::{commands_catalog, describe_command, dispatch, parse_command, Command};

#[derive(Parser, Debug)]
#[command(name = "vmcraft-mcp", version)]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Top>,
}

#[derive(Subcommand, Debug)]
enum Top {
    Status,
    Commands {
        #[arg(long)]
        json: bool,
    },
    Describe {
        cmd: String,
    },
    Run {
        #[arg(long)]
        cmd: String,
        #[arg(long)]
        params: Option<String>,
    },
    Batch {
        #[arg(long)]
        script: String,
    },
    Vm {
        #[command(subcommand)]
        op: VmOp,
    },
    Snapshot {
        #[command(subcommand)]
        op: SnapOp,
    },
    Network {
        #[command(subcommand)]
        op: NetOp,
    },
    Disk {
        #[command(subcommand)]
        op: DiskOp,
    },
    Shot {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        out: String,
    },
    Host {
        #[command(subcommand)]
        op: HostOp,
    },
    Sandbox {
        #[command(subcommand)]
        op: SandboxOp,
    },
    Hyperv {
        #[command(subcommand)]
        op: HypervOp,
    },
    Pipeline {
        #[command(subcommand)]
        op: PipelineOp,
    },
    Airgap {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value_t = true)]
        disconnect: bool,
    },
    Guest {
        #[command(subcommand)]
        op: GuestOp,
    },
    Firecracker {
        #[command(subcommand)]
        op: FirecrackerOp,
    },
    Iso {
        #[command(subcommand)]
        op: IsoOp,
    },
    Skills {
        #[command(subcommand)]
        op: SkillsOp,
    },
    Tools,
    Mcp,
}

#[derive(Subcommand, Debug)]
enum SkillsOp {
    List,
    Show {
        #[arg(long, default_value = "vmcraft-workflow")]
        name: String,
    },
    Export {
        #[arg(long)]
        dest: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
enum VmOp {
    List {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        limit: Option<u32>,
    },
    Info {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        json: bool,
    },
    Create {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value = "Ubuntu_64")]
        ostype: String,
        #[arg(long, default_value_t = 4096)]
        memory_mb: u32,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Start {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Stop {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value_t = false)]
        force: bool,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Delete {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Clone {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        new_name: String,
        #[arg(long)]
        snapshot: Option<String>,
        #[arg(long, default_value_t = false)]
        linked: bool,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Ip {
        #[arg(long)]
        vm: String,
    },
    Portforward {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value = "add")]
        action: String,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "tcp")]
        proto: String,
        #[arg(long, default_value_t = 0)]
        host_port: u16,
        #[arg(long, default_value_t = 0)]
        guest_port: u16,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Configure {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        cpus: Option<u32>,
        #[arg(long, default_value_t = false)]
        efi: bool,
        #[arg(long, default_value_t = false)]
        tpm2: bool,
        #[arg(long)]
        disk_gb: Option<u32>,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum SnapOp {
    List {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        json: bool,
    },
    Create {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        snap: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Restore {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        snap: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Delete {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        snap: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum NetOp {
    List {
        #[arg(long)]
        json: bool,
    },
    Create {
        #[arg(long, default_value = "192.168.56.1")]
        ip: String,
        #[arg(long, default_value = "255.255.255.0")]
        netmask: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Remove {
        #[arg(long)]
        net: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum DiskOp {
    List,
    Create {
        #[arg(long)]
        path: String,
        #[arg(long, default_value_t = 20)]
        size_gb: u32,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum HostOp {
    Info {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Debug)]
enum SandboxOp {
    Run {
        #[arg(long, default_value = "python")]
        lang: String,
        #[arg(long)]
        code: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Debug)]
enum HypervOp {
    List {
        #[arg(long)]
        json: bool,
    },
    Start {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Stop {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value_t = false)]
        force: bool,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Snapshot {
        #[command(subcommand)]
        op: HypervSnapOp,
    },
    Exec {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        user: String,
        #[arg(long, default_value = "")]
        pass: String,
        #[arg(long)]
        exe: String,
        #[arg(long)]
        args: Vec<String>,
        #[arg(long, default_value_t = 60)]
        timeout: u64,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum HypervSnapOp {
    List {
        #[arg(long)]
        vm: String,
    },
    Create {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        snap: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Restore {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        snap: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Delete {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        snap: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum PipelineOp {
    Detonate {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value = "")]
        user: String,
        #[arg(long, default_value = "")]
        pass: String,
        #[arg(long)]
        keygen: Option<String>,
        #[arg(long)]
        target: String,
        #[arg(long, default_value = "ida64.exe")]
        disassembler: String,
        #[arg(long, default_value = "C:\\detonate\\out.asm")]
        guest_output: String,
        #[arg(long, default_value = "out.asm")]
        host_output: String,
        #[arg(long)]
        screenshot: Option<String>,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    NakedTest {
        #[arg(long)]
        repo: String,
        #[arg(long)]
        baseline: Option<String>,
        #[arg(long, default_value = "")]
        user: String,
        #[arg(long, default_value = "")]
        pass: String,
        #[arg(long)]
        snapshot: Option<String>,
        #[arg(long)]
        command: Option<String>,
        #[arg(long, default_value_t = false)]
        linux: bool,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum GuestOp {
    Exec {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value = "")]
        user: String,
        #[arg(long, default_value = "")]
        pass: String,
        #[arg(long)]
        exe: String,
        #[arg(long)]
        args: Vec<String>,
        #[arg(long)]
        timeout: Option<u64>,
    },
    Copyto {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value = "")]
        user: String,
        #[arg(long, default_value = "")]
        pass: String,
        #[arg(long)]
        host_src: String,
        #[arg(long)]
        guest_dest: String,
    },
    Copyfrom {
        #[arg(long)]
        vm: String,
        #[arg(long, default_value = "")]
        user: String,
        #[arg(long, default_value = "")]
        pass: String,
        #[arg(long)]
        guest_src: String,
        #[arg(long)]
        host_dest: String,
    },
}

#[derive(Subcommand, Debug)]
enum FirecrackerOp {
    Probe,
    List,
    Spawn {
        #[arg(long, default_value = "microvm-1")]
        id: String,
        #[arg(long, default_value_t = 1)]
        vcpu: u32,
        #[arg(long, default_value_t = 256)]
        mem: u32,
        #[arg(long, default_value = "/vmlinux")]
        kernel: String,
        #[arg(long, default_value = "/rootfs.ext4")]
        rootfs: String,
        #[arg(long)]
        boot_args: Option<String>,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Kill {
        #[arg(long)]
        id: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
enum IsoOp {
    /// List curated Linux, UEFI Shell, and external-Fido Windows ISO entries
    Catalog {
        #[arg(long)]
        category: Option<String>,
    },
    /// Scan local ISO library directory (~/.vmcraft/isos or VMCRAFT_ISO_DIR)
    List {
        #[arg(long)]
        dir: Option<String>,
    },
    /// Stream-compute SHA-256 of a local ISO and verify against expected digest or .sha256 sidecar
    Verify {
        #[arg(long)]
        path: String,
        #[arg(long)]
        expected: Option<String>,
    },
    /// Resolve or download a Linux/UEFI ISO (or Windows ISO via external Fido.ps1)
    Fetch {
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        url: Option<String>,
        #[arg(long)]
        dest_dir: Option<String>,
        #[arg(long)]
        fido_script: Option<String>,
        #[arg(long)]
        win_version: Option<String>,
        #[arg(long)]
        lang: Option<String>,
        #[arg(long)]
        arch: Option<String>,
        #[arg(long, default_value_t = false)]
        url_only: bool,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    /// Attach a local ISO file to a VirtualBox VM optical drive
    Attach {
        #[arg(long)]
        vm: String,
        #[arg(long)]
        iso: String,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

fn print_json(v: &Value) {
    println!(
        "{}",
        serde_json::to_string(v).unwrap_or_else(|_| "{\"status\":\"error\"}".to_string())
    );
}

fn tools_list() -> Value {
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
        {"name": "vmcraft_skill_read", "description": "Read a bundled vmcraft agent skill (SKILL.md) by name or URI (read-only)"}
    ]})
}

fn b(args: &Value, k: &str) -> bool {
    args.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}

async fn call_tool(name: &str, args: &Value) -> Value {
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
        _ => {
            json!({"content": [{"type": "text", "text": format!("unknown tool: {name}")}], "isError": true})
        }
    }
}

/// Newest MCP revision this server speaks.
const PROTOCOL_VERSION: &str = "2026-07-28";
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

fn negotiate_protocol(params: Option<&serde_json::Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(serde_json::Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

async fn run_mcp_stdio() -> Result<(), String> {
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

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        None | Some(Top::Status) => print_json(&dispatch(Command::Status).await),
        Some(Top::Commands { .. }) => print_json(&commands_catalog()),
        Some(Top::Describe { cmd }) => match describe_command(&cmd) {
            Some(d) => print_json(&d),
            None => print_json(
                &json!({"status": "error", "reason": format!("command not found: {cmd}")}),
            ),
        },
        Some(Top::Run { cmd, params }) => {
            let (cmd_id, params_val) = if let Some(p_str) = params {
                let p_val: Value = serde_json::from_str(&p_str).unwrap_or(json!({}));
                (cmd, p_val)
            } else if let Some(pos) = cmd.find('=') {
                let id = cmd[..pos].to_string();
                let p_val: Value = serde_json::from_str(&cmd[pos + 1..]).unwrap_or(json!({}));
                (id, p_val)
            } else {
                (cmd, json!({}))
            };
            match parse_command(&cmd_id, &params_val) {
                Ok(c) => print_json(&dispatch(c).await),
                Err(e) => print_json(&json!({"status": "error", "reason": e})),
            }
        }
        Some(Top::Batch { script }) => match std::fs::read_to_string(&script) {
            Ok(content) => {
                let mut results = Vec::new();
                if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&content) {
                    for item in items {
                        if let Some(cmd_id) = item.get("cmd").and_then(|v| v.as_str()) {
                            let params = item.get("params").cloned().unwrap_or(json!({}));
                            match parse_command(cmd_id, &params) {
                                Ok(c) => results.push(dispatch(c).await),
                                Err(e) => results
                                    .push(json!({"status": "error", "cmd": cmd_id, "reason": e})),
                            }
                        }
                    }
                } else {
                    for line in content.lines() {
                        let line = line.trim();
                        if line.is_empty() || line.starts_with('#') {
                            continue;
                        }
                        if let Ok(item) = serde_json::from_str::<Value>(line) {
                            if let Some(cmd_id) = item.get("cmd").and_then(|v| v.as_str()) {
                                let params = item.get("params").cloned().unwrap_or(json!({}));
                                match parse_command(cmd_id, &params) {
                                    Ok(c) => results.push(dispatch(c).await),
                                    Err(e) => results.push(
                                        json!({"status": "error", "cmd": cmd_id, "reason": e}),
                                    ),
                                }
                            }
                        }
                    }
                }
                print_json(
                    &json!({"status": "ok", "script": script, "count": results.len(), "results": results}),
                );
            }
            Err(e) => print_json(
                &json!({"status": "error", "reason": format!("cannot read script: {e}")}),
            ),
        },
        Some(Top::Hyperv { op }) => match op {
            HypervOp::List { .. } => print_json(&dispatch(Command::HypervList).await),
            HypervOp::Start { vm, yes } => {
                print_json(&dispatch(Command::HypervStart { vm, confirm: yes }).await)
            }
            HypervOp::Stop { vm, force, yes } => print_json(
                &dispatch(Command::HypervStop {
                    vm,
                    force,
                    confirm: yes,
                })
                .await,
            ),
            HypervOp::Snapshot { op } => match op {
                HypervSnapOp::List { vm } => {
                    print_json(&dispatch(Command::HypervSnapshotList { vm }).await)
                }
                HypervSnapOp::Create { vm, snap, yes } => print_json(
                    &dispatch(Command::HypervSnapshotCreate {
                        vm,
                        snap,
                        confirm: yes,
                    })
                    .await,
                ),
                HypervSnapOp::Restore { vm, snap, yes } => print_json(
                    &dispatch(Command::HypervSnapshotRestore {
                        vm,
                        snap,
                        confirm: yes,
                    })
                    .await,
                ),
                HypervSnapOp::Delete { vm, snap, yes } => print_json(
                    &dispatch(Command::HypervSnapshotDelete {
                        vm,
                        snap,
                        confirm: yes,
                    })
                    .await,
                ),
            },
            HypervOp::Exec {
                vm,
                user,
                pass,
                exe,
                args,
                timeout,
                yes,
            } => print_json(
                &dispatch(Command::HypervGuestExec {
                    vm,
                    user,
                    pass,
                    exe,
                    args,
                    timeout_secs: timeout,
                    confirm: yes,
                })
                .await,
            ),
        },
        Some(Top::Pipeline { op }) => match op {
            PipelineOp::Detonate {
                vm,
                user,
                pass,
                keygen,
                target,
                disassembler,
                guest_output,
                host_output,
                screenshot,
                yes,
            } => print_json(
                &dispatch(Command::PipelineDetonate {
                    vm,
                    user,
                    pass,
                    keygen,
                    target_binary: target,
                    disassembler_exe: disassembler,
                    disassembler_args: vec![],
                    guest_output,
                    host_output,
                    screenshot,
                    confirm: yes,
                })
                .await,
            ),
            PipelineOp::NakedTest {
                repo,
                baseline,
                user,
                pass,
                snapshot,
                command,
                linux,
                yes,
            } => print_json(
                &dispatch(Command::PipelineNakedInstall {
                    repo,
                    baseline_vm: baseline,
                    user,
                    pass,
                    snapshot,
                    command,
                    linux,
                    confirm: yes,
                })
                .await,
            ),
        },
        Some(Top::Airgap { vm, disconnect }) => {
            print_json(&dispatch(Command::AirgapSet { vm, disconnect }).await)
        }
        Some(Top::Guest { op }) => match op {
            GuestOp::Exec {
                vm,
                user,
                pass,
                exe,
                args,
                timeout,
            } => print_json(
                &dispatch(Command::GuestExec {
                    vm,
                    user,
                    pass,
                    exe,
                    args,
                    timeout_secs: timeout,
                })
                .await,
            ),
            GuestOp::Copyto {
                vm,
                user,
                pass,
                host_src,
                guest_dest,
            } => print_json(
                &dispatch(Command::GuestCopyTo {
                    vm,
                    user,
                    pass,
                    host_src,
                    guest_dest,
                })
                .await,
            ),
            GuestOp::Copyfrom {
                vm,
                user,
                pass,
                guest_src,
                host_dest,
            } => print_json(
                &dispatch(Command::GuestCopyFrom {
                    vm,
                    user,
                    pass,
                    guest_src,
                    host_dest,
                })
                .await,
            ),
        },
        Some(Top::Firecracker { op }) => match op {
            FirecrackerOp::Probe => print_json(&dispatch(Command::FirecrackerProbe).await),
            FirecrackerOp::List => print_json(&dispatch(Command::FirecrackerList).await),
            FirecrackerOp::Spawn {
                id,
                vcpu,
                mem,
                kernel,
                rootfs,
                boot_args,
                yes,
            } => print_json(
                &dispatch(Command::FirecrackerSpawn {
                    vm_id: id,
                    vcpu_count: vcpu,
                    mem_size_mib: mem,
                    kernel_path: kernel,
                    rootfs_path: rootfs,
                    boot_args,
                    confirm: yes,
                })
                .await,
            ),
            FirecrackerOp::Kill { id, yes } => print_json(
                &dispatch(Command::FirecrackerKill {
                    vm_id: id,
                    confirm: yes,
                })
                .await,
            ),
        },
        Some(Top::Iso { op }) => match op {
            IsoOp::Catalog { category } => {
                print_json(&dispatch(Command::IsoCatalog { category }).await)
            }
            IsoOp::List { dir } => print_json(&dispatch(Command::IsoList { dir }).await),
            IsoOp::Verify { path, expected } => print_json(
                &dispatch(Command::IsoVerify {
                    path,
                    expected_sha256: expected,
                })
                .await,
            ),
            IsoOp::Fetch {
                id,
                url,
                dest_dir,
                fido_script,
                win_version,
                lang,
                arch,
                url_only,
                yes,
            } => print_json(
                &dispatch(Command::IsoFetch {
                    id,
                    url,
                    dest_dir,
                    fido_script,
                    win_version,
                    lang,
                    arch,
                    url_only,
                    confirm: yes,
                })
                .await,
            ),
            IsoOp::Attach { vm, iso, yes } => print_json(
                &dispatch(Command::IsoAttach {
                    vm,
                    iso_path: iso,
                    confirm: yes,
                })
                .await,
            ),
        },
        Some(Top::Vm { op }) => match op {
            VmOp::List { limit, .. } => print_json(&dispatch(Command::VmList { limit }).await),
            VmOp::Info { vm, .. } => print_json(&dispatch(Command::VmInfo { vm }).await),
            VmOp::Create {
                vm,
                ostype,
                memory_mb,
                yes,
            } => print_json(
                &dispatch(Command::VmCreate {
                    vm,
                    ostype,
                    memory_mb,
                    confirm: yes,
                })
                .await,
            ),
            VmOp::Start { vm, yes } => {
                print_json(&dispatch(Command::VmStart { vm, confirm: yes }).await)
            }
            VmOp::Stop { vm, force, yes } => print_json(
                &dispatch(Command::VmStop {
                    vm,
                    force,
                    confirm: yes,
                })
                .await,
            ),
            VmOp::Delete { vm, yes } => {
                print_json(&dispatch(Command::VmDelete { vm, confirm: yes }).await)
            }
            VmOp::Clone {
                vm,
                new_name,
                snapshot,
                linked,
                yes,
            } => print_json(
                &dispatch(Command::VmClone {
                    vm,
                    new_name,
                    snapshot,
                    linked,
                    confirm: yes,
                })
                .await,
            ),
            VmOp::Ip { vm } => print_json(&dispatch(Command::VmIp { vm }).await),
            VmOp::Portforward {
                vm,
                action,
                name,
                proto,
                host_port,
                guest_port,
                yes,
            } => print_json(
                &dispatch(Command::VmPortforward {
                    vm,
                    action,
                    name,
                    proto,
                    host_port,
                    guest_port,
                    confirm: yes,
                })
                .await,
            ),
            VmOp::Configure {
                vm,
                cpus,
                efi,
                tpm2,
                disk_gb,
                yes,
            } => print_json(
                &dispatch(Command::VmConfigure {
                    vm,
                    cpus,
                    efi,
                    tpm2,
                    disk_gb,
                    confirm: yes,
                })
                .await,
            ),
        },
        Some(Top::Snapshot { op }) => match op {
            SnapOp::List { vm, .. } => print_json(&dispatch(Command::SnapshotList { vm }).await),
            SnapOp::Create { vm, snap, yes } => print_json(
                &dispatch(Command::SnapshotCreate {
                    vm,
                    snap,
                    confirm: yes,
                })
                .await,
            ),
            SnapOp::Restore { vm, snap, yes } => print_json(
                &dispatch(Command::SnapshotRestore {
                    vm,
                    snap,
                    confirm: yes,
                })
                .await,
            ),
            SnapOp::Delete { vm, snap, yes } => print_json(
                &dispatch(Command::SnapshotDelete {
                    vm,
                    snap,
                    confirm: yes,
                })
                .await,
            ),
        },
        Some(Top::Network { op }) => match op {
            NetOp::List { .. } => print_json(&dispatch(Command::NetworkList).await),
            NetOp::Create { ip, netmask, yes } => print_json(
                &dispatch(Command::NetworkCreate {
                    ip,
                    netmask,
                    confirm: yes,
                })
                .await,
            ),
            NetOp::Remove { net, yes } => {
                print_json(&dispatch(Command::NetworkRemove { net, confirm: yes }).await)
            }
        },
        Some(Top::Disk { op }) => match op {
            DiskOp::List => print_json(&dispatch(Command::DiskList).await),
            DiskOp::Create { path, size_gb, yes } => print_json(
                &dispatch(Command::DiskCreate {
                    path,
                    size_gb,
                    confirm: yes,
                })
                .await,
            ),
        },
        Some(Top::Shot { vm, out }) => print_json(&dispatch(Command::VmShot { vm, out }).await),
        Some(Top::Host { op }) => match op {
            HostOp::Info { .. } => print_json(&dispatch(Command::HostInfo).await),
        },
        Some(Top::Sandbox { op }) => match op {
            SandboxOp::Run { lang, code, .. } => {
                print_json(&dispatch(Command::SandboxRun { lang, code }).await)
            }
        },
        Some(Top::Tools) => print_json(&tools_list()),
        Some(Top::Skills { op }) => match op {
            SkillsOp::List => {
                let items: Vec<Value> = vmcraft_core::skills::list_skills()
                    .iter()
                    .map(|s| {
                        json!({
                            "name": s.name,
                            "uri": s.uri,
                            "description": s.description,
                            "bytes": s.markdown.len(),
                        })
                    })
                    .collect();
                print_json(&json!({"status": "ok", "skills": items}));
            }
            SkillsOp::Show { name } => match vmcraft_core::skills::find_by_name(&name) {
                Some(s) => println!("{}", s.markdown),
                None => print_json(
                    &json!({"status": "error", "reason": format!("unknown skill: {name}")}),
                ),
            },
            SkillsOp::Export { dest } => {
                let dir = dest.map(std::path::PathBuf::from).unwrap_or_else(|| {
                    let home = std::env::var("USERPROFILE")
                        .or_else(|_| std::env::var("HOME"))
                        .unwrap_or_else(|_| ".".to_string());
                    std::path::PathBuf::from(home)
                        .join(".claude")
                        .join("skills")
                });
                match vmcraft_core::skills::export_skills(&dir) {
                    Ok(paths) => {
                        let out: Vec<String> =
                            paths.iter().map(|p| p.display().to_string()).collect();
                        print_json(&json!({"status": "ok", "exported": out}));
                    }
                    Err(e) => print_json(&json!({"status": "error", "reason": e})),
                }
            }
        },
        Some(Top::Mcp) => {
            if let Err(e) = run_mcp_stdio().await {
                eprintln!("mcp stdio error: {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn catalog_lists_tools() {
        let t = tools_list();
        let arr = t
            .get("tools")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        assert!(arr >= 19);
    }

    #[tokio::test]
    async fn unknown_tool_becomes_error_content() {
        let v = call_tool("nope", &json!({})).await;
        assert_eq!(v.get("isError"), Some(&json!(true)));
    }

    #[tokio::test]
    async fn legacy_portmanteau_alias_routes() {
        let v = call_tool("vm_management", &json!({"operation": "list"})).await;
        assert!(v.get("tool").is_some());
    }

    #[tokio::test]
    async fn mutate_without_confirm_is_refused() {
        let v = call_tool("vmcraft_vm_start", &json!({"vm": "some-vm"})).await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert!(v
                .get("reason")
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .contains("--yes"));
        }
    }

    #[tokio::test]
    async fn craft_command_bus_tools_work() {
        let catalog = call_tool("vmcraft.commands", &json!({})).await;
        assert!(catalog.as_array().map(|a| a.len() >= 15).unwrap_or(false));

        let desc = call_tool("vmcraft.describe", &json!({"cmd": "vm.list"})).await;
        assert_eq!(desc.get("id"), Some(&json!("vm.list")));

        let run_res = call_tool("vmcraft.run", &json!({"cmd": "status"})).await;
        assert!(run_res.get("tool").is_some());
    }

    #[tokio::test]
    async fn hyperv_tool_routes() {
        let res = call_tool("vmcraft.hyperv_list", &json!({})).await;
        assert!(res.get("tool").is_some());

        let alias_res = call_tool("hyperv_management", &json!({"operation": "list"})).await;
        assert!(alias_res.get("tool").is_some());
    }

    #[tokio::test]
    async fn airgap_and_pipeline_tools_route() {
        let airgap = call_tool("vmcraft.airgap_set", &json!({"vm": "test-vm"})).await;
        assert!(airgap.get("tool").is_some());

        let detonate = call_tool("vmcraft.pipeline_detonate", &json!({"vm": "test-vm"})).await;
        assert!(detonate.get("tool").is_some());
    }

    #[tokio::test]
    async fn firecracker_tools_route_and_gate() {
        let probe = call_tool("vmcraft.firecracker_probe", &json!({})).await;
        assert!(probe.get("tool").is_some());

        let list = call_tool("vmcraft.firecracker_list", &json!({})).await;
        assert!(list.get("tool").is_some());

        let spawn = call_tool("vmcraft.firecracker_spawn", &json!({"vm_id": "m1"})).await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(spawn.get("status"), Some(&json!("error")));
        }
    }

    #[tokio::test]
    async fn pipeline_naked_install_tool_gates_and_validates() {
        let no_confirm = call_tool(
            "vmcraft.pipeline_naked_install",
            &json!({"repo": "sandraschi/vmcraft", "user": "user"}),
        )
        .await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(no_confirm.get("status"), Some(&json!("error")));
        }

        let no_user = call_tool(
            "vmcraft.pipeline_naked_install",
            &json!({"repo": "sandraschi/vmcraft", "confirm": true}),
        )
        .await;
        assert_eq!(no_user.get("status"), Some(&json!("down")));
    }

    #[tokio::test]
    async fn network_and_disk_tools_route() {
        let net = call_tool("vmcraft.network_list", &json!({})).await;
        assert!(net.get("tool").is_some());

        let disk = call_tool("vmcraft.disk_list", &json!({})).await;
        assert!(disk.get("tool").is_some());
    }

    #[tokio::test]
    async fn host_info_and_describe_unknown_behave() {
        let host = call_tool("vmcraft_host_info", &json!({})).await;
        assert!(host.get("tool").is_some());

        let desc = call_tool("vmcraft.describe", &json!({"cmd": "does.not.exist"})).await;
        assert_eq!(desc.get("status"), Some(&json!("error")));
    }

    #[tokio::test]
    async fn new_vm_and_hyperv_snapshot_tools_are_cataloged_and_routed() {
        let catalog = tools_list();
        let names: Vec<&str> = catalog
            .get("tools")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
                    .collect()
            })
            .unwrap_or_default();

        for expected in [
            "vmcraft.vm_clone",
            "vmcraft.vm_ip",
            "vmcraft.vm_portforward",
            "vmcraft.vm_configure",
            "vmcraft.hyperv_snapshot_list",
            "vmcraft.hyperv_snapshot_create",
            "vmcraft.hyperv_snapshot_restore",
            "vmcraft.hyperv_snapshot_delete",
            "vmcraft.hyperv_guest_exec",
        ] {
            assert!(
                names.contains(&expected),
                "missing tool in catalog: {expected}"
            );
        }

        let clone_gated =
            call_tool("vmcraft.vm_clone", &json!({"vm": "src", "new_name": "dst"})).await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(clone_gated.get("status"), Some(&json!("error")));
        }

        let pf_gated = call_tool(
            "vmcraft.vm_portforward",
            &json!({"vm": "src", "name": "ssh", "host_port": 2222, "guest_port": 22}),
        )
        .await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(pf_gated.get("status"), Some(&json!("error")));
        }

        let cfg_gated = call_tool("vmcraft.vm_configure", &json!({"vm": "src", "cpus": 4})).await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(cfg_gated.get("status"), Some(&json!("error")));
        }

        let hv_create = call_tool(
            "vmcraft.hyperv_snapshot_create",
            &json!({"vm": "src", "snap": "base"}),
        )
        .await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(hv_create.get("status"), Some(&json!("error")));
        }

        let hv_restore = call_tool(
            "vmcraft.hyperv_snapshot_restore",
            &json!({"vm": "src", "snap": "base"}),
        )
        .await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(hv_restore.get("status"), Some(&json!("error")));
        }

        let hv_del = call_tool(
            "vmcraft.hyperv_snapshot_delete",
            &json!({"vm": "src", "snap": "base"}),
        )
        .await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(hv_del.get("status"), Some(&json!("error")));
        }

        let hv_exec = call_tool(
            "vmcraft.hyperv_guest_exec",
            &json!({"vm": "win11", "user": "admin", "pass": "pw", "exe": "whoami"}),
        )
        .await;
        if !vmcraft_core::vm::mutate_allowed() {
            assert_eq!(hv_exec.get("status"), Some(&json!("error")));
        }
    }

    #[test]
    fn cli_parses_new_vm_and_hyperv_snapshot_subcommands() {
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "vm",
            "clone",
            "--vm",
            "a",
            "--new-name",
            "b",
            "--linked",
            "--snapshot",
            "s1",
            "--yes",
        ])
        .is_ok());
        assert!(Cli::try_parse_from(["vmcraft-mcp", "vm", "ip", "--vm", "a"]).is_ok());
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "vm",
            "portforward",
            "--vm",
            "a",
            "--name",
            "ssh",
            "--host-port",
            "2222",
            "--guest-port",
            "22",
            "--yes",
        ])
        .is_ok());
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "vm",
            "configure",
            "--vm",
            "a",
            "--cpus",
            "4",
            "--efi",
            "--tpm2",
            "--disk-gb",
            "40",
            "--yes",
        ])
        .is_ok());
        assert!(
            Cli::try_parse_from(["vmcraft-mcp", "hyperv", "snapshot", "list", "--vm", "hv1"])
                .is_ok()
        );
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "hyperv",
            "snapshot",
            "create",
            "--vm",
            "hv1",
            "--snap",
            "s1",
            "--yes",
        ])
        .is_ok());
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "hyperv",
            "exec",
            "--vm",
            "hv1",
            "--user",
            "admin",
            "--pass",
            "pw",
            "--exe",
            "whoami",
            "--args",
            "/all",
            "--yes",
        ])
        .is_ok());
        assert!(Cli::try_parse_from(["vmcraft-mcp", "skills", "list"]).is_ok());
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "skills",
            "show",
            "--name",
            "vmcraft-workflow"
        ])
        .is_ok());
        assert!(Cli::try_parse_from(["vmcraft-mcp", "skills", "export"]).is_ok());
    }

    #[tokio::test]
    async fn bundled_skill_tool_references_all_exist_in_catalog() {
        let catalog = tools_list();
        let tool_names: std::collections::HashSet<&str> = catalog
            .get("tools")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
                    .collect()
            })
            .unwrap_or_default();

        for sk in vmcraft_core::skills::list_skills() {
            let mut rest = sk.markdown;
            while let Some(start) = rest.find('`') {
                let after = &rest[start + 1..];
                let Some(end) = after.find('`') else {
                    break;
                };
                let token = &after[..end];
                if token.starts_with("vmcraft.") || token.starts_with("vmcraft_") {
                    assert!(
                        tool_names.contains(token),
                        "skill {} references unknown tool `{token}`",
                        sk.name
                    );
                }
                rest = &after[end + 1..];
            }
        }

        let read_ok = call_tool("vmcraft_skill_read", &json!({"name": "vmcraft-workflow"})).await;
        assert_eq!(read_ok.get("status"), Some(&json!("ok")));

        let read_err = call_tool("vmcraft_skill_read", &json!({"name": "nonexistent"})).await;
        assert_eq!(read_err.get("status"), Some(&json!("error")));
    }
}

#[cfg(test)]
mod bug098_negotiate_tests {
    use super::*;

    #[test]
    fn initialize_echoes_a_supported_client_version() {
        let p = |v: &str| serde_json::json!({ "protocolVersion": v });
        assert_eq!(negotiate_protocol(Some(&p("2024-11-05"))), "2024-11-05");
        assert_eq!(negotiate_protocol(Some(&p("2025-06-18"))), "2025-06-18");
        assert_eq!(negotiate_protocol(Some(&p("1999-01-01"))), PROTOCOL_VERSION);
        assert_eq!(negotiate_protocol(None), PROTOCOL_VERSION);
    }
}
