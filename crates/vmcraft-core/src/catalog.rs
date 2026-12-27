//! ArtCraft command bus catalog and descriptor lookup extracted from `lib.rs`.

use serde_json::{json, Value};

pub fn commands_catalog() -> Value {
    json!([
        {
            "id": "status",
            "label": "App Status",
            "description": "Show vmcraft hypervisor presence, daemon state, and mutation policy",
            "params": {}
        },
        {
            "id": "vm.list",
            "label": "List Virtual Machines",
            "description": "List registered VirtualBox and Hyper-V virtual machines",
            "params": {
                "limit": "number (optional)"
            }
        },
        {
            "id": "vm.info",
            "label": "Virtual Machine Info",
            "description": "Retrieve comprehensive machine-readable hardware and state metadata for a VM",
            "params": {
                "vm": "string (name or uuid)"
            }
        },
        {
            "id": "vm.create",
            "label": "Create Virtual Machine",
            "description": "Provision and register a new VM with guest OS type and RAM allocation",
            "params": {
                "vm": "string",
                "ostype": "string (default: Ubuntu_64)",
                "memory_mb": "number (default: 4096)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "vm.start",
            "label": "Start Virtual Machine",
            "description": "Boot an existing virtual machine headless",
            "params": {
                "vm": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "vm.stop",
            "label": "Stop Virtual Machine",
            "description": "Power off or gracefully ACPI-shutdown a running VM",
            "params": {
                "vm": "string",
                "force": "boolean (default: false)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "vm.delete",
            "label": "Delete Virtual Machine",
            "description": "Unregister and permanently delete a virtual machine and its settings",
            "params": {
                "vm": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "snapshot.list",
            "label": "List Snapshots",
            "description": "List point-in-time snapshots and tree metadata for a virtual machine",
            "params": {
                "vm": "string"
            }
        },
        {
            "id": "snapshot.create",
            "label": "Take Snapshot",
            "description": "Create a live or offline named snapshot for a virtual machine",
            "params": {
                "vm": "string",
                "snap": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "snapshot.restore",
            "label": "Restore Snapshot",
            "description": "Revert virtual machine state back to a named snapshot",
            "params": {
                "vm": "string",
                "snap": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "snapshot.delete",
            "label": "Delete Snapshot",
            "description": "Purge and merge a snapshot from the snapshot tree",
            "params": {
                "vm": "string",
                "snap": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "network.list",
            "label": "List Host-Only Networks",
            "description": "List VirtualBox host-only networking interfaces and DHCP leases",
            "params": {}
        },
        {
            "id": "network.create",
            "label": "Create Host-Only Network",
            "description": "Create and configure a host-only interface with IP address and netmask",
            "params": {
                "ip": "string (default: 192.168.56.1)",
                "netmask": "string (default: 255.255.255.0)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "network.remove",
            "label": "Remove Host-Only Network",
            "description": "Remove a host-only network interface",
            "params": {
                "net": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "disk.list",
            "label": "List Virtual Disks",
            "description": "List registered VDI and VMDK hard disk images",
            "params": {}
        },
        {
            "id": "disk.create",
            "label": "Create Virtual Disk",
            "description": "Create a dynamically allocated .vdi virtual hard drive image",
            "params": {
                "path": "string",
                "size_gb": "number (default: 20)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "vm.shot",
            "label": "Capture Framebuffer Screenshot",
            "description": "Capture a real-time pixel framebuffer screenshot of a running VM to PNG",
            "params": {
                "vm": "string",
                "out": "string (path to output PNG)"
            }
        },
        {
            "id": "host.info",
            "label": "Host & Hypervisor Info",
            "description": "Query host capabilities, VirtualBox version, and supported guest OS templates",
            "params": {}
        },
        {
            "id": "sandbox.run",
            "label": "Run Ephemeral Sandbox",
            "description": "Execute isolated Python or PowerShell script with strict 30s timeout",
            "params": {
                "lang": "string (python|pwsh)",
                "code": "string"
            }
        },
        {
            "id": "vm.clone",
            "label": "Clone Virtual Machine",
            "description": "Clone a VirtualBox VM (full copy, or linked from a snapshot); the source is never modified",
            "params": {
                "vm": "string (source)",
                "new_name": "string",
                "snapshot": "string (optional)",
                "linked": "boolean (default: false; needs snapshot)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "vm.ip",
            "label": "Guest IP Address",
            "description": "Read the guest IPv4 reported by Guest Additions (NAT guests report an internal address; use vm.portforward)",
            "params": {
                "vm": "string"
            }
        },
        {
            "id": "vm.portforward",
            "label": "NAT Port Forward",
            "description": "Add or remove a NAT port forward bound to host loopback only (host ports 1024..65535)",
            "params": {
                "vm": "string",
                "action": "string (add|remove)",
                "name": "string (rule name)",
                "proto": "string (tcp|udp, default: tcp)",
                "host_port": "number (add only)",
                "guest_port": "number (add only)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "vm.configure",
            "label": "Configure Virtual Machine",
            "description": "Set CPUs, EFI firmware, TPM 2.0 and create and attach a new system disk on a powered-off VM (Windows 11 ready)",
            "params": {
                "vm": "string",
                "cpus": "number (optional, 1..64)",
                "efi": "boolean (default: false)",
                "tpm2": "boolean (default: false)",
                "disk_gb": "number (optional, 1..2048)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "hyperv.snapshot.list",
            "label": "List Hyper-V Checkpoints",
            "description": "List checkpoints of a Hyper-V virtual machine",
            "params": {
                "vm": "string"
            }
        },
        {
            "id": "hyperv.snapshot.create",
            "label": "Create Hyper-V Checkpoint",
            "description": "Create a named checkpoint of a Hyper-V virtual machine",
            "params": {
                "vm": "string",
                "snap": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "hyperv.snapshot.restore",
            "label": "Restore Hyper-V Checkpoint",
            "description": "Revert a Hyper-V virtual machine to a named checkpoint",
            "params": {
                "vm": "string",
                "snap": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "hyperv.snapshot.delete",
            "label": "Delete Hyper-V Checkpoint",
            "description": "Delete a named checkpoint of a Hyper-V virtual machine",
            "params": {
                "vm": "string",
                "snap": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "hyperv.exec",
            "label": "Hyper-V Guest Exec (PowerShell Direct)",
            "description": "Execute a command inside a running Hyper-V guest via PowerShell Direct",
            "params": {
                "vm": "string",
                "user": "string",
                "pass": "string",
                "exe": "string",
                "args": "array of strings (optional)",
                "timeout_secs": "integer (default: 60)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "hyperv.list",
            "label": "List Hyper-V Virtual Machines",
            "description": "Query native Windows Hyper-V virtual machines and current states",
            "params": {}
        },
        {
            "id": "hyperv.start",
            "label": "Start Hyper-V Virtual Machine",
            "description": "Boot a Hyper-V virtual machine",
            "params": {
                "vm": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "hyperv.stop",
            "label": "Stop Hyper-V Virtual Machine",
            "description": "Stop a running Hyper-V virtual machine",
            "params": {
                "vm": "string",
                "force": "boolean (default: false)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "airgap.set",
            "label": "Set Airgap Isolation",
            "description": "Enforce or release physical network disconnection, clipboard disable, and drag-and-drop block",
            "params": {
                "vm": "string",
                "disconnect": "boolean (default: true)"
            }
        },
        {
            "id": "guest.exec",
            "label": "Execute Inside Guest",
            "description": "Run a program inside the guest VM via Guest Additions",
            "params": {
                "vm": "string",
                "user": "string",
                "pass": "string",
                "exe": "string",
                "args": "array of strings",
                "timeout_secs": "number (default: 60)"
            }
        },
        {
            "id": "guest.copyto",
            "label": "Copy File to Guest",
            "description": "Copy a file from host system into guest virtual machine",
            "params": {
                "vm": "string",
                "user": "string",
                "pass": "string",
                "host_src": "string",
                "guest_dest": "string"
            }
        },
        {
            "id": "guest.copyfrom",
            "label": "Copy File from Guest",
            "description": "Extract a file from guest virtual machine back to host system",
            "params": {
                "vm": "string",
                "user": "string",
                "pass": "string",
                "guest_src": "string",
                "host_dest": "string"
            }
        },
        {
            "id": "pipeline.detonate",
            "label": "Detonate & Disassemble in Sandbox",
            "description": "Clean-room execution of keygen/untrusted binary under airgap, in-guest disassembler execution, clean artifact extraction, and auto-rollback",
            "params": {
                "vm": "string",
                "user": "string",
                "pass": "string",
                "keygen": "string (optional)",
                "target_binary": "string",
                "disassembler_exe": "string (default: ida64.exe)",
                "disassembler_args": "array of strings",
                "guest_output": "string",
                "host_output": "string",
                "screenshot": "string (optional)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "pipeline.naked_install",
            "label": "Naked Install Test",
            "description": "Automated clean-room consumer install test for repo on pristine Windows baseline",
            "params": {
                "repo": "string",
                "baseline_vm": "string (optional)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "firecracker.probe",
            "label": "Firecracker KVM Probe",
            "description": "Detect WSL2 /dev/kvm availability and Firecracker binary installation",
            "params": {}
        },
        {
            "id": "firecracker.list",
            "label": "List Firecracker Micro-VMs",
            "description": "List active Firecracker micro-VM processes and sockets in WSL2",
            "params": {}
        },
        {
            "id": "firecracker.spawn",
            "label": "Spawn Firecracker Micro-VM",
            "description": "Launch a sub-10ms ephemeral micro-VM with dedicated kernel and rootfs",
            "params": {
                "vm_id": "string",
                "vcpu": "number (default: 1)",
                "mem_size_mib": "number (default: 256)",
                "kernel_path": "string",
                "rootfs_path": "string",
                "boot_args": "string (optional)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "firecracker.kill",
            "label": "Kill Firecracker Micro-VM",
            "description": "Terminate a running Firecracker micro-VM instance by VM ID",
            "params": {
                "vm_id": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "iso.catalog",
            "label": "ISO Catalog",
            "description": "List curated Linux, UEFI Shell, and external-Fido Windows ISO download entries",
            "params": {
                "category": "string (optional: all|linux|uefi|windows)"
            }
        },
        {
            "id": "iso.list",
            "label": "List Local ISOs",
            "description": "Scan local ISO library directory (~/.vmcraft/isos or VMCRAFT_ISO_DIR)",
            "params": {
                "dir": "string (optional)"
            }
        },
        {
            "id": "iso.verify",
            "label": "Verify ISO SHA-256",
            "description": "Stream-hash a local ISO and verify against expected SHA-256 or .sha256 sidecar",
            "params": {
                "path": "string",
                "expected_sha256": "string (optional)"
            }
        },
        {
            "id": "iso.fetch",
            "label": "Fetch ISO Image",
            "description": "Download a Linux/UEFI ISO directly over HTTPS (or resolve Windows via external Fido.ps1 with 20h URL cache)",
            "params": {
                "id": "string (optional catalog id)",
                "url": "string (optional https:// URL)",
                "dest_dir": "string (optional)",
                "fido_script": "string (optional path to external Fido.ps1)",
                "win_version": "string (optional, e.g. 'Windows 11')",
                "lang": "string (optional)",
                "arch": "string (optional, default: x64)",
                "url_only": "boolean (default: false)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "iso.attach",
            "label": "Attach ISO to VM",
            "description": "Attach a local ISO image to a VirtualBox VM optical drive",
            "params": {
                "vm": "string",
                "iso_path": "string",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "qemu.probe",
            "label": "Probe QEMU / KVM",
            "description": "Detect qemu-system-x86_64, qemu-img, and Linux /dev/kvm availability",
            "params": {}
        },
        {
            "id": "qemu.list",
            "label": "List QEMU VMs",
            "description": "List .qcow2 VM images and running PID state in ~/.vmcraft/qemu",
            "params": {}
        },
        {
            "id": "qemu.disk.create",
            "label": "Create QEMU qcow2 Disk",
            "description": "Create a sparse .qcow2 virtual disk via qemu-img",
            "params": {
                "name": "string",
                "size_gb": "integer (1..2048, default: 20)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "qemu.start",
            "label": "Start QEMU / KVM VM",
            "description": "Launch a headless QEMU/KVM virtual machine with optional loopback SSH forward",
            "params": {
                "name": "string",
                "disk_path": "string (optional)",
                "iso_path": "string (optional)",
                "memory_mb": "integer (default: 2048)",
                "cpus": "integer (default: 2)",
                "ssh_port": "integer >= 1024 (optional)",
                "enable_kvm": "boolean (default: true)",
                "confirm": "boolean (default: false)"
            }
        },
        {
            "id": "qemu.stop",
            "label": "Stop QEMU VM",
            "description": "Terminate a running QEMU VM tracked by ~/.vmcraft/qemu/<name>.pid",
            "params": {
                "name": "string",
                "confirm": "boolean (default: false)"
            }
        }
    ])
}

pub fn describe_command(cmd_id: &str) -> Option<Value> {
    let clean = cmd_id.trim().trim_start_matches("vmcraft.");
    let catalog = commands_catalog();
    let arr = catalog.as_array()?;
    arr.iter()
        .find(|item| {
            item.get("id")
                .and_then(|v| v.as_str())
                .map(|id| id == clean || id == cmd_id.trim())
                .unwrap_or(false)
        })
        .cloned()
}
