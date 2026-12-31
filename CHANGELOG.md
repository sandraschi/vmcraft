# Changelog - vmcraft

## [0.4.0] - 2026-12-31

- New: QEMU virtual machines: find, list, create disks, start and stop.
- New: the chat can use the VM tools. It asks before anything that changes a machine.
- Shared window library updated to craft-biz v0.3.13.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.

- **Upgrade & UI Polish (`926ecac`)**: Bumped `craft-biz-ui` to `v0.3.11`; replaced plain Dashboard KPI cards and static frames with `craft_biz_ui::skins::luminous_kpi_grid`, `skin_card` (DropShadow/NeonGlow/OrnateDoubleBorder/LcarsBracket), and vector `status_led` indicators across Dashboard, VMs, Settings, Chat, and status bar.
- **Native Chat Tool-Calling Loop (`926ecac`)**: Added multi-provider tool calling (`chat_turn_with_tools` for Ollama, OpenAI-compat, Google Gemini, Anthropic; up to 6 rounds) with direct execution for 10 read-only tools, inline `Allow once` / `Deny` Confirm Cards for 6 mutating tools, collapsible tool result cards, and a `Tools: ON/OFF` toggle.
- **Modularization (`41a9182`)**: Extracted `crates/vmcraft-mcp/src/mcp_server.rs`, `crates/vmcraft-core/src/catalog.rs`, `crates/vmcraft-core/src/parser.rs`, `crates/vmcraft-core/src/hyperv.rs`, and `crates/vmcraft-app/src/drain.rs`.
- **QEMU/KVM Provider (`a4bc806`)**: Added `crates/vmcraft-core/src/qemu.rs` (`qemu.probe`, `qemu.list`, `qemu.disk.create`, `qemu.start`, `qemu.stop`) with `/dev/kvm` detection, loopback-only SSH forwarding, confirm gating, CLI `qemu ...`, MCP `vmcraft.qemu_*`, and unit tests (88 workspace tests passing).

## [2026-12-27] v0.3.0 - Full CLI/MCP parity, Hyper-V Guest Exec, Skins/i18n/Settings, Bundled Skills & Chat Dock
- **MCP Protocol Negotiation**: `initialize` now negotiates `protocolVersion` with the client instead of hardcoding `2026-07-28`; bumped `craft-biz-ui` to `v0.3.6`; scrubbed remaining em dashes across the repo.
- **CLI & MCP Parity (`vmcraft-mcp`)**: Added dedicated CLI subcommands (`vm clone|ip|portforward|configure`, `hyperv snapshot list|create|restore|delete`, `hyperv exec`, `skills list|show|export`) and named MCP tools (`vmcraft.vm_clone`, `vmcraft.vm_ip`, `vmcraft.vm_portforward`, `vmcraft.vm_configure`, `vmcraft.hyperv_snapshot_list|create|restore|delete`, `vmcraft.hyperv_guest_exec`, `vmcraft_skill_read`).
- **Hyper-V Guest Exec (`vmcraft-core`)**: Added PowerShell Direct execution (`hyperv_guest_exec` / `Invoke-Command -VMName`) with safe single-quote escaping, newline/NUL injection rejection, confirm gating, and unit tests.
- **Skins, 7-Locale i18n & Dedicated Settings Page (`vmcraft-app`)**: Adopted `craft-biz-ui` (`v0.3.3`, `default-features = false`) for 11 studio palettes, 5 card decorations, 7 animated backdrops, Daylight toggle, and 7 fleet locales (`en/de/fr/es/ja/ko/zh`) persisted under `%LOCALAPPDATA%\vmcraft\`. Added full-window `Settings` page (`Ctrl+,`) with Appearance & Skins, Language, LLM live local discovery (Ollama `/api/tags` + `/api/ps`, LM Studio `/v1/models`), Gemini/OpenAI/OpenRouter/Groq/Anthropic/BYOK configuration, `Test Connection`, and an Agentic DE Coop (MCP) card.
- **Bundled Skills & In-App Chat Dock**: Added `skills/vmcraft-workflow/SKILL.md` embedded via `include_str!`, advertised MCP `resources` capability with `resources/list` and `resources/read` (`-32002` for unknown URIs), added `Help -> Bundled Skills`, and added a bounded right-dock Chat panel (`Window -> Chat`, `Ctrl+J`) grounded in the bundled skill + live VM status with prompt preview, cloud privacy confirm, real error display, and optional JSONL transcripts.
- **Modularization & Verification**: Extracted `pages_vms.rs`, `settings_ui.rs`, and `chat_ui.rs` from `app.rs`. All 84 workspace tests pass (`61 core + 14 mcp + 9 app`), `clippy --all-targets --all-features -- -D warnings` is clean, and `vmcraft-app --smoke` passes.

## [2026-12-13] Unreleased - Provisioning gap verbs (clone, IP, port-forward, configure, Hyper-V checkpoints)
- **New command-bus verbs** (reachable over CLI `run --cmd` and MCP `vmcraft.run`; listed by `commands --json`): `vm.clone` (full or linked, optional source snapshot), `vm.ip` (guest IPv4 via Guest Additions), `vm.portforward` (NAT add/remove, binds 127.0.0.1, refuses host ports below 1024), `vm.configure` (cpus, EFI, TPM 2.0, new disk next to the VM settings file), `hyperv.snapshot.list|create|restore|delete` (Hyper-V checkpoints via PowerShell).
- All new mutating verbs require `confirm` / `--yes` / `VMCRAFT_ALLOW_MUTATE=1`, like the existing ones.
- **Fix**: `run_vbox` retried a failed VBoxManage command on the next candidate path and kept only the last error, so real failures (for example a clone onto an existing name) were reported as `spawn VBoxManage: program not found`, and a mutating command could run twice. It now moves to the next candidate only when the process cannot be spawned and returns a real VBoxManage error as is.
- Raised `recursion_limit` to 512 in `vmcraft-core` because the command catalog `json!` literal outgrew the default.
- Verified live on VirtualBox 7.2.22 with throwaway `vmcraft-gaptest*` VMs (create, configure, clone, port-forward add/remove, IP error path, delete); existing VMs untouched. Hyper-V checkpoint verbs are covered by unit tests and the confirm gate only, since the sole Hyper-V VM here is a Linux Podman machine.
- Not done: Hyper-V guest exec (PowerShell Direct) and named MCP tool aliases for the new verbs.

## [2026-12-04] v0.2.0 - ISO Library & Fetcher, Live VM State, Modular UI & 60 Tests
- **ISO Library & Fetcher**: Added `crates/vmcraft-core/src/iso.rs` (Linux/UEFI/Fido catalog, HTTPS download, SHA-256 verification, VM optical attach), 5 CLI/MCP tools (`vmcraft.iso_*`), and the `ISOs` tab (`iso_ui.rs`).
- **Live VM State & Dashboard**: `vm_list` queries `VBoxManage list runningvms` for live `running`/`off` state; added 4 Dashboard KPI cards, VM search/filter chips, `Recent Activity` feed, in-GUI Guest Runner & Clean-Room Linux Craft Test card, and theme-aware Dark/Light `Palette`.
- **Modularization & Hygiene**: Extracted `theme.rs`, `parsers.rs`, `pages_infra.rs`, `pages_ops.rs`, `modals.rs`, and `help_ui.rs` from `app.rs`; removed unused `serde_yaml`/`keyring` deps and moved `uuid` to `[dev-dependencies]`; updated MCP protocol to `2026-07-28`; fixed PS 5.1 `start.ps1` module loading.
- **Verification**: 60 workspace tests passing, `clippy -D warnings` clean, `fmt --check` clean, CI green on Windows and Linux.

## [2026-11-24] Unreleased (post-v0.1.0)
- L1 (`vmcraft-core`):
  - `vm_list` now queries `VBoxManage list runningvms` alongside `list vms` and attaches live `state: "running" | "off"` to every VirtualBox VM.
  - Updated MCP protocol version string to `2026-07-28`.
- L3 (`vmcraft-app`):
  - Added 4 Dashboard KPI cards (`Total VMs`, `Running Now`, `Selected Target`, `Quick Jump`), VM search + filter chips (`All`, `Running`, `VirtualBox`, `Hyper-V`), live `RUNNING` / `STOPPED` status pills, and a human-readable `Recent Activity` feed.
  - Added in-GUI **Guest Runner & Clean-Room Linux Craft Test** card in `VMs` (`GuestExec` + `PipelineNakedInstall`).
  - Added theme-aware `Palette` for Dark and Light modes, rounded card frames, and removed all hardcoded light-on-light text colors.

## [2026-11-22] v0.1.0 - Standard Craft UI, Real Naked Install Pipeline, CI & 54 Tests
- Published GitHub release `v0.1.0` (plain exes, NSIS installer, portable zip, `.mcpb`, `SHA256SUMS.txt`).
- Added `CRAFT_MENU_BAR_STANDARD.md` top menu bar (`Session`, `Edit`, `View`, `Command`, `Window`, `Help` with `switch_on_hover`), hideable tab bar (`View -> Show Tab Bar` / `Ctrl+B`), switchable status bar (`View -> Status Bar -> Bottom/Top/Off`), `Ctrl+K` Command Palette, `F1` Keyboard Shortcuts modal, Licenses/About modals, 7-tab Help Center, and `HELP.md`.
- Replaced raw JSON dumps in `VMs`, `Network`, `Disks`, `Shot`, and `Swarm` with structured tables, parsed `Selected VM Details`, and collapsible raw JSON output.
- Replaced fake `Page::Swarm` grid with live `FirecrackerProbe` and `FirecrackerList` process state.
- Wired `pipeline_naked_install` to real VirtualBox snapshot restore + headless start + `guestcontrol` execution + rollback, and fixed `parse_command` normalization for `pipeline.naked.install`.
- Fixed `Sandbox` (`python`/`py`/`python3` fallback, `powershell.exe -File`, language selector, and `sandbox_output` formatting).
- Added `.github/workflows/ci.yml` (`windows-latest` + `ubuntu-latest`) and expanded workspace tests to 54 passing.

## [2026-11-10] v1.1.0 Firecracker Micro-VM KVM Provider & Sub-10ms Agent Isolation
- L1 (`vmcraft-core`):
  - Added `firecracker` provider module (`crates/vmcraft-core/src/firecracker.rs`):
    - `firecracker_probe`: Probes WSL2 environment for `/dev/kvm` hardware acceleration and `firecracker` binary presence.
    - `firecracker_list`: Inspects running Firecracker micro-VM processes and UNIX domain sockets.
    - `firecracker_spawn`: Bootstraps sub-10ms ephemeral micro-VMs with dedicated guest kernel (`vmlinux`) and `rootfs.ext4` via Unix domain socket REST API.
    - `firecracker_kill`: Forcefully terminates micro-VM instances and purges domain sockets.
  - Command Bus: Registered `firecracker.probe`, `firecracker.list`, `firecracker.spawn`, `firecracker.kill` (32 operations cataloged).
- L2 (`vmcraft-mcp`):
  - CLI: Added `firecracker probe`, `firecracker list`, `firecracker spawn`, `firecracker kill` subcommands.
  - MCP Tools: Added `vmcraft.firecracker_probe`, `vmcraft.firecracker_list`, `vmcraft.firecracker_spawn`, `vmcraft.firecracker_kill`.
  - Mutating confirmation: All micro-VM spawn/kill operations safely gated behind `--yes` / `VMCRAFT_ALLOW_MUTATE=1`.
- L3 (`vmcraft-app`):
  - Visual overhaul: Cyberpunk Slate-950 high-contrast palette, vector theme toggle (sun/moon), glowing status badge pills, persistent airgap status banner.
  - Disassembly Studio: 2-column split-view in Detonate tab with direct `.asm` code viewer and host output loader.
- Gates:
  - Clippy: 0 warnings, zero unwraps/panics (`-D warnings`).
  - Tests: 32 tests passing (`23 core + 7 mcp + 2 app`).
  - Smoke: `vmcraft-app --smoke` passing.
  - Live probe on Goliath: `kvm_available: true`, `host_mode: wsl2_kvm`.

## [2026-11-10] v1.0.0 Tier-4 Clean-Room Detonation Pipeline & Airgap Isolation
- L1 (`vmcraft-core`):
  - Airgap Engine (`airgap_set`): Disconnects all virtual network adapter link cables in real-time (`setlinkstate1..4 off`), disables shared clipboard (`clipboard mode disabled`), and blocks drag-and-drop (`draganddrop disabled`).
  - Guest Control Execution: Added `guest_exec` (`VBoxManage guestcontrol run`), `guest_copyto` (`guestcontrol copyto`), and `guest_copyfrom` (`guestcontrol copyfrom`) for direct guest orchestration without network shares.
  - Reverse-Engineering Detonation Workflow (`pipeline_detonate`):
    - Automates clean-room detonation for untrusted patchers/keygens (e.g., IDA Pro keygen).
    - 1. Takes pre-detonation snapshot `craft-detonate-<ts>`.
    - 2. Powers on VM headlessly and settles guest additions.
    - 3. Hard severs virtual network link cables, clipboard, and drag-and-drop before any payload execution.
    - 4. Copies untrusted keygen/patcher into guest and detonates payload.
    - 5. Injects user-specified target binary into the guest.
    - 6. Executes the potentially tainted disassembler (`ida64.exe` batch mode) *strictly inside* the air-gapped guest.
    - 7. Extracts only safe disassembly output (`.asm` / text artifacts) back to the host.
    - 8. Captures post-analysis screenshot for inspection.
    - 9. RAII unconditional nuke: Powers down guest and rolls back VM state to pristine pre-detonation snapshot.
  - Consumer Naked Install Verification (`pipeline_naked_install`):
    - Clones/tests target repository in a pristine Windows baseline VM to verify zero-dependency consumer install experiences.
  - Command Bus: Registered `airgap.set`, `guest.exec`, `guest.copyto`, `guest.copyfrom`, `pipeline.detonate`, `pipeline.naked_install` (28 commands total in catalog).
- L2 (`vmcraft-mcp`):
  - CLI Subcommands: Added `pipeline detonate`, `pipeline naked-test`, `airgap`, and `guest` subcommands.
  - MCP Tools: Added `vmcraft.pipeline_detonate`, `vmcraft.pipeline_naked_install`, `vmcraft.airgap_set`, `vmcraft.guest_exec`, `vmcraft.guest_copyto`, and `vmcraft.guest_copyfrom`.
  - Safety Gates: Enforced `--yes` / `VMCRAFT_ALLOW_MUTATE=1` confirmation for all detonation, airgap, and guest operations.
- L3 (`vmcraft-app`):
  - Added **Detonate Tab** (10th tab in desktop app):
    - Interactive clean-room detonation studio.
    - Live target VM selection, guest credentials, keygen path, target binary, disassembler executable, and guest/host output paths.
    - Direct buttons for "💥 Detonate & Disassemble in Airgap", "✂ Sever Network Link", "🔌 Reconnect Network", and "🚨 Emergency Nuke & Rollback".
- Gates:
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`: 0 warnings, zero unwraps/panics.
  - `cargo test --workspace`: 30 passed (21 core + 7 mcp + 2 app).
  - `cargo fmt --check`: clean.
  - Smoke binary passes in debug and release.

## [2026-11-10] v0.3.0 Tier-3 ArtCraft command bus and multi-hypervisor workstation
- L1 (`vmcraft-core`):
  - ArtCraft Command Bus: Added `commands_catalog()` (22 commands), `describe_command(id)`, and `parse_command(id, params)` conforming to `mcp-central-docs/standards/rust-artcraft/CRAFT_COMMAND_BUS.md`.
  - Multi-Hypervisor: Added native Windows Hyper-V integration (`hyperv_probe`, `hyperv_list`, `hyperv_start`, `hyperv_stop`) via PowerShell CIM querying without requiring external modules.
  - Multi-Hypervisor VM list: Aggregates both VirtualBox and Hyper-V machines with explicit provider tags (`virtualbox` vs `hyperv`).
  - Structured Snapshots: Parsed machine-readable snapshot hierarchy into structured records `[{name, uuid, description}]`.
- L2 (`vmcraft-mcp`):
  - CLI Command Bus: Added `commands --json`, `describe <id>`, `run --cmd <id> [--params <json>]`, and `batch --script <file>` subcommands.
  - CLI Hyper-V: Added `hyperv list|start|stop` subcommands with `--yes` safety confirmation.
  - MCP Tools: Added `vmcraft.commands`, `vmcraft.describe`, `vmcraft.run`, `vmcraft.hyperv_list`, `vmcraft.hyperv_start`, `vmcraft.hyperv_stop`, and backward-compatible `hyperv_management` routing.
- L3 (`vmcraft-app`):
  - Added Commands Bus Tab: Interactive registry browser and in-app command dispatcher.
  - Multi-Hypervisor Dashboard: VM table renders provider badges (`VirtualBox` in amber, `Hyper-V` in cyan) with provider-specific start/stop/info actions.
  - Top Bar Status: Displays presence and health of both VirtualBox and Hyper-V hypervisors.
  - Snapshots Tab: Structured interactive table with direct Restore and Delete buttons per snapshot.
  - Shot Tab: In-app framebuffer viewer using `image` decoding to render live guest screenshots directly inside the GUI without external viewers.
- Cleanups:
  - Removed stale installer NSIS configuration per ArtCraft application standard (no NSIS bundle required).
- Gates:
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`: 0 warnings, zero unwraps/panics.
  - `cargo test --workspace`: 27 passed (19 core + 6 mcp + 2 app).
  - `cargo fmt --check`: clean.
  - Smoke binary passes in debug and release.

## [2026-11-10] v0.2.1 Fix startup freeze and auto-load VM list in L3 workstation app
- L3: Non-blocking async channels (`mpsc::channel`) decoupled from egui UI loop, eliminating thread blocks from synchronous `block_on`.
- L3: Auto-refresh on startup immediately queries `vmcraft.status`, `vmcraft.vm_list`, and `vmcraft.host_info`, ending the "stuck in starting… with empty VM list" condition.
- L3: Full interactive VM table on Dashboard with instant Select/Info/Start/Stop controls and quick VM selector on the VMs page.
- L1: `vboxmanage_candidates` checks `C:\Program Files\Oracle\VirtualBox\VBoxManage.exe` existence first before falling back to PATH, avoiding process spawning delays.
- Gates: `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cargo test --workspace` 25 passed, `cargo fmt --check` clean.

## [2026-11-08] v0.2.0 Tier-2 mutating verbs + full L3 pages
- L1: `vm create|start|stop|delete`, `snapshot create|restore|delete`, `network create|remove` (hostonlyif), `disk list|create (.vdi)`, `vm shot` (screenshotpng + PNG IHDR validate), all mutating behind `confirm || VMCRAFT_ALLOW_MUTATE=1`, strict name/IP/path validators, injection tests.
- L2: CLI `--yes` on every mutating verb (`vm/network/snapshot/disk`), new `disk` + `shot` tops, 19 MCP tools, dual aliases (`vmcraft.*` + legacy portmanteaus), `mutate_without_confirm_is_refused` test.
- L3: 8 pages (Dashboard, VMs, Snapshots, Network, Disks, Shot, Sandbox, Help) + mutate checkbox (= --yes), `--smoke` ok.
- Bug bounty: `network list` used wrong verb `hostonlynets` (down receipt on Goliath); fixed to `hostonlyifs` → `status:ok`, caught by live Oracle, locked by real output.
- Gates: clippy clean, `cargo test --workspace` 23 passed (19 core + 4 mcp), fmt clean.
- Live Oracle Goliath: 3 VMs, real snapshot `clean-desktop-2026-10-10` on ubu-2404-lts, real VDI list, `vm start` without `--yes` correctly refused (no VM touched), `shot` on stopped VM errors gracefully.

## [2026-11-08] v0.1.0 Tier-1 skeleton
- Workspace stamp (Phase 0/1): kernel from `rust-devices-mcp`, `vmcraft-core/mcp/app` crates.
- L1 `Command::dispatch`: status, vm list/info, snapshot list, network list, host info, sandbox run (python/pwsh, 30s timeout).
- L2 `vmcraft-mcp`: CLI `--json` + `mcp` stdio (pure JSON-RPC), dual aliases (`vmcraft.*` + legacy `vm_management`/`snapshot_management`/`network_management`/`system_management`/`sandbox_management`).
- L3 `vmcraft-app`: Tier-1 egui shell (status, vm list/info, host info, sandbox runner), `--smoke` ok.
- Gates: `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cargo test --workspace` 18 passed, `cargo fmt --check` clean.
- Live Oracle 2026-11-08 Goliath: `vbox_present:true`, `vm list` 3 VMs (win11-automated, ubu-2404-lts, batocera-clean), MCP `initialize` ok.
