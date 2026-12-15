# ArtCraft Command Bus, CLI & Dual-Aliased MCP Server

All 46 cataloged virtualization operations share one L1 Rust bus (`vmcraft-core`) exposed identically through `vmcraft-mcp` CLI subcommands and JSON-RPC stdio, alongside MCP `resources/list` + `resources/read` for bundled skills.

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
- **Provisioning & Hyper-V Checkpoints / Guest Exec** (dedicated CLI subcommands, named MCP tools, and `vmcraft.run`): `vmcraft.vm_clone` (`vm clone`), `vmcraft.vm_ip` (`vm ip`), `vmcraft.vm_portforward` (`vm portforward`), `vmcraft.vm_configure` (`vm configure`), `vmcraft.hyperv_snapshot_list|create|restore|delete` (`hyperv snapshot list|create|restore|delete`), and `vmcraft.hyperv_guest_exec` (`hyperv exec`, PowerShell Direct). Mutating verbs need `confirm` / `--yes`. Example: `vmcraft-mcp vm portforward --vm dev --action add --name ssh --host-port 2222 --guest-port 22 --yes`.
- **Bundled Skills**: MCP `resources/list` + `resources/read` (`skill://vmcraft-workflow/SKILL.md`), `vmcraft_skill_read`, and CLI `vmcraft-mcp skills list|show|export`.
- **Security & Pipelines**: `vmcraft.airgap_set`, `vmcraft.guest_*`, `vmcraft.pipeline_detonate`, `vmcraft.pipeline_naked_install`, `vmcraft.sandbox_run`.
- **Command Bus Introspection**: `vmcraft.commands`, `vmcraft.describe`, `vmcraft.run` (`commands --json`, `describe`, `run`, `batch`).
