## 0.2.0 - 2026-12-04

Feature & workstation polish release of `vmcraft` (L1 `vmcraft-core`, L2 `vmcraft-mcp` CLI + stdio MCP, L3 `vmcraft-app` egui desktop workstation).

### Highlights
- **Linux / UEFI / Fido ISO Library & Fetcher**: New `iso` engine (`vmcraft-core/src/iso.rs`), 5 CLI/MCP commands (`iso catalog|list|verify|fetch|attach`), SHA-256 verification, and a dedicated `ISOs` desktop tab (`iso_ui.rs`).
- **Live VM State & Dashboard Polish**: `vm_list` queries `VBoxManage list runningvms` for live `RUNNING` / `STOPPED` pills; added 4 KPI summary cards, VM search + filter chips (`All`, `Running`, `VirtualBox`, `Hyper-V`), readable `Recent Activity` feed, and theme-aware Dark/Light `Palette` with zero light-on-light contrast issues.
- **In-GUI Guest Runner & Clean-Room Linux Craft Test**: Run `guest_exec` commands and `pipeline_naked_install` tests directly from the `VMs` tab.
- **Modular App Architecture & Help Center**: Extracted `theme.rs`, `parsers.rs`, `pages_infra.rs`, `pages_ops.rs`, `modals.rs`, `iso_ui.rs`, and `help_ui.rs` from `app.rs`; added crate sub-READMEs and PowerShell 5.1 `start.ps1` fix; updated MCP protocol version to `2026-07-28`.
- **Verification**: 60 workspace tests passing (`9` app + `40` core + `11` mcp), `cargo clippy -- -D warnings` clean (zero warnings), `cargo fmt --check` clean, GitHub Actions CI green on Windows and Linux.
