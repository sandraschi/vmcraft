# Clean-Room Detonation, Airgap Isolation & Ephemeral Sandbox

VMCraft provides hardware-level airgap controls and automated rollback pipelines for safe analysis and clean-room testing.

## Airgap & Guest Control

- **Airgap Toggle (`airgap_set`)**: Disables VirtualBox NIC link state, shared clipboard, and drag-and-drop at the hypervisor boundary.
- **Guest Orchestration**: Run commands and transfer files inside running guests via VirtualBox Guest Additions (`guest_exec`, `guest_copyto`, `guest_copyfrom`).

## Clean-Room Detonation & Naked-PC Install Verification

- **Detonate Pipeline (`pipeline_detonate`)**: Automated snapshotting, isolated execution under hardware airgap, in-guest disassembly, non-executable artifact extraction, and automatic rollback.
- **Naked-PC Install (`pipeline_naked_install`)**: Verifies consumer installers against a clean baseline VM snapshot.
- **Ephemeral Sandbox (`sandbox_run`)**: Safe 30-second local subprocess runner for Python and PowerShell with formatted stdout/stderr output.
