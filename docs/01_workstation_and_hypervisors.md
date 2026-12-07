# Multi-Hypervisor Workstation (`vmcraft-app`)

VMCraft is a pure-Rust virtualization workstation unifying VirtualBox 7+, Windows Hyper-V, and Firecracker KVM Micro-VMs (via WSL2) behind one `Command::dispatch` bus.

![VMCraft Workstation](screenshots/01_vmcraft_workstation.png)

## 12-Tab Desktop Studio

- **Dashboard**: 4 live KPI cards (`Total VMs`, `Running Now`, `Selected Target`, `Quick Jump`), filterable VM table (`All`, `Running`, `VirtualBox`, `Hyper-V`), and `Recent Activity` feed.
- **VMs Page**: Quick target selector, VM provisioning form, parsed `Selected VM Details` grid, and in-GUI **Guest Runner & Clean-Room Linux Craft Test** (`guest_exec`, `pipeline_naked_install`).
- **Standard Craft Shell**: Top menu bar, `Ctrl+K` Command Palette, `F1` Keyboard Shortcuts, 7-tab Help Center (`HELP.md`), high-contrast Dark & Light themes, and `Ctrl+Wheel` zoom.

## Supported Hypervisors

- **VirtualBox 7+**: Full lifecycle (`vm_list`, `vm_info`, `vm_create`, `vm_start`, `vm_stop`, `vm_delete`) with mutating ops gated behind `--yes` / `VMCRAFT_ALLOW_MUTATE=1`.
- **Hyper-V (Windows)**: CIM discovery and start/stop (`hyperv_list`, `hyperv_start`, `hyperv_stop`).
- **Firecracker KVM Micro-VMs**: Windows-host WSL2 bridge (`firecracker_probe`, `firecracker_list`, `firecracker_spawn`, `firecracker_kill`).
