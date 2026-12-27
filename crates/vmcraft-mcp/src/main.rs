//! vmcraft-mcp: CLI-first binary + MCP 2026-07-28 stdio server.
//! stdout = pure JSON-RPC. Logs on stderr only.

use clap::{Parser, Subcommand};
use serde_json::{json, Value};
use vmcraft_core::{commands_catalog, describe_command, dispatch, parse_command, Command};
mod mcp_server;
#[cfg(test)]
use mcp_server::{call_tool, negotiate_protocol, PROTOCOL_VERSION};
use mcp_server::{run_mcp_stdio, tools_list};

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
    Qemu {
        #[command(subcommand)]
        op: QemuOp,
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

#[derive(Subcommand, Debug)]
enum QemuOp {
    Probe,
    List,
    DiskCreate {
        #[arg(long)]
        name: String,
        #[arg(long, default_value_t = 20)]
        size_gb: u32,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Start {
        #[arg(long)]
        name: String,
        #[arg(long)]
        disk: Option<String>,
        #[arg(long)]
        iso: Option<String>,
        #[arg(long, default_value_t = 2048)]
        memory_mb: u32,
        #[arg(long, default_value_t = 2)]
        cpus: u32,
        #[arg(long)]
        ssh_port: Option<u16>,
        #[arg(long, default_value_t = true)]
        kvm: bool,
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
    Stop {
        #[arg(long)]
        name: String,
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
        Some(Top::Qemu { op }) => match op {
            QemuOp::Probe => print_json(&dispatch(Command::QemuProbe).await),
            QemuOp::List => print_json(&dispatch(Command::QemuList).await),
            QemuOp::DiskCreate { name, size_gb, yes } => print_json(
                &dispatch(Command::QemuDiskCreate {
                    name,
                    size_gb,
                    confirm: yes,
                })
                .await,
            ),
            QemuOp::Start {
                name,
                disk,
                iso,
                memory_mb,
                cpus,
                ssh_port,
                kvm,
                yes,
            } => print_json(
                &dispatch(Command::QemuStart {
                    name,
                    disk_path: disk,
                    iso_path: iso,
                    memory_mb,
                    cpus,
                    ssh_port,
                    enable_kvm: kvm,
                    confirm: yes,
                })
                .await,
            ),
            QemuOp::Stop { name, yes } => {
                print_json(&dispatch(Command::QemuStop { name, confirm: yes }).await)
            }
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
        assert!(Cli::try_parse_from(["vmcraft-mcp", "qemu", "probe"]).is_ok());
        assert!(Cli::try_parse_from(["vmcraft-mcp", "qemu", "list"]).is_ok());
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "qemu",
            "disk-create",
            "--name",
            "dev",
            "--size-gb",
            "20",
            "--yes",
        ])
        .is_ok());
        assert!(Cli::try_parse_from([
            "vmcraft-mcp",
            "qemu",
            "start",
            "--name",
            "dev",
            "--ssh-port",
            "2222",
            "--yes",
        ])
        .is_ok());
        assert!(
            Cli::try_parse_from(["vmcraft-mcp", "qemu", "stop", "--name", "dev", "--yes"]).is_ok()
        );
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
