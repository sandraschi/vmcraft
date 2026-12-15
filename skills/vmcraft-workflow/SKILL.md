---
name: vmcraft-workflow
description: Operate VirtualBox, Hyper-V, and Firecracker VMs safely through vmcraft CLI and MCP tools, including snapshots, cloning, guest exec, clean-room detonation, and naked-PC testing.
---

# vmcraft Workflow Skill

Use `vmcraft-mcp` to inspect and control VirtualBox VMs, Windows Hyper-V VMs, Firecracker microVMs, host-only networks, virtual disks, and local ISOs.

## Safety Gate (Mutating Verbs)

Every mutating tool refuses execution unless `confirm: true` (or `--yes` on CLI, or `VMCRAFT_ALLOW_MUTATE=1` in the environment) is explicitly supplied. Always run read-only discovery tools first and ask for confirmation before starting, stopping, cloning, configuring, deleting, or detonating a VM.

## Core Inspection (Read-Only)

- `vmcraft.status` - Check hypervisor availability (`vbox_present`, `hyperv_present`).
- `vmcraft_vm_list` - List VirtualBox and Hyper-V virtual machines and states.
- `vmcraft_vm_info` - Show detailed VM configuration (`vm`).
- `vmcraft.vm_ip` - Query guest IPv4 address via VirtualBox Guest Additions or Hyper-V KVP (`vm`).
- `vmcraft_snapshot_list` - List VirtualBox snapshots (`vm`).
- `vmcraft.hyperv_snapshot_list` - List Hyper-V checkpoints (`vm`).
- `vmcraft_network_list` - List VirtualBox host-only networks.
- `vmcraft_disk_list` - List registered virtual disks.
- `vmcraft_host_info` - Show host CPU, RAM, and hypervisor facts.
- `vmcraft.iso_catalog`, `vmcraft.iso_list`, `vmcraft.iso_verify` - Browse and verify curated Linux, UEFI, and Windows ISOs.
- `vmcraft.commands`, `vmcraft.describe` - Inspect the full command bus catalog.

## VM Lifecycle & Configuration (Requires `confirm: true`)

- `vmcraft_vm_create`, `vmcraft_vm_start`, `vmcraft_vm_stop`, `vmcraft_vm_delete` - VirtualBox VM lifecycle.
- `vmcraft.vm_clone` - Full or linked clone from a snapshot (`vm`, `new_name`, `snapshot`, `linked`).
- `vmcraft.vm_portforward` - Add or delete NAT port-forwarding rules (`vm`, `action`, `name`, `proto`, `host_port`, `guest_port`).
- `vmcraft.vm_configure` - Set vCPUs, enable EFI/TPM 2.0, or grow primary disk (`vm`, `cpus`, `efi`, `tpm2`, `disk_gb`).
- `vmcraft_snapshot_create`, `vmcraft_snapshot_restore`, `vmcraft_snapshot_delete` - VirtualBox snapshot management.
- `vmcraft.hyperv_start`, `vmcraft.hyperv_stop` - Hyper-V VM power control.
- `vmcraft.hyperv_snapshot_create`, `vmcraft.hyperv_snapshot_restore`, `vmcraft.hyperv_snapshot_delete` - Hyper-V checkpoint management.
- `vmcraft.iso_fetch`, `vmcraft.iso_attach` - Fetch and attach optical ISO media.

## Guest Execution & Clean-Room Pipelines

- `vmcraft.guest_exec`, `vmcraft.guest_copyto`, `vmcraft.guest_copyfrom` - Run commands and transfer files inside VirtualBox guests via Guest Additions.
- `vmcraft.hyperv_guest_exec` - Run commands inside running Hyper-V guests via PowerShell Direct (`vm`, `user`, `pass`, `exe`, `args`).
- `vmcraft.airgap_set` - Sever virtual NICs and lock clipboard on a VM before untrusted analysis.
- `vmcraft.pipeline_detonate` - Airgapped untrusted-binary detonation, disassembly, artifact extraction, and snapshot rollback.
- `vmcraft.pipeline_naked_install` - Clean-room consumer install test against a baseline VM snapshot.
- `vmcraft_sandbox_run` - Ephemeral host script execution with a 30s timeout.

## Recommended Dogfooding Sequence (Linux VM Testing)

1. Run `vmcraft_vm_list` to confirm the baseline VM (for example `ubu-2404-lts`) and its state.
2. Run `vmcraft_snapshot_list` to verify a clean snapshot exists.
3. Restore the clean snapshot (`vmcraft_snapshot_restore`) or clone it (`vmcraft.vm_clone` with `linked: true`).
4. Start headless (`vmcraft_vm_start`), query its IP (`vmcraft.vm_ip`), and run build/test commands via `vmcraft.guest_exec`.
5. Capture a screenshot (`vmcraft_vm_shot`) if verifying GUI output, then stop the VM (`vmcraft_vm_stop`).
