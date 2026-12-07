# ISO Library, Snapshots, Networks, Disks & Framebuffer Shots

Manage guest media, point-in-time checkpoints, virtual disks, and live VM screenshots from one workspace.

## Curated Linux, UEFI & External-Fido ISO Library

- **ISOs Page**: Curated catalog of Alpine, Ubuntu, Debian, Fedora, Arch, and UEFI Shell 2.2 (Release/Debug), plus optional external `Fido.ps1` Windows URL resolution with 20h cache (GPLv3 code is never bundled).
- **Verified Downloads**: Streaming HTTPS fetcher (`iso_fetch`) with SHA-256 sidecar verification (`iso_verify`) and one-click optical attach (`iso_attach`) to the selected VirtualBox VM.

## Snapshots, Storage, Networking & Live Framebuffer

- **Snapshots**: Point-in-time snapshot listing with one-click `Restore` and `Delete` (`snapshot_*`).
- **Disks & Networks**: `.vdi` disk inspection and provisioning (`disk_*`) plus VirtualBox host-only network management (`network_*`).
- **Shot Page**: Captures live VM framebuffer screenshots (`vm_shot`) with in-app PNG preview.
