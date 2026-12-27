//! Command bus JSON parser extracted from `lib.rs`.

use crate::Command;
use serde_json::Value;

fn pstr(params: &Value, key: &str) -> String {
    params
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn pbool(params: &Value, key: &str) -> bool {
    params.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn pu32(params: &Value, key: &str) -> Option<u32> {
    params
        .get(key)
        .and_then(|v| v.as_u64())
        .and_then(|u| u32::try_from(u).ok())
}

fn pu16(params: &Value, key: &str) -> u16 {
    params
        .get(key)
        .and_then(|v| v.as_u64())
        .and_then(|u| u16::try_from(u).ok())
        .unwrap_or(0)
}

pub fn parse_command(id: &str, params: &Value) -> Result<Command, String> {
    let clean_id = id.trim().trim_start_matches("vmcraft.").replace('_', ".");
    match clean_id.as_str() {
        "status" => Ok(Command::Status),
        "vm.list" | "vm" => {
            let limit = params
                .get("limit")
                .and_then(|v| v.as_u64())
                .map(|u| u as u32);
            Ok(Command::VmList { limit })
        }
        "vm.info" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Ok(Command::VmInfo { vm })
        }
        "vm.create" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let ostype = params
                .get("ostype")
                .and_then(|v| v.as_str())
                .unwrap_or("Ubuntu_64")
                .to_string();
            let memory_mb = params
                .get("memory_mb")
                .and_then(|v| v.as_u64())
                .unwrap_or(4096) as u32;
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::VmCreate {
                vm,
                ostype,
                memory_mb,
                confirm,
            })
        }
        "vm.start" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::VmStart { vm, confirm })
        }
        "vm.stop" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let force = params
                .get("force")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::VmStop { vm, force, confirm })
        }
        "vm.delete" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::VmDelete { vm, confirm })
        }
        "snapshot.list" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Ok(Command::SnapshotList { vm })
        }
        "snapshot.create" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let snap = params
                .get("snap")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::SnapshotCreate { vm, snap, confirm })
        }
        "snapshot.restore" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let snap = params
                .get("snap")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::SnapshotRestore { vm, snap, confirm })
        }
        "snapshot.delete" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let snap = params
                .get("snap")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::SnapshotDelete { vm, snap, confirm })
        }
        "network.list" => Ok(Command::NetworkList),
        "network.create" => {
            let ip = params
                .get("ip")
                .and_then(|v| v.as_str())
                .unwrap_or("192.168.56.1")
                .to_string();
            let netmask = params
                .get("netmask")
                .and_then(|v| v.as_str())
                .unwrap_or("255.255.255.0")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::NetworkCreate {
                ip,
                netmask,
                confirm,
            })
        }
        "network.remove" => {
            let net = params
                .get("net")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::NetworkRemove { net, confirm })
        }
        "disk.list" => Ok(Command::DiskList),
        "disk.create" => {
            let path = params
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let size_gb = params.get("size_gb").and_then(|v| v.as_u64()).unwrap_or(20) as u32;
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::DiskCreate {
                path,
                size_gb,
                confirm,
            })
        }
        "vm.shot" | "shot" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let out = params
                .get("out")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Ok(Command::VmShot { vm, out })
        }
        "host.info" => Ok(Command::HostInfo),
        "sandbox.run" => {
            let lang = params
                .get("lang")
                .and_then(|v| v.as_str())
                .unwrap_or("python")
                .to_string();
            let code = params
                .get("code")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Ok(Command::SandboxRun { lang, code })
        }
        "hyperv.list" => Ok(Command::HypervList),
        "vm.clone" => {
            let snapshot = Some(pstr(params, "snapshot")).filter(|s| !s.is_empty());
            Ok(Command::VmClone {
                vm: pstr(params, "vm"),
                new_name: pstr(params, "new_name"),
                snapshot,
                linked: pbool(params, "linked"),
                confirm: pbool(params, "confirm"),
            })
        }
        "vm.ip" => Ok(Command::VmIp {
            vm: pstr(params, "vm"),
        }),
        "vm.portforward" => {
            let proto = Some(pstr(params, "proto"))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "tcp".to_string());
            Ok(Command::VmPortforward {
                vm: pstr(params, "vm"),
                action: pstr(params, "action"),
                name: pstr(params, "name"),
                proto,
                host_port: pu16(params, "host_port"),
                guest_port: pu16(params, "guest_port"),
                confirm: pbool(params, "confirm"),
            })
        }
        "vm.configure" => Ok(Command::VmConfigure {
            vm: pstr(params, "vm"),
            cpus: pu32(params, "cpus"),
            efi: pbool(params, "efi"),
            tpm2: pbool(params, "tpm2"),
            disk_gb: pu32(params, "disk_gb"),
            confirm: pbool(params, "confirm"),
        }),
        "hyperv.snapshot.list" => Ok(Command::HypervSnapshotList {
            vm: pstr(params, "vm"),
        }),
        "hyperv.snapshot.create" => Ok(Command::HypervSnapshotCreate {
            vm: pstr(params, "vm"),
            snap: pstr(params, "snap"),
            confirm: pbool(params, "confirm"),
        }),
        "hyperv.snapshot.restore" => Ok(Command::HypervSnapshotRestore {
            vm: pstr(params, "vm"),
            snap: pstr(params, "snap"),
            confirm: pbool(params, "confirm"),
        }),
        "hyperv.snapshot.delete" => Ok(Command::HypervSnapshotDelete {
            vm: pstr(params, "vm"),
            snap: pstr(params, "snap"),
            confirm: pbool(params, "confirm"),
        }),
        "hyperv.exec" | "hyperv.guest.exec" => {
            let args = params
                .get("args")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let timeout_secs = params
                .get("timeout_secs")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(60);
            Ok(Command::HypervGuestExec {
                vm: pstr(params, "vm"),
                user: pstr(params, "user"),
                pass: pstr(params, "pass"),
                exe: pstr(params, "exe"),
                args,
                timeout_secs,
                confirm: pbool(params, "confirm"),
            })
        }
        "hyperv.start" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::HypervStart { vm, confirm })
        }
        "hyperv.stop" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let force = params
                .get("force")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::HypervStop { vm, force, confirm })
        }
        "airgap.set" | "airgap" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let disconnect = params
                .get("disconnect")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            Ok(Command::AirgapSet { vm, disconnect })
        }
        "guest.exec" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let user = params
                .get("user")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let pass = params
                .get("pass")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let exe = params
                .get("exe")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let args = params
                .get("args")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let timeout_secs = params.get("timeout_secs").and_then(|v| v.as_u64());
            Ok(Command::GuestExec {
                vm,
                user,
                pass,
                exe,
                args,
                timeout_secs,
            })
        }
        "guest.copyto" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let user = params
                .get("user")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let pass = params
                .get("pass")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let host_src = params
                .get("host_src")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let guest_dest = params
                .get("guest_dest")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Ok(Command::GuestCopyTo {
                vm,
                user,
                pass,
                host_src,
                guest_dest,
            })
        }
        "guest.copyfrom" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let user = params
                .get("user")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let pass = params
                .get("pass")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let guest_src = params
                .get("guest_src")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let host_dest = params
                .get("host_dest")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Ok(Command::GuestCopyFrom {
                vm,
                user,
                pass,
                guest_src,
                host_dest,
            })
        }
        "pipeline.detonate" | "detonate" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let user = params
                .get("user")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let pass = params
                .get("pass")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let keygen = params
                .get("keygen")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let target_binary = params
                .get("target_binary")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let disassembler_exe = params
                .get("disassembler_exe")
                .and_then(|v| v.as_str())
                .unwrap_or("ida64.exe")
                .to_string();
            let disassembler_args = params
                .get("disassembler_args")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let guest_output = params
                .get("guest_output")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let host_output = params
                .get("host_output")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let screenshot = params
                .get("screenshot")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::PipelineDetonate {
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
        }
        "pipeline.naked.install" | "naked.install" | "naked.test" => {
            let repo = params
                .get("repo")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let baseline_vm = params
                .get("baseline_vm")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let user = params
                .get("user")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let pass = params
                .get("pass")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let snapshot = params
                .get("snapshot")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let command = params
                .get("command")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let linux = params
                .get("linux")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::PipelineNakedInstall {
                repo,
                baseline_vm,
                user,
                pass,
                snapshot,
                command,
                linux,
                confirm,
            })
        }
        "firecracker.probe" => Ok(Command::FirecrackerProbe),
        "firecracker.list" => Ok(Command::FirecrackerList),
        "firecracker.spawn" => {
            let vm_id = params
                .get("vm_id")
                .and_then(|v| v.as_str())
                .unwrap_or("microvm-1")
                .to_string();
            let vcpu_count = params
                .get("vcpu")
                .and_then(|v| v.as_u64())
                .map(|n| n as u32)
                .unwrap_or(1);
            let mem_size_mib = params
                .get("mem_size_mib")
                .and_then(|v| v.as_u64())
                .map(|n| n as u32)
                .unwrap_or(256);
            let kernel_path = params
                .get("kernel_path")
                .and_then(|v| v.as_str())
                .unwrap_or("/vmlinux")
                .to_string();
            let rootfs_path = params
                .get("rootfs_path")
                .and_then(|v| v.as_str())
                .unwrap_or("/rootfs.ext4")
                .to_string();
            let boot_args = params
                .get("boot_args")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::FirecrackerSpawn {
                vm_id,
                vcpu_count,
                mem_size_mib,
                kernel_path,
                rootfs_path,
                boot_args,
                confirm,
            })
        }
        "firecracker.kill" => {
            let vm_id = params
                .get("vm_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::FirecrackerKill { vm_id, confirm })
        }
        "iso.catalog" => {
            let category = params
                .get("category")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Ok(Command::IsoCatalog { category })
        }
        "iso.list" => {
            let dir = params
                .get("dir")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Ok(Command::IsoList { dir })
        }
        "iso.verify" => {
            let path = params
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let expected_sha256 = params
                .get("expected_sha256")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Ok(Command::IsoVerify {
                path,
                expected_sha256,
            })
        }
        "iso.fetch" => {
            let opt_str = |k: &str| {
                params
                    .get(k)
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.to_string())
            };
            Ok(Command::IsoFetch {
                id: opt_str("id"),
                url: opt_str("url"),
                dest_dir: opt_str("dest_dir"),
                fido_script: opt_str("fido_script"),
                win_version: opt_str("win_version"),
                lang: opt_str("lang"),
                arch: opt_str("arch"),
                url_only: params
                    .get("url_only")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                confirm: params
                    .get("confirm")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            })
        }
        "iso.attach" => {
            let vm = params
                .get("vm")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let iso_path = params
                .get("iso_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let confirm = params
                .get("confirm")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(Command::IsoAttach {
                vm,
                iso_path,
                confirm,
            })
        }
        "qemu.probe" => Ok(Command::QemuProbe),
        "qemu.list" => Ok(Command::QemuList),
        "qemu.disk.create" => Ok(Command::QemuDiskCreate {
            name: pstr(params, "name"),
            size_gb: pu32(params, "size_gb").unwrap_or(20),
            confirm: pbool(params, "confirm"),
        }),
        "qemu.start" => {
            let opt = |k: &str| {
                params
                    .get(k)
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .map(String::from)
            };
            let ssh_port = pu32(params, "ssh_port").and_then(|v| u16::try_from(v).ok());
            Ok(Command::QemuStart {
                name: pstr(params, "name"),
                disk_path: opt("disk_path"),
                iso_path: opt("iso_path"),
                memory_mb: pu32(params, "memory_mb").unwrap_or(2048),
                cpus: pu32(params, "cpus").unwrap_or(2),
                ssh_port,
                enable_kvm: params
                    .get("enable_kvm")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
                confirm: pbool(params, "confirm"),
            })
        }
        "qemu.stop" => Ok(Command::QemuStop {
            name: pstr(params, "name"),
            confirm: pbool(params, "confirm"),
        }),
        _ => Err(format!("unknown command id '{id}'")),
    }
}
