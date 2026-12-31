//! L1 VM workstation core: VBoxManage + Hyper-V + sandbox over one Command bus.
//! No panics, no unwraps: every failure is a `down`/`error` JSON value.

// The command catalog is one large `json!` literal; raise the macro recursion limit.
#![recursion_limit = "512"]

pub mod bridge;
pub mod catalog;
pub mod creds;
pub mod error;
pub mod firecracker;
pub mod hyperv;
pub mod import;
pub mod iso;
pub mod llm;
pub mod parser;
pub mod pipeline;
pub mod qemu;
mod quiet;
pub mod skills;
pub mod vm;

pub use catalog::{commands_catalog, describe_command};
pub use parser::parse_command;
use serde_json::{json, Value};

/// Canonical command IDs (dotted ArtCraft bus + underscore MCP alias both route here).
pub const CMD_STATUS: &str = "vmcraft.status";
pub const CMD_VM_LIST: &str = "vmcraft.vm_list";
pub const CMD_VM_INFO: &str = "vmcraft.vm_info";
pub const CMD_VM_CREATE: &str = "vmcraft.vm_create";
pub const CMD_VM_START: &str = "vmcraft.vm_start";
pub const CMD_VM_STOP: &str = "vmcraft.vm_stop";
pub const CMD_VM_DELETE: &str = "vmcraft.vm_delete";
pub const CMD_SNAPSHOT_LIST: &str = "vmcraft.snapshot_list";
pub const CMD_SNAPSHOT_CREATE: &str = "vmcraft.snapshot_create";
pub const CMD_SNAPSHOT_RESTORE: &str = "vmcraft.snapshot_restore";
pub const CMD_SNAPSHOT_DELETE: &str = "vmcraft.snapshot_delete";
pub const CMD_NETWORK_LIST: &str = "vmcraft.network_list";
pub const CMD_NETWORK_CREATE: &str = "vmcraft.network_create";
pub const CMD_NETWORK_REMOVE: &str = "vmcraft.network_remove";
pub const CMD_DISK_LIST: &str = "vmcraft.disk_list";
pub const CMD_DISK_CREATE: &str = "vmcraft.disk_create";
pub const CMD_VM_SHOT: &str = "vmcraft.vm_shot";
pub const CMD_HOST_INFO: &str = "vmcraft.host_info";
pub const CMD_SANDBOX_RUN: &str = "vmcraft.sandbox_run";
pub const CMD_HYPERV_LIST: &str = "vmcraft.hyperv_list";
pub const CMD_HYPERV_START: &str = "vmcraft.hyperv_start";
pub const CMD_HYPERV_STOP: &str = "vmcraft.hyperv_stop";
pub const CMD_VM_CLONE: &str = "vmcraft.vm_clone";
pub const CMD_VM_IP: &str = "vmcraft.vm_ip";
pub const CMD_VM_PORTFORWARD: &str = "vmcraft.vm_portforward";
pub const CMD_VM_CONFIGURE: &str = "vmcraft.vm_configure";
pub const CMD_HYPERV_SNAPSHOT_LIST: &str = "vmcraft.hyperv_snapshot_list";
pub const CMD_HYPERV_SNAPSHOT_CREATE: &str = "vmcraft.hyperv_snapshot_create";
pub const CMD_HYPERV_SNAPSHOT_RESTORE: &str = "vmcraft.hyperv_snapshot_restore";
pub const CMD_HYPERV_SNAPSHOT_DELETE: &str = "vmcraft.hyperv_snapshot_delete";
pub const CMD_AIRGAP_SET: &str = "vmcraft.airgap_set";
pub const CMD_GUEST_EXEC: &str = "vmcraft.guest_exec";
pub const CMD_GUEST_COPYTO: &str = "vmcraft.guest_copyto";
pub const CMD_GUEST_COPYFROM: &str = "vmcraft.guest_copyfrom";
pub const CMD_PIPELINE_DETONATE: &str = "vmcraft.pipeline_detonate";
pub const CMD_PIPELINE_NAKED_INSTALL: &str = "vmcraft.pipeline_naked_install";
pub const CMD_FIRECRACKER_PROBE: &str = "vmcraft.firecracker_probe";
pub const CMD_FIRECRACKER_LIST: &str = "vmcraft.firecracker_list";
pub const CMD_FIRECRACKER_SPAWN: &str = "vmcraft.firecracker_spawn";
pub const CMD_FIRECRACKER_KILL: &str = "vmcraft.firecracker_kill";
pub const CMD_ISO_CATALOG: &str = "vmcraft.iso_catalog";
pub const CMD_ISO_LIST: &str = "vmcraft.iso_list";
pub const CMD_ISO_VERIFY: &str = "vmcraft.iso_verify";
pub const CMD_ISO_FETCH: &str = "vmcraft.iso_fetch";
pub const CMD_ISO_ATTACH: &str = "vmcraft.iso_attach";

#[derive(Debug, Clone)]
pub enum Command {
    Status,
    VmList {
        limit: Option<u32>,
    },
    VmInfo {
        vm: String,
    },
    VmCreate {
        vm: String,
        ostype: String,
        memory_mb: u32,
        confirm: bool,
    },
    VmStart {
        vm: String,
        confirm: bool,
    },
    VmStop {
        vm: String,
        force: bool,
        confirm: bool,
    },
    VmDelete {
        vm: String,
        confirm: bool,
    },
    SnapshotList {
        vm: String,
    },
    SnapshotCreate {
        vm: String,
        snap: String,
        confirm: bool,
    },
    SnapshotRestore {
        vm: String,
        snap: String,
        confirm: bool,
    },
    SnapshotDelete {
        vm: String,
        snap: String,
        confirm: bool,
    },
    NetworkList,
    NetworkCreate {
        ip: String,
        netmask: String,
        confirm: bool,
    },
    NetworkRemove {
        net: String,
        confirm: bool,
    },
    DiskList,
    DiskCreate {
        path: String,
        size_gb: u32,
        confirm: bool,
    },
    VmShot {
        vm: String,
        out: String,
    },
    VmClone {
        vm: String,
        new_name: String,
        snapshot: Option<String>,
        linked: bool,
        confirm: bool,
    },
    VmIp {
        vm: String,
    },
    VmPortforward {
        vm: String,
        action: String,
        name: String,
        proto: String,
        host_port: u16,
        guest_port: u16,
        confirm: bool,
    },
    VmConfigure {
        vm: String,
        cpus: Option<u32>,
        efi: bool,
        tpm2: bool,
        disk_gb: Option<u32>,
        confirm: bool,
    },
    HypervSnapshotList {
        vm: String,
    },
    HypervSnapshotCreate {
        vm: String,
        snap: String,
        confirm: bool,
    },
    HypervSnapshotRestore {
        vm: String,
        snap: String,
        confirm: bool,
    },
    HypervSnapshotDelete {
        vm: String,
        snap: String,
        confirm: bool,
    },
    HypervGuestExec {
        vm: String,
        user: String,
        pass: String,
        exe: String,
        args: Vec<String>,
        timeout_secs: u64,
        confirm: bool,
    },
    HostInfo,
    SandboxRun {
        lang: String,
        code: String,
    },
    HypervList,
    HypervStart {
        vm: String,
        confirm: bool,
    },
    HypervStop {
        vm: String,
        force: bool,
        confirm: bool,
    },
    AirgapSet {
        vm: String,
        disconnect: bool,
    },
    GuestExec {
        vm: String,
        user: String,
        pass: String,
        exe: String,
        args: Vec<String>,
        timeout_secs: Option<u64>,
    },
    GuestCopyTo {
        vm: String,
        user: String,
        pass: String,
        host_src: String,
        guest_dest: String,
    },
    GuestCopyFrom {
        vm: String,
        user: String,
        pass: String,
        guest_src: String,
        host_dest: String,
    },
    PipelineDetonate {
        vm: String,
        user: String,
        pass: String,
        keygen: Option<String>,
        target_binary: String,
        disassembler_exe: String,
        disassembler_args: Vec<String>,
        guest_output: String,
        host_output: String,
        screenshot: Option<String>,
        confirm: bool,
    },
    PipelineNakedInstall {
        repo: String,
        baseline_vm: Option<String>,
        user: String,
        pass: String,
        snapshot: Option<String>,
        command: Option<String>,
        linux: bool,
        confirm: bool,
    },
    FirecrackerProbe,
    FirecrackerList,
    FirecrackerSpawn {
        vm_id: String,
        vcpu_count: u32,
        mem_size_mib: u32,
        kernel_path: String,
        rootfs_path: String,
        boot_args: Option<String>,
        confirm: bool,
    },
    FirecrackerKill {
        vm_id: String,
        confirm: bool,
    },
    IsoCatalog {
        category: Option<String>,
    },
    IsoList {
        dir: Option<String>,
    },
    IsoVerify {
        path: String,
        expected_sha256: Option<String>,
    },
    IsoFetch {
        id: Option<String>,
        url: Option<String>,
        dest_dir: Option<String>,
        fido_script: Option<String>,
        win_version: Option<String>,
        lang: Option<String>,
        arch: Option<String>,
        url_only: bool,
        confirm: bool,
    },
    IsoAttach {
        vm: String,
        iso_path: String,
        confirm: bool,
    },
    QemuProbe,
    QemuList,
    QemuDiskCreate {
        name: String,
        size_gb: u32,
        confirm: bool,
    },
    QemuStart {
        name: String,
        disk_path: Option<String>,
        iso_path: Option<String>,
        memory_mb: u32,
        cpus: u32,
        ssh_port: Option<u16>,
        enable_kvm: bool,
        confirm: bool,
    },
    QemuStop {
        name: String,
        confirm: bool,
    },
    BridgeEvent {
        title: String,
        summary: String,
    },
}

pub async fn dispatch(cmd: Command) -> Value {
    match cmd {
        Command::Status => vm::status().await,
        Command::VmList { limit } => vm::vm_list(limit).await,
        Command::VmInfo { vm } => vm::vm_info(&vm).await,
        Command::VmCreate {
            vm,
            ostype,
            memory_mb,
            confirm,
        } => vm::vm_create(&vm, &ostype, memory_mb, confirm).await,
        Command::VmStart { vm, confirm } => vm::vm_start(&vm, confirm).await,
        Command::VmStop { vm, force, confirm } => vm::vm_stop(&vm, force, confirm).await,
        Command::VmDelete { vm, confirm } => vm::vm_delete(&vm, confirm).await,
        Command::SnapshotList { vm } => vm::snapshot_list(&vm).await,
        Command::SnapshotCreate { vm, snap, confirm } => {
            vm::snapshot_create(&vm, &snap, confirm).await
        }
        Command::SnapshotRestore { vm, snap, confirm } => {
            vm::snapshot_restore(&vm, &snap, confirm).await
        }
        Command::SnapshotDelete { vm, snap, confirm } => {
            vm::snapshot_delete(&vm, &snap, confirm).await
        }
        Command::NetworkList => vm::network_list().await,
        Command::NetworkCreate {
            ip,
            netmask,
            confirm,
        } => vm::network_create(&ip, &netmask, confirm).await,
        Command::NetworkRemove { net, confirm } => vm::network_remove(&net, confirm).await,
        Command::DiskList => vm::disk_list().await,
        Command::DiskCreate {
            path,
            size_gb,
            confirm,
        } => vm::disk_create(&path, size_gb, confirm).await,
        Command::VmShot { vm, out } => vm::vm_shot(&vm, &out).await,
        Command::VmClone {
            vm,
            new_name,
            snapshot,
            linked,
            confirm,
        } => vm::vm_clone(&vm, &new_name, snapshot.as_deref(), linked, confirm).await,
        Command::VmIp { vm } => vm::vm_ip(&vm).await,
        Command::VmPortforward {
            vm,
            action,
            name,
            proto,
            host_port,
            guest_port,
            confirm,
        } => vm::vm_portforward(&vm, &action, &name, &proto, host_port, guest_port, confirm).await,
        Command::VmConfigure {
            vm,
            cpus,
            efi,
            tpm2,
            disk_gb,
            confirm,
        } => vm::vm_configure(&vm, cpus, efi, tpm2, disk_gb, confirm).await,
        Command::HypervSnapshotList { vm } => vm::hyperv_snapshot_list(&vm).await,
        Command::HypervSnapshotCreate { vm, snap, confirm } => {
            vm::hyperv_snapshot_create(&vm, &snap, confirm).await
        }
        Command::HypervSnapshotRestore { vm, snap, confirm } => {
            vm::hyperv_snapshot_restore(&vm, &snap, confirm).await
        }
        Command::HypervSnapshotDelete { vm, snap, confirm } => {
            vm::hyperv_snapshot_delete(&vm, &snap, confirm).await
        }
        Command::HypervGuestExec {
            vm,
            user,
            pass,
            exe,
            args,
            timeout_secs,
            confirm,
        } => vm::hyperv_guest_exec(&vm, &user, &pass, &exe, &args, timeout_secs, confirm).await,
        Command::HostInfo => vm::host_info().await,
        Command::SandboxRun { lang, code } => vm::sandbox_run(&lang, &code).await,
        Command::HypervList => vm::hyperv_list().await,
        Command::HypervStart { vm, confirm } => vm::hyperv_start(&vm, confirm).await,
        Command::HypervStop { vm, force, confirm } => vm::hyperv_stop(&vm, force, confirm).await,
        Command::AirgapSet { vm, disconnect } => pipeline::airgap_set(&vm, disconnect).await,
        Command::GuestExec {
            vm,
            user,
            pass,
            exe,
            args,
            timeout_secs,
        } => pipeline::guest_exec(&vm, &user, &pass, &exe, &args, timeout_secs).await,
        Command::GuestCopyTo {
            vm,
            user,
            pass,
            host_src,
            guest_dest,
        } => pipeline::guest_copyto(&vm, &user, &pass, &host_src, &guest_dest).await,
        Command::GuestCopyFrom {
            vm,
            user,
            pass,
            guest_src,
            host_dest,
        } => pipeline::guest_copyfrom(&vm, &user, &pass, &guest_src, &host_dest).await,
        Command::PipelineDetonate {
            vm,
            user,
            pass,
            keygen,
            target_binary,
            disassembler_exe,
            disassembler_args,
            guest_output,
            host_output,
            screenshot,
            confirm,
        } => {
            pipeline::pipeline_detonate(pipeline::DetonatePipelineParams {
                vm,
                user,
                pass,
                keygen,
                target_binary,
                disassembler_exe,
                disassembler_args,
                guest_output,
                host_output,
                screenshot,
                confirm,
            })
            .await
        }
        Command::PipelineNakedInstall {
            repo,
            baseline_vm,
            user,
            pass,
            snapshot,
            command,
            linux,
            confirm,
        } => {
            pipeline::pipeline_naked_install(pipeline::NakedInstallParams {
                repo,
                baseline_vm,
                user,
                pass,
                snapshot,
                command,
                linux,
                confirm,
            })
            .await
        }
        Command::FirecrackerProbe => firecracker::firecracker_probe().await,
        Command::FirecrackerList => firecracker::firecracker_list().await,
        Command::FirecrackerSpawn {
            vm_id,
            vcpu_count,
            mem_size_mib,
            kernel_path,
            rootfs_path,
            boot_args,
            confirm,
        } => {
            firecracker::firecracker_spawn(firecracker::FirecrackerSpawnParams {
                vm_id,
                vcpu_count,
                mem_size_mib,
                kernel_path,
                rootfs_path,
                boot_args,
                confirm,
            })
            .await
        }
        Command::FirecrackerKill { vm_id, confirm } => {
            firecracker::firecracker_kill(&vm_id, confirm).await
        }
        Command::IsoCatalog { category } => iso::iso_catalog(category.as_deref()),
        Command::IsoList { dir } => iso::iso_list(dir.as_deref()),
        Command::IsoVerify {
            path,
            expected_sha256,
        } => iso::iso_verify(&path, expected_sha256.as_deref()).await,
        Command::IsoFetch {
            id,
            url,
            dest_dir,
            fido_script,
            win_version,
            lang,
            arch,
            url_only,
            confirm,
        } => {
            iso::iso_fetch(iso::IsoFetchParams {
                id,
                url,
                dest_dir,
                fido_script,
                win_version,
                lang,
                arch,
                url_only,
                confirm,
            })
            .await
        }
        Command::IsoAttach {
            vm,
            iso_path,
            confirm,
        } => iso::iso_attach(&vm, &iso_path, confirm).await,
        Command::QemuProbe => qemu::qemu_probe().await,
        Command::QemuList => qemu::qemu_list().await,
        Command::QemuDiskCreate {
            name,
            size_gb,
            confirm,
        } => qemu::qemu_disk_create(&name, size_gb, confirm).await,
        Command::QemuStart {
            name,
            disk_path,
            iso_path,
            memory_mb,
            cpus,
            ssh_port,
            enable_kvm,
            confirm,
        } => {
            qemu::qemu_start(
                &name,
                disk_path.as_deref(),
                iso_path.as_deref(),
                memory_mb,
                cpus,
                ssh_port,
                enable_kvm,
                confirm,
            )
            .await
        }
        Command::QemuStop { name, confirm } => qemu::qemu_stop(&name, confirm).await,
        Command::BridgeEvent { title, summary } => {
            json!({"tool": "bridge.event", "status": "ok", "title": title, "summary": summary})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_future_is_send() {
        fn assert_send<T: Send>(_: T) {}
        assert_send(dispatch(Command::Status));
    }

    #[test]
    fn commands_catalog_has_unique_ids() {
        let cat = commands_catalog();
        let arr = cat.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
        assert!(arr.len() >= 30);
        let mut seen = std::collections::HashSet::new();
        for item in arr {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
            assert!(!id.is_empty());
            assert!(seen.insert(id.to_string()), "duplicate command id: {id}");
        }
    }

    #[test]
    fn describe_command_resolves_every_catalog_entry() {
        let cat = commands_catalog();
        let arr = cat.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
        for item in arr {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let desc = describe_command(id);
            assert!(desc.is_some(), "describe_command returned None for '{id}'");
        }
    }

    #[test]
    fn parse_command_rejects_unknown_verb() {
        let res = parse_command("nope.unknown", &json!({}));
        assert!(res.is_err());
    }

    #[test]
    fn parse_command_roundtrips_vm_and_snapshot_verbs() {
        assert!(matches!(
            parse_command("vm.list", &json!({"limit": 10})),
            Ok(Command::VmList { limit: Some(10) })
        ));
        assert!(matches!(
            parse_command("vm.info", &json!({"vm": "ubu-2404-lts"})),
            Ok(Command::VmInfo { .. })
        ));
        assert!(matches!(
            parse_command(
                "snapshot.create",
                &json!({"vm": "u", "snap": "s", "confirm": true})
            ),
            Ok(Command::SnapshotCreate { confirm: true, .. })
        ));
        assert!(matches!(
            parse_command(
                "snapshot.restore",
                &json!({"vm": "u", "snap": "s", "confirm": true})
            ),
            Ok(Command::SnapshotRestore { confirm: true, .. })
        ));
    }

    #[test]
    fn parse_command_roundtrips_gap_verbs() {
        assert!(matches!(
            parse_command(
                "vm.clone",
                &json!({"vm": "a", "new_name": "b", "snapshot": "clean", "linked": true, "confirm": true})
            ),
            Ok(Command::VmClone {
                linked: true,
                confirm: true,
                ..
            })
        ));
        assert!(matches!(
            parse_command("vm.ip", &json!({"vm": "a"})),
            Ok(Command::VmIp { .. })
        ));
        assert!(matches!(
            parse_command(
                "vm.portforward",
                &json!({"vm": "a", "action": "add", "name": "ssh", "proto": "tcp",
                    "host_port": 2222, "guest_port": 22, "confirm": true})
            ),
            Ok(Command::VmPortforward {
                host_port: 2222,
                guest_port: 22,
                ..
            })
        ));
        assert!(matches!(
            parse_command(
                "vm.configure",
                &json!({"vm": "a", "cpus": 4, "efi": true, "tpm2": true, "disk_gb": 80, "confirm": true})
            ),
            Ok(Command::VmConfigure {
                efi: true,
                tpm2: true,
                cpus: Some(4),
                disk_gb: Some(80),
                ..
            })
        ));
        assert!(matches!(
            parse_command("hyperv.snapshot_list", &json!({"vm": "a"})),
            Ok(Command::HypervSnapshotList { .. })
        ));
        assert!(matches!(
            parse_command(
                "hyperv.snapshot.create",
                &json!({"vm": "a", "snap": "s", "confirm": true})
            ),
            Ok(Command::HypervSnapshotCreate { confirm: true, .. })
        ));
        assert!(matches!(
            parse_command(
                "vmcraft.hyperv_snapshot_restore",
                &json!({"vm": "a", "snap": "s"})
            ),
            Ok(Command::HypervSnapshotRestore { confirm: false, .. })
        ));
        assert!(matches!(
            parse_command("hyperv.snapshot.delete", &json!({"vm": "a", "snap": "s"})),
            Ok(Command::HypervSnapshotDelete { .. })
        ));
        assert!(matches!(
            parse_command(
                "hyperv.exec",
                &json!({"vm": "a", "user": "u", "pass": "p", "exe": "whoami", "args": ["/all"]})
            ),
            Ok(Command::HypervGuestExec { confirm: false, .. })
        ));
    }

    #[test]
    fn catalog_lists_every_gap_verb() {
        for id in [
            "vm.clone",
            "vm.ip",
            "vm.portforward",
            "vm.configure",
            "hyperv.snapshot.list",
            "hyperv.snapshot.create",
            "hyperv.snapshot.restore",
            "hyperv.snapshot.delete",
            "hyperv.exec",
        ] {
            assert!(describe_command(id).is_some(), "missing catalog entry {id}");
        }
    }

    #[test]
    fn parse_command_roundtrips_airgap_and_guest_verbs() {
        assert!(matches!(
            parse_command("airgap.set", &json!({"vm": "u", "disconnect": true})),
            Ok(Command::AirgapSet {
                disconnect: true,
                ..
            })
        ));
        assert!(matches!(
            parse_command("guest.exec", &json!({"vm": "u", "exe": "/bin/true"})),
            Ok(Command::GuestExec { .. })
        ));
    }

    #[test]
    fn parse_command_roundtrips_pipeline_naked_install() {
        let parsed = parse_command(
            "pipeline.naked_install",
            &json!({
                "repo": "sandraschi/vmcraft",
                "baseline_vm": "ubu-2404-lts",
                "user": "user",
                "pass": "user",
                "snapshot": "clean-desktop-2026-11-22",
                "linux": true,
                "confirm": true
            }),
        );
        assert!(matches!(
            parsed,
            Ok(Command::PipelineNakedInstall {
                linux: true,
                confirm: true,
                ..
            })
        ));
    }

    #[test]
    fn parse_command_roundtrips_firecracker_verbs() {
        assert!(matches!(
            parse_command("firecracker.probe", &json!({})),
            Ok(Command::FirecrackerProbe)
        ));
        assert!(matches!(
            parse_command("firecracker.list", &json!({})),
            Ok(Command::FirecrackerList)
        ));
        assert!(matches!(
            parse_command(
                "firecracker.spawn",
                &json!({"vm_id": "m1", "confirm": true})
            ),
            Ok(Command::FirecrackerSpawn { confirm: true, .. })
        ));
        assert!(matches!(
            parse_command("firecracker.kill", &json!({"vm_id": "m1", "confirm": true})),
            Ok(Command::FirecrackerKill { confirm: true, .. })
        ));
    }

    #[test]
    fn parse_command_roundtrips_network_and_disk_verbs() {
        assert!(matches!(
            parse_command("network.list", &json!({})),
            Ok(Command::NetworkList)
        ));
        assert!(matches!(
            parse_command("disk.list", &json!({})),
            Ok(Command::DiskList)
        ));
    }

    #[test]
    fn parse_command_roundtrips_sandbox_and_hyperv_verbs() {
        assert!(matches!(
            parse_command(
                "sandbox.run",
                &json!({"lang": "python", "code": "print(1)"})
            ),
            Ok(Command::SandboxRun { .. })
        ));
        assert!(matches!(
            parse_command("hyperv.list", &json!({})),
            Ok(Command::HypervList)
        ));
    }

    #[tokio::test]
    async fn dispatch_invalid_vm_returns_down_without_panic() {
        let res = dispatch(Command::VmInfo {
            vm: "bad;vm&name".to_string(),
        })
        .await;
        assert_eq!(res.get("status"), Some(&json!("down")));
    }
}
