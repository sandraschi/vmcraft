//! Asynchronous message draining for `VmApp` extracted from `app.rs`.

use crate::app::{AppMessage, VmApp};
use crate::parsers::{
    format_action_summary, format_sandbox_output, parse_disk_blocks, parse_network_blocks,
    parse_vm_info_fields, FirecrackerInstance, SnapshotItem, VmItem,
};
use eframe::egui;
use vmcraft_core::Command;

impl VmApp {
    pub(crate) fn drain(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            if self.pending_tasks > 0 {
                self.pending_tasks -= 1;
            }
            match msg {
                AppMessage::Status(val) => {
                    let vbox = val
                        .get("vbox_present")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let hv = val
                        .get("hyperv_present")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let mut parts = Vec::new();
                    if vbox {
                        parts.push("VirtualBox: active");
                    } else {
                        parts.push("VirtualBox: absent");
                    }
                    if hv {
                        parts.push("Hyper-V: active");
                    } else {
                        parts.push("Hyper-V: absent");
                    }
                    self.status = parts.join(" | ");
                }
                AppMessage::VmList(val) => {
                    if let Some(arr) = val.get("vms").and_then(|v| v.as_array()) {
                        self.vms.clear();
                        for item in arr {
                            let name = item
                                .get("name")
                                .and_then(|n| n.as_str())
                                .unwrap_or("")
                                .to_string();
                            let uuid = item
                                .get("uuid")
                                .and_then(|u| u.as_str())
                                .unwrap_or("")
                                .to_string();
                            let provider = item
                                .get("provider")
                                .and_then(|p| p.as_str())
                                .unwrap_or("virtualbox")
                                .to_string();
                            let state = item
                                .get("state")
                                .and_then(|s| s.as_str())
                                .unwrap_or("off")
                                .to_string();
                            if !name.is_empty() {
                                self.vms.push(VmItem {
                                    name,
                                    uuid,
                                    provider,
                                    state,
                                });
                            }
                        }
                        if self.vm_name.is_empty() && !self.vms.is_empty() {
                            self.vm_name = self.vms[0].name.clone();
                        }
                    }
                    let summary: Vec<String> = self
                        .vms
                        .iter()
                        .map(|v| format!("{} ({})", v.name, v.provider))
                        .collect();
                    self.vm_output = if summary.is_empty() {
                        "No VMs found.".to_string()
                    } else {
                        format!("Found {} VMs: {}", summary.len(), summary.join(", "))
                    };
                }
                AppMessage::HostInfo(val) => {
                    if let Some(ver) = val.get("vbox_version").and_then(|s| s.as_str()) {
                        let count = val
                            .get("ostype_count")
                            .and_then(|c| c.as_u64())
                            .unwrap_or(0);
                        self.host_info = Some(format!("VBox {ver} ({count} templates)"));
                    }
                }
                AppMessage::CommandResult { title, value } => {
                    if title == "Snapshot List" {
                        self.snapshots.clear();
                        if let Some(arr) = value.get("snapshots").and_then(|s| s.as_array()) {
                            for s in arr {
                                let name = s
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let uuid = s
                                    .get("uuid")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let description = s
                                    .get("description")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if !name.is_empty() {
                                    self.snapshots.push(SnapshotItem {
                                        name,
                                        uuid,
                                        description,
                                    });
                                }
                            }
                        }
                    } else if title == "VM Screenshot" && !self.shot_out.is_empty() {
                        if let Ok(bytes) = std::fs::read(&self.shot_out) {
                            if let Ok(dyn_img) = image::load_from_memory(&bytes) {
                                let size = [dyn_img.width() as usize, dyn_img.height() as usize];
                                let rgba = dyn_img.to_rgba8();
                                let color_image =
                                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                                self.shot_image = Some(color_image);
                            }
                        }
                    } else if (title == "Pipeline Detonate" || title == "Detonate & Disassemble")
                        && !self.detonate_host_out.is_empty()
                    {
                        if let Ok(content) = std::fs::read_to_string(&self.detonate_host_out) {
                            self.disasm_code = content;
                        }
                        if let Some(shot) = value.get("screenshot").and_then(|v| v.as_str()) {
                            if let Ok(bytes) = std::fs::read(shot) {
                                if let Ok(dyn_img) = image::load_from_memory(&bytes) {
                                    let size =
                                        [dyn_img.width() as usize, dyn_img.height() as usize];
                                    let rgba = dyn_img.to_rgba8();
                                    self.shot_image =
                                        Some(egui::ColorImage::from_rgba_unmultiplied(
                                            size,
                                            rgba.as_raw(),
                                        ));
                                }
                            }
                        }
                    } else if title == "Airgap Sever" {
                        self.airgap_active = true;
                    } else if title == "Airgap Reconnect" {
                        self.airgap_active = false;
                    } else if title == "VM Info" {
                        self.vm_info_fields = parse_vm_info_fields(&value);
                    } else if title == "Network List" {
                        let raw = value.get("raw").and_then(|v| v.as_str()).unwrap_or("");
                        self.networks = parse_network_blocks(raw);
                    } else if title == "Disk List" {
                        let raw = value.get("raw").and_then(|v| v.as_str()).unwrap_or("");
                        self.disks = parse_disk_blocks(raw);
                    } else if matches!(
                        title.as_str(),
                        "ISO List" | "ISO Fetch" | "ISO Resolve URL" | "ISO Verify" | "ISO Attach"
                    ) {
                        self.iso_state.apply_response(&title, &value);
                        if title == "ISO Fetch"
                            && value.get("status").and_then(|v| v.as_str()) == Some("ok")
                        {
                            self.spawn_command(
                                "ISO List",
                                Command::IsoList {
                                    dir: Some(self.iso_state.dest_dir.clone()),
                                },
                            );
                        }
                    } else if title == "Sandbox Run" {
                        self.sandbox_output = format_sandbox_output(&value);
                    } else if title == "Guest Exec" || title == "Naked Test" {
                        let status = value
                            .get("status")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown");
                        let mut lines = vec![format!("{title}: {status}")];
                        if let Some(steps) = value.get("steps").and_then(|v| v.as_array()) {
                            for step in steps {
                                if let Some(s) = step.as_str() {
                                    lines.push(format!("  - {s}"));
                                }
                            }
                        }
                        if let Some(out) = value.get("output").and_then(|v| v.as_str()) {
                            if !out.trim().is_empty() {
                                lines.push(String::new());
                                lines.push(out.trim_end().to_string());
                            }
                        }
                        if let Some(reason) = value.get("reason").and_then(|v| v.as_str()) {
                            lines.push(format!("Error: {reason}"));
                        }
                        self.guest_output = lines.join("\n");
                    } else if title == "Firecracker Probe" {
                        if value.get("status").and_then(|v| v.as_str()) == Some("ok") {
                            self.swarm_kvm_available =
                                value.get("kvm_available").and_then(|v| v.as_bool());
                            self.swarm_fc_installed =
                                value.get("installed").and_then(|v| v.as_bool());
                            self.swarm_probe_reason = None;
                        } else {
                            self.swarm_kvm_available = Some(false);
                            self.swarm_fc_installed = Some(false);
                            self.swarm_probe_reason = value
                                .get("reason")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string());
                        }
                    } else if title == "Firecracker List" {
                        self.swarm_instances.clear();
                        if let Some(arr) = value.get("instances").and_then(|v| v.as_array()) {
                            for item in arr {
                                let pid = item
                                    .get("pid")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let binary = item
                                    .get("binary")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if !pid.is_empty() {
                                    self.swarm_instances
                                        .push(FirecrackerInstance { pid, binary });
                                }
                            }
                        }
                        if let Some(idx) = self.swarm_selected_idx {
                            if idx >= self.swarm_instances.len() {
                                self.swarm_selected_idx = None;
                            }
                        }
                    }
                    let is_ok = value.get("status").and_then(|v| v.as_str()) == Some("ok");
                    self.last_action_summary = format_action_summary(&title, &value);
                    self.activity_log
                        .insert(0, (self.last_action_summary.clone(), is_ok));
                    self.activity_log.truncate(40);
                    if is_ok
                        && matches!(
                            title.as_str(),
                            "VM Start" | "VM Stop" | "Hyper-V Start" | "Hyper-V Stop"
                        )
                    {
                        self.spawn_vms();
                    }
                    let formatted =
                        serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
                    self.vm_output = format!("=== {title} ===\n{formatted}");
                }
                AppMessage::LlmDiscovery(report) => {
                    if self.llm_settings.model.trim().is_empty() {
                        if let Some(first_chat) = report.models.iter().find(|m| !m.is_embedding) {
                            self.llm_settings.provider = first_chat.provider;
                            self.llm_settings.model = first_chat.name.clone();
                        }
                    }
                    self.llm_discovery = report;
                }
                AppMessage::LlmTestResult(res) => match res {
                    Ok((reply, ms)) => {
                        let snippet: String = reply.trim().chars().take(80).collect();
                        self.llm_status_note = format!("OK ({ms} ms): {snippet}");
                    }
                    Err(e) => {
                        self.llm_status_note = format!("Connection failed: {e}");
                    }
                },
                AppMessage::ChatTurn(res) => self.handle_chat_turn(res),
                AppMessage::ChatToolResult { name, args, value } => {
                    self.handle_chat_tool_result(name, args, value);
                }
            }
        }
    }
}
