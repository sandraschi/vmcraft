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
- **Provisioning** (via `vmcraft.run` / `run --cmd`, params as JSON): `vm.clone` (`vm`, `new_name`, optional `snapshot`, `linked`), `vm.ip` (`vm`), `vm.portforward` (`vm`, `action` add|remove, `name`, `proto`, `host_port`, `guest_port`), `vm.configure` (`vm`, optional `cpus`, `efi`, `tpm2`, `disk_gb`), `hyperv.snapshot.list|create|restore|delete` (`vm`, `snap`). Mutating verbs need `confirm` / `--yes`. Example: `vmcraft-mcp run --cmd vm.portforward --params '{"vm":"dev","action":"add","name":"ssh","host_port":2222,"guest_port":22,"confirm":true}'`.
- **Security & Pipelines**: `vmcraft.airgap_set`, `vmcraft.guest_*`, `vmcraft.pipeline_detonate`, `vmcraft.pipeline_naked_install`, `vmcraft.sandbox_run`.
- **Command Bus Introspection**: `vmcraft.commands`, `vmcraft.describe`, `vmcraft.run` (`commands --json`, `describe`, `run`, `batch`).
