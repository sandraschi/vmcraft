
## 2026-12-27 - v0.3.0 Release Build (NSIS + Portable + MCPB)
- **Commit**: `7ab414c` (tag `v0.3.0`)
- **Command**: `pwsh.exe -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -SkipGates` (`CARGO_NET_OFFLINE=true`)
- **Gates**: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace` (85 passed, 0 failed)
- **Smoke**: `vmcraft-app --smoke`, `vmcraft-mcp status`, `vmcraft-mcp mcp` initialize all passed
- **Artifacts staged in `dist/`**:
  - `vmcraft-app.exe` (22.5 MB)
  - `vmcraft-mcp.exe` (8.3 MB)
  - `vmcraft-0.3.0-setup.exe` (8.6 MB, NSIS)
  - `vmcraft-0.3.0-windows-x64-portable.zip`
  - `vmcraft-v0.3.0.mcpb` (3.0 MB, manifest validated)
  - `SHA256SUMS.txt`
- **Notes**: Zero build or packaging regressions.
