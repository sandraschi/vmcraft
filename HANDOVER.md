# Handover - vmcraft

- **Date:** 2026-12-15
- **Branch:** `master`
- **Last completed work:** Full CLI & MCP parity for all 8 provisioning/Hyper-V snapshot verbs, Hyper-V PowerShell Direct guest exec (`hyperv.exec` / `vmcraft.hyperv_guest_exec`), `craft-biz-ui` 11-skin engine + 7-locale i18n, dedicated `Settings` page (`Ctrl+,`) with live Ollama/LM Studio discovery and Agentic DE Coop card, bundled `skills/vmcraft-workflow/SKILL.md` (MCP `resources/list` + `resources/read` + `vmcraft_skill_read` + CLI `skills list|show|export` + `Help -> Bundled Skills`), in-app Chat right-dock (`Ctrl+J`), and `pages_vms.rs` extraction.
- **Verification:** 84 workspace tests passing (`61 core + 14 mcp + 9 app`), `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `vmcraft-app --smoke` passing.
- **Linux Dogfooding VM:** `ubu-2404-lts` (VirtualBox) is powered off with clean snapshot `clean-desktop-2026-11-22` (`user`/`user`).
- **Deliberately not done yet:**
  - Live end-to-end Hyper-V guest exec test against a Windows Hyper-V guest (only Linux Podman Hyper-V VM present on Goliath).
  - QEMU/KVM and macOS Virtualization.framework providers.
  - Native tool-calling loop inside the in-app Chat dock (v1 uses preprompt grounding + View Prompt + cloud privacy guard).
  - Tagging `v0.3.0` release (left for explicit user go-ahead).
- **Next step:** Tag and publish `v0.3.0` via `pwsh.exe -File scripts/release.ps1` once ready, or exercise live Windows Hyper-V guest exec / QEMU provider.
