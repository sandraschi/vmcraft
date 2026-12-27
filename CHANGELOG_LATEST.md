## 0.3.0 - 2026-12-27

Major CLI/MCP parity, Hyper-V PowerShell Direct, Fleet UI Standards (`craft-biz-ui` skins + 7-locale i18n + Settings), Bundled Skills, and In-App Chat Dock release of `vmcraft`.

### Highlights
- **Full CLI & MCP Parity (`vmcraft-mcp`)**: Added dedicated CLI subcommands (`vm clone|ip|portforward|configure`, `hyperv snapshot list|create|restore|delete`, `hyperv exec`, `skills list|show|export`) and named MCP tools (`vmcraft.vm_clone`, `vmcraft.vm_ip`, `vmcraft.vm_portforward`, `vmcraft.vm_configure`, `vmcraft.hyperv_snapshot_*`, `vmcraft.hyperv_guest_exec`, `vmcraft_skill_read`), plus MCP `protocolVersion` negotiation on `initialize`.
- **Hyper-V Checkpoints & PowerShell Direct Guest Exec (`vmcraft-core`)**: Implemented Hyper-V checkpoint management and `hyperv_guest_exec` (`Invoke-Command -VMName`) with safe single-quote escaping, newline/NUL injection rejection, confirm gating, and unit tests.
- **`craft-biz-ui` Skins, 7-Locale i18n & Dedicated Settings Page (`vmcraft-app`)**: Adopted `craft-biz-ui` (`v0.3.6`) with 11 studio palettes, 5 card decorations, 7 backdrops, Daylight toggle, 7 fleet locales (`en/de/fr/es/ja/ko/zh`), and a dedicated `Settings` page (`Ctrl+,`) featuring live local Ollama/LM Studio discovery, Gemini/OpenAI/OpenRouter/Groq/Anthropic/BYOK configuration, `Test Connection`, and an Agentic DE Coop (MCP) card.
- **Bundled Agent Skills & In-App Chat Dock**: Embedded `skills/vmcraft-workflow/SKILL.md` served via MCP `resources/list` + `resources/read` (`skill://vmcraft-workflow/SKILL.md`), `vmcraft_skill_read`, CLI `skills list|show|export`, `Help -> Bundled Skills`, and the bounded right-dock Chat panel (`Window -> Chat`, `Ctrl+J`).
- **Verification**: 85 workspace tests passing (`61 core + 15 mcp + 9 app`), `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cargo fmt --all --check` clean, `vmcraft-app --smoke` passing.
