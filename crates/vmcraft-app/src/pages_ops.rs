//! Operations workstation pages: Detonate, Swarm (Firecracker), Sandbox, and Commands Bus.

use crate::app::VmApp;
use crate::theme::{render_badge, Palette, ACCENT_AMBER, ACCENT_CYAN, ACCENT_EMERALD};
use eframe::egui::{self, RichText};
use vmcraft_core::Command;

impl VmApp {
    pub(crate) fn render_detonate_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Air-Gapped Clean-Room Detonation & Triage");
        ui.label(
            "Safely detonate untrusted keygens/patches inside an air-gapped guest (network cut), execute disassembler inside guest on target binary, extract clean disassembly, and auto-nuke & revert.",
        );
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Target VM:");
            ui.text_edit_singleline(&mut self.vm_name);
            ui.checkbox(&mut self.detonate_airgap, "Enforce Hard Airgap (0 egress)");
        });

        ui.horizontal(|ui| {
            ui.label("Untrusted Keygen / Sample:");
            ui.text_edit_singleline(&mut self.detonate_keygen);
        });

        ui.horizontal(|ui| {
            ui.label("Target Binary to Disassemble:");
            ui.text_edit_singleline(&mut self.detonate_target);
        });

        ui.horizontal(|ui| {
            ui.label("In-Guest Disassembler:");
            ui.text_edit_singleline(&mut self.detonate_disasm_exe);
            ui.label("Guest Output:");
            ui.text_edit_singleline(&mut self.detonate_guest_out);
        });

        ui.horizontal(|ui| {
            ui.label("Guest User:");
            ui.text_edit_singleline(&mut self.detonate_user);
            ui.label("Guest Password:");
            ui.text_edit_singleline(&mut self.detonate_pass);
            ui.label("Host Destination:");
            ui.text_edit_singleline(&mut self.detonate_host_out);
        });

        ui.horizontal(|ui| {
            if ui.button("💥 Detonate & Disassemble in Airgap").clicked() {
                let shot_path = std::env::temp_dir()
                    .join("vmcraft-detonate.png")
                    .to_string_lossy()
                    .to_string();
                self.shot_out = shot_path.clone();
                self.spawn_command(
                    "Pipeline Detonate",
                    Command::PipelineDetonate {
                        vm: self.vm_name.clone(),
                        user: self.detonate_user.clone(),
                        pass: self.detonate_pass.clone(),
                        keygen: if self.detonate_keygen.trim().is_empty() {
                            None
                        } else {
                            Some(self.detonate_keygen.clone())
                        },
                        target_binary: self.detonate_target.clone(),
                        disassembler_exe: self.detonate_disasm_exe.clone(),
                        disassembler_args: vec![
                            "-B".to_string(),
                            format!("-o{}", self.detonate_guest_out),
                            "C:\\detonate\\target.bin".to_string(),
                        ],
                        guest_output: self.detonate_guest_out.clone(),
                        host_output: self.detonate_host_out.clone(),
                        screenshot: Some(shot_path),
                        confirm: self.confirm(),
                    },
                );
            }

            if ui.button("✂ Sever Network (Airgap Now)").clicked() {
                self.spawn_command(
                    "Airgap Sever",
                    Command::AirgapSet {
                        vm: self.vm_name.clone(),
                        disconnect: true,
                    },
                );
            }

            if ui.button("🔌 Reconnect Network").clicked() {
                self.spawn_command(
                    "Airgap Reconnect",
                    Command::AirgapSet {
                        vm: self.vm_name.clone(),
                        disconnect: false,
                    },
                );
            }

            if ui.button("🚨 Emergency Nuke & Purge VM").clicked() {
                self.spawn_command(
                    "Emergency Nuke",
                    Command::VmStop {
                        vm: self.vm_name.clone(),
                        force: true,
                        confirm: self.confirm(),
                    },
                );
            }
        });

        ui.separator();
        ui.columns(2, |cols| {
            cols[0].vertical(|ui| {
                ui.label(RichText::new("Detonation Progress & Telemetry:").strong());
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.vm_output)
                            .desired_rows(14)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });

            cols[1].vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Extracted Disassembly Studio:").strong());
                    if ui.button("📂 Load from Host Output").clicked() {
                        if let Ok(content) = std::fs::read_to_string(&self.detonate_host_out) {
                            self.disasm_code = content;
                        }
                    }
                });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.disasm_code)
                            .desired_rows(14)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });
        });
    }

    pub(crate) fn render_swarm_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Firecracker Micro-VMs (WSL2 /dev/kvm)");
        ui.label(
            "Probes, spawns, lists, and terminates Firecracker micro-VM processes inside WSL2.",
        );
        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("🔍 Probe KVM & Firecracker").clicked() {
                self.spawn_command("Firecracker Probe", Command::FirecrackerProbe);
            }
            if ui.button("📋 List Active Micro-VMs").clicked() {
                self.spawn_command("Firecracker List", Command::FirecrackerList);
            }
            if let Some(kvm) = self.swarm_kvm_available {
                let (bg, fg, label) = if kvm {
                    (
                        egui::Color32::from_rgb(6, 78, 59),
                        ACCENT_EMERALD,
                        "/dev/kvm: available",
                    )
                } else {
                    (
                        egui::Color32::from_rgb(127, 29, 29),
                        egui::Color32::from_rgb(254, 202, 202),
                        "/dev/kvm: unavailable",
                    )
                };
                render_badge(ui, label, bg, fg);
            }
            if let Some(installed) = self.swarm_fc_installed {
                let (bg, fg, label) = if installed {
                    (
                        egui::Color32::from_rgb(8, 51, 68),
                        ACCENT_CYAN,
                        "firecracker: installed",
                    )
                } else {
                    (
                        egui::Color32::from_rgb(67, 20, 7),
                        ACCENT_AMBER,
                        "firecracker: not found",
                    )
                };
                render_badge(ui, label, bg, fg);
            }
        });

        if let Some(ref reason) = self.swarm_probe_reason {
            ui.colored_label(ACCENT_AMBER, format!("Probe note: {reason}"));
        }

        ui.horizontal(|ui| {
            ui.label("VM ID:");
            ui.add(egui::TextEdit::singleline(&mut self.swarm_spawn_id).desired_width(120.0));
            ui.label("Kernel:");
            ui.text_edit_singleline(&mut self.swarm_kernel);
            ui.label("Rootfs:");
            ui.text_edit_singleline(&mut self.swarm_rootfs);
            if ui.button("🚀 Spawn Micro-VM").clicked() {
                self.spawn_command(
                    "Firecracker Spawn",
                    Command::FirecrackerSpawn {
                        vm_id: self.swarm_spawn_id.clone(),
                        vcpu_count: 1,
                        mem_size_mib: 128,
                        kernel_path: self.swarm_kernel.clone(),
                        rootfs_path: self.swarm_rootfs.clone(),
                        boot_args: None,
                        confirm: self.confirm(),
                    },
                );
            }
            if ui.button("🛑 Kill VM ID").clicked() {
                self.spawn_command(
                    "Firecracker Kill",
                    Command::FirecrackerKill {
                        vm_id: self.swarm_spawn_id.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
        });

        ui.separator();
        ui.label(
            RichText::new(format!(
                "Active Firecracker Processes ({}):",
                self.swarm_instances.len()
            ))
            .strong(),
        );

        if self.swarm_instances.is_empty() {
            ui.label(
                "No active Firecracker processes reported. Click 'List Active Micro-VMs' to query WSL2.",
            );
        } else {
            let mut clicked_idx: Option<usize> = None;
            egui::Grid::new("firecracker_instances_grid")
                .striped(true)
                .show(ui, |ui| {
                    ui.label(RichText::new("PID").strong());
                    ui.label(RichText::new("Binary").strong());
                    ui.label(RichText::new("Action").strong());
                    ui.end_row();
                    for (idx, inst) in self.swarm_instances.iter().enumerate() {
                        let selected = self.swarm_selected_idx == Some(idx);
                        if ui.selectable_label(selected, &inst.pid).clicked() {
                            clicked_idx = Some(idx);
                        }
                        ui.label(&inst.binary);
                        ui.label("running");
                        ui.end_row();
                    }
                });
            if let Some(idx) = clicked_idx {
                self.swarm_selected_idx = Some(idx);
            }
        }

        ui.separator();
        if !self.last_action_summary.is_empty() {
            ui.label(RichText::new(&self.last_action_summary).strong());
        }
        egui::CollapsingHeader::new("Raw Telemetry Output (JSON)")
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.vm_output)
                            .desired_rows(6)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });
    }

    pub(crate) fn render_sandbox_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Ephemeral Sandbox Execution");
        ui.label("Executes Python or PowerShell in an isolated 30s timeout sandbox.");
        ui.horizontal(|ui| {
            ui.label("Language:");
            if ui
                .selectable_label(self.sandbox_lang == "python", "Python")
                .clicked()
            {
                self.sandbox_lang = "python".to_string();
                if self.sandbox_code.trim() == "Write-Output 'hi-vm'" {
                    self.sandbox_code = "print('hi-vm')".to_string();
                }
            }
            if ui
                .selectable_label(self.sandbox_lang == "powershell", "PowerShell")
                .clicked()
            {
                self.sandbox_lang = "powershell".to_string();
                if self.sandbox_code.trim() == "print('hi-vm')" {
                    self.sandbox_code = "Write-Output 'hi-vm'".to_string();
                }
            }
        });
        ui.add(
            egui::TextEdit::multiline(&mut self.sandbox_code)
                .desired_rows(6)
                .desired_width(f32::INFINITY)
                .font(egui::TextStyle::Monospace),
        );
        if ui.button("▶ Run Sandbox").clicked() {
            let code = self.sandbox_code.clone();
            let lang = self.sandbox_lang.clone();
            self.spawn_command("Sandbox Run", Command::SandboxRun { lang, code });
        }
        ui.separator();
        ui.label(RichText::new("Sandbox Output:").strong());
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.sandbox_output)
                    .desired_rows(8)
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Monospace),
            );
        });
    }

    pub(crate) fn render_commands_page(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.heading("Craft Command Bus Registry & Interactive Runner");
        ui.label(
            "Deterministic semantic command bus per mcp-central-docs/standards/rust-artcraft/CRAFT_COMMAND_BUS.md",
        );
        ui.separator();

        let mut run_cmd_opt: Option<(&'static str, Command)> = None;

        ui.collapsing("Interactive Bus Dispatch", |ui| {
            ui.horizontal(|ui| {
                ui.label("Command ID:");
                ui.text_edit_singleline(&mut self.bus_cmd);
                ui.label("Params (JSON):");
                ui.text_edit_singleline(&mut self.bus_params);
                if ui.button("▶ Dispatch Bus").clicked() {
                    let params_val: serde_json::Value =
                        serde_json::from_str(&self.bus_params).unwrap_or(serde_json::json!({}));
                    match vmcraft_core::parse_command(&self.bus_cmd, &params_val) {
                        Ok(cmd) => {
                            run_cmd_opt = Some(("Bus Command", cmd));
                        }
                        Err(e) => {
                            self.vm_output = format!("=== Bus Error ===\n{e}");
                        }
                    }
                }
            });
        });

        ui.separator();
        ui.label(RichText::new("Registered Commands Catalog:").strong());

        let catalog = vmcraft_core::commands_catalog();
        if let Some(arr) = catalog.as_array() {
            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| {
                    egui::Grid::new("bus_catalog_grid")
                        .striped(true)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("ID").strong());
                            ui.label(RichText::new("Label").strong());
                            ui.label(RichText::new("Description").strong());
                            ui.label(RichText::new("Action").strong());
                            ui.end_row();

                            for item in arr {
                                let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
                                let label =
                                    item.get("label").and_then(|v| v.as_str()).unwrap_or("");
                                let desc = item
                                    .get("description")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("");

                                ui.label(RichText::new(id).monospace().color(pal.accent));
                                ui.label(label);
                                ui.label(RichText::new(desc).weak());

                                let id_string = id.to_string();
                                if ui.button("Populate").clicked() {
                                    self.bus_cmd = id_string;
                                    self.bus_params = "{}".to_string();
                                }
                                ui.end_row();
                            }
                        });
                });
        }

        if let Some((title, cmd)) = run_cmd_opt {
            self.spawn_command(title, cmd);
        }

        ui.separator();
        ui.label(RichText::new("Execution Output:").strong());
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.vm_output)
                    .desired_rows(8)
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Monospace),
            );
        });
    }
}
