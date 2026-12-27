# Handover - vmcraft (2026-12-27 21:12 CET)

- **Agent:** agy
- **Branch:** `master` (single trunk, clean)
- **Tag:** `v0.3.0` (`7ab414c`, artifacts staged in `dist/` and logged in `BUILD_LOG.md`)
- **Completed in this session (sequence 1 to 4 + UI polish):**
  1. **Cut `v0.3.0` release (`7ab414c`, tag `v0.3.0`)**: Bumped all 3 crates to `0.3.0`, updated `CHANGELOG_LATEST.md` / `CHANGELOG.md` / `README.md`, ran `scripts/release.ps1 -SkipGates` (`vmcraft-app.exe` 22.5 MB, `vmcraft-mcp.exe` 8.3 MB, `vmcraft-0.3.0-setup.exe` 8.6 MB NSIS, portable zip, `vmcraft-v0.3.0.mcpb` 3.0 MB, `SHA256SUMS.txt`; app/cli/MCP initialize smoke all passed).
  2. **Upgraded `craft-biz-ui` to `v0.3.11`, Chat Tool Loop & Luminous UI Polish (`926ecac`)**:
     - Added native multi-provider tool calling (`chat_turn_with_tools` for Ollama, OpenAI-compat, Gemini, Anthropic) in `vmcraft-core/src/llm.rs` + recorded-JSON tests.
     - Wired 6-round tool loop into `vmcraft-app/src/chat_ui.rs` (10 read-only tools auto-run + collapsible cards; 6 mutating tools show inline `Allow once` / `Deny` Confirm Card; `Tools: ON/OFF` toggle).
     - Upgraded Dashboard to `luminous_kpi_grid` (`HeroKpi` with clickthrough), wrapped Dashboard/VMs/Settings/Chat cards in `skin_card`, and added vector `status_led` indicators.
  3. **Modularized the 4 large source files (`41a9182`)**:
     - Extracted `crates/vmcraft-mcp/src/mcp_server.rs`
     - Extracted `crates/vmcraft-core/src/catalog.rs`, `parser.rs`, `hyperv.rs`
     - Extracted `crates/vmcraft-app/src/drain.rs`
  4. **Added QEMU/KVM provider (`a4bc806`)**:
     - Added `crates/vmcraft-core/src/qemu.rs` (`qemu_probe`, `qemu_list`, `qemu_disk_create`, `qemu_start`, `qemu_stop`) with `/dev/kvm` detection, loopback-only SSH forwarding (`>= 1024`), confirm gating, CLI `qemu ...`, MCP `vmcraft.qemu_*`, and unit tests.
- **Verification:** `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean (0 warnings), `cargo test --workspace` **88 passed, 0 failed** (`64 core + 15 mcp + 9 app`), `vmcraft-app --smoke` passing.
- **Deliberately not done:**
  - Uploading `dist/` assets to a GitHub Release via `gh release create` (left for `scripts/release.ps1 -Publish` when ready to cut `v0.3.0` or `v0.3.1` with the new QEMU + Chat tool loop + UI polish included).
  - macOS Virtualization.framework provider.
- **Next step:** Run `pwsh.exe -File scripts/release.ps1 -Publish` (or bump to `v0.3.1` first to include QEMU/KVM + Chat tool loop + luminous UI polish in the published GitHub release).
