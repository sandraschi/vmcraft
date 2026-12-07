# ArtCraft Command Bus, CLI & Dual-Aliased MCP Server

All 37 cataloged virtualization operations share one L1 Rust bus (`vmcraft-core`) exposed identically through `vmcraft-mcp` CLI subcommands and JSON-RPC stdio.

## MCP Server Configuration

```json
{
  "mcpServers": {
    "vmcraft": {
      "command": "D:/Dev/repos/vmcraft/target/release/vmcraft-mcp.exe",
      "args": ["mcp"]
    }
  }
}
```

## Tool Surface & Legacy Aliases

- **Lifecycle & Hyper-V**: `vmcraft.vm_*` (`vm_management`), `vmcraft.hyperv_*` (`hyperv_management`), `vmcraft.firecracker_*`.
- **Storage & Media**: `vmcraft.snapshot_*`, `vmcraft.network_*`, `vmcraft.disk_*`, `vmcraft.iso_*`, `vmcraft.vm_shot`.
- **Security & Pipelines**: `vmcraft.airgap_set`, `vmcraft.guest_*`, `vmcraft.pipeline_detonate`, `vmcraft.pipeline_naked_install`, `vmcraft.sandbox_run`.
- **Command Bus Introspection**: `vmcraft.commands`, `vmcraft.describe`, `vmcraft.run` (`commands --json`, `describe`, `run`, `batch`).
