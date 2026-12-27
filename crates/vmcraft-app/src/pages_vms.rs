//! Dashboard and Virtual Machines management pages extracted from `app.rs`.

use craft_biz_ui::skins::{luminous_kpi_grid, skin_card, status_led, HeroKpi};
use eframe::egui::{self, RichText};
use vmcraft_core::Command;

use crate::app::{Page, VmApp, VmFilterMode};
use crate::parsers::VmItem;
use crate::theme::{render_provider_pill, render_state_pill, Palette};

impl VmApp {
    pub(crate) fn filtered_vms(&self) -> Vec<VmItem> {
        let q = self.vm_filter.trim().to_lowercase();
        self.vms
            .iter()
            .filter(|vm| {
                let mode_ok = match self.vm_filter_mode {
                    VmFilterMode::All => true,
                    VmFilterMode::Running => vm.state.eq_ignore_ascii_case("running"),
                    VmFilterMode::VirtualBox => vm.provider == "virtualbox",
                    VmFilterMode::HyperV => vm.provider == "hyperv",
                };
                let text_ok = q.is_empty()
                    || vm.name.to_lowercase().contains(&q)
                    || vm.uuid.to_lowercase().contains(&q);
                mode_ok && text_ok
            })
            .cloned()
            .collect()
    }

    pub(crate) fn render_vm_filter_bar(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Filter:").color(pal.text_muted));
            ui.add(
                egui::TextEdit::singleline(&mut self.vm_filter)
                    .hint_text("Search VM name or UUID...")
                    .desired_width(200.0),
            );
            for (mode, label) in [
                (VmFilterMode::All, "All"),
                (VmFilterMode::Running, "Running"),
                (VmFilterMode::VirtualBox, "VirtualBox"),
                (VmFilterMode::HyperV, "Hyper-V"),
            ] {
                if ui
                    .selectable_label(self.vm_filter_mode == mode, label)
                    .clicked()
                {
                    self.vm_filter_mode = mode;
                }
            }
            if !self.vm_filter.is_empty() && ui.button("Clear").clicked() {
                self.vm_filter.clear();
            }
        });
    }

    pub(crate) fn render_dashboard_page(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let total_vms = self.vms.len();
        let running_vms = self
            .vms
            .iter()
            .filter(|v| v.state.eq_ignore_ascii_case("running"))
            .count();
        let vbox_count = self.vms.iter().filter(|v| v.provider != "hyperv").count();
        let hv_count = total_vms.saturating_sub(vbox_count);
        let selected_label = if self.vm_name.is_empty() {
            "None".to_string()
        } else {
            self.vm_name.clone()
        };

        let skin_pal = self.skin_state.palette();
        // Luminous Skin-Aware Hero KPI Grid (auto-responsive 1..4 cols with vector LEDs & clickthrough)
        let kpis = [
            HeroKpi {
                label: "TOTAL VMS",
                value: total_vms.to_string(),
                sub: format!("{vbox_count} VirtualBox, {hv_count} Hyper-V"),
                accent: skin_pal.accent_a,
                target_view: Some(1),
                hint: "Open VMs page",
            },
            HeroKpi {
                label: "RUNNING NOW",
                value: running_vms.to_string(),
                sub: if running_vms > 0 {
                    "Active guest(s)".to_string()
                } else {
                    "All guests powered off".to_string()
                },
                accent: if running_vms > 0 {
                    skin_pal.accent_ok
                } else {
                    skin_pal.text_secondary
                },
                target_view: Some(1),
                hint: "Manage running VMs",
            },
            HeroKpi {
                label: "SELECTED TARGET",
                value: selected_label,
                sub: "Click any VM row to switch".to_string(),
                accent: skin_pal.accent_b,
                target_view: Some(2),
                hint: "Open Snapshots for target VM",
            },
            HeroKpi {
                label: "SAFETY GATE",
                value: if self.mutate_confirm {
                    "ARMED".to_string()
                } else {
                    "SAFE".to_string()
                },
                sub: if self.airgap_active {
                    "Hard airgap active".to_string()
                } else {
                    "Read-only by default".to_string()
                },
                accent: if self.mutate_confirm || self.airgap_active {
                    skin_pal.accent_warn
                } else {
                    skin_pal.accent_ok
                },
                target_view: Some(3),
                hint: "Open Settings & LLM",
            },
        ];
        if let Some(target) = luminous_kpi_grid(ui, &skin_pal, &kpis) {
            match target {
                1 => self.page = Page::Vms,
                2 => self.page = Page::Snapshots,
                3 => self.page = Page::Settings,
                _ => {}
            }
        }
        ui.add_space(8.0);

        // Virtual Machines Card (skin-decorated)
        skin_card(ui, &skin_pal, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Virtual Machines");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Refresh").clicked() {
                        self.refresh_all();
                    }
                });
            });
            self.render_vm_filter_bar(ui, pal);
            ui.add_space(4.0);

            let visible = self.filtered_vms();
            if self.vms.is_empty() {
                if self.pending_tasks > 0 {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Loading VMs from hypervisors...");
                    });
                } else {
                    ui.label("No virtual machines registered. Click 'Refresh' or create a VM in the 'VMs' tab.");
                }
            } else if visible.is_empty() {
                ui.label(RichText::new("No VMs match the current filter.").color(pal.text_muted));
            } else {
                let mut action_cmd: Option<(&'static str, Command)> = None;
                let mut select_vm: Option<String> = None;

                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        egui::Grid::new("vm_dashboard_grid")
                            .striped(true)
                            .spacing([14.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(RichText::new("VM Name").strong());
                                ui.label(RichText::new("State").strong());
                                ui.label(RichText::new("Provider").strong());
                                ui.label(RichText::new("UUID").strong());
                                ui.label(RichText::new("Actions").strong());
                                ui.end_row();

                                for vm in &visible {
                                    let is_sel = self.vm_name == vm.name;
                                    let name_text = if is_sel {
                                        RichText::new(&vm.name).strong().color(pal.accent)
                                    } else {
                                        RichText::new(&vm.name).strong().color(pal.text_primary)
                                    };
                                    if ui.selectable_label(is_sel, name_text).clicked() {
                                        select_vm = Some(vm.name.clone());
                                    }
                                    render_state_pill(ui, pal, &vm.state);
                                    render_provider_pill(ui, pal, &vm.provider);
                                    ui.label(
                                        RichText::new(&vm.uuid)
                                            .monospace()
                                            .small()
                                            .color(pal.text_muted),
                                    );
                                    ui.horizontal(|ui| {
                                        if vm.provider == "hyperv" {
                                            if ui.button("Start").clicked() {
                                                select_vm = Some(vm.name.clone());
                                                action_cmd = Some((
                                                    "Hyper-V Start",
                                                    Command::HypervStart {
                                                        vm: vm.name.clone(),
                                                        confirm: self.confirm(),
                                                    },
                                                ));
                                            }
                                            if ui.button("Stop").clicked() {
                                                select_vm = Some(vm.name.clone());
                                                action_cmd = Some((
                                                    "Hyper-V Stop",
                                                    Command::HypervStop {
                                                        vm: vm.name.clone(),
                                                        force: false,
                                                        confirm: self.confirm(),
                                                    },
                                                ));
                                            }
                                        } else {
                                            if ui.button("Info").clicked() {
                                                select_vm = Some(vm.name.clone());
                                                self.page = Page::Vms;
                                                action_cmd = Some((
                                                    "VM Info",
                                                    Command::VmInfo {
                                                        vm: vm.name.clone(),
                                                    },
                                                ));
                                            }
                                            if ui.button("Start").clicked() {
                                                select_vm = Some(vm.name.clone());
                                                action_cmd = Some((
                                                    "VM Start",
                                                    Command::VmStart {
                                                        vm: vm.name.clone(),
                                                        confirm: self.confirm(),
                                                    },
                                                ));
                                            }
                                            if ui.button("Stop").clicked() {
                                                select_vm = Some(vm.name.clone());
                                                action_cmd = Some((
                                                    "VM Stop",
                                                    Command::VmStop {
                                                        vm: vm.name.clone(),
                                                        force: false,
                                                        confirm: self.confirm(),
                                                    },
                                                ));
                                            }
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                    });

                if let Some(target) = select_vm {
                    self.vm_name = target;
                }
                if let Some((title, cmd)) = action_cmd {
                    self.spawn_command(title, cmd);
                }
            }
        });

        ui.add_space(6.0);
        // Recent Activity Card (human-readable feed with vector LEDs)
        skin_card(ui, &skin_pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Recent Activity").strong());
                if !self.activity_log.is_empty() && ui.button("Clear").clicked() {
                    self.activity_log.clear();
                }
            });
            if self.activity_log.is_empty() {
                ui.label(
                    RichText::new("No actions run yet in this session.").color(pal.text_muted),
                );
            } else {
                egui::ScrollArea::vertical()
                    .max_height(130.0)
                    .show(ui, |ui| {
                        for (msg, is_ok) in self.activity_log.iter().take(12) {
                            ui.horizontal(|ui| {
                                let dot = if *is_ok { pal.ok_fg } else { pal.warn_fg };
                                status_led(ui, dot);
                                ui.label(msg);
                            });
                        }
                    });
            }
            ui.add_space(4.0);
            egui::CollapsingHeader::new("Raw Command Output (JSON)")
                .default_open(false)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(160.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.vm_output)
                                    .desired_rows(8)
                                    .desired_width(f32::INFINITY)
                                    .font(egui::TextStyle::Monospace),
                            );
                        });
                });
        });
    }

    pub(crate) fn render_vms_page(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.heading("Virtual Machines Management");

        if !self.vms.is_empty() {
            let mut quick_select: Option<String> = None;
            ui.horizontal(|ui| {
                ui.label("Quick Select:");
                for vm in &self.vms {
                    let is_selected = self.vm_name == vm.name;
                    if ui.selectable_label(is_selected, &vm.name).clicked() {
                        quick_select = Some(vm.name.clone());
                    }
                }
            });
            if let Some(target) = quick_select {
                self.vm_name = target;
            }
            ui.separator();
        }

        ui.horizontal(|ui| {
            ui.label("Target VM:");
            ui.text_edit_singleline(&mut self.vm_name);
            ui.label("OS Type:");
            ui.text_edit_singleline(&mut self.ostype);
            ui.label("Memory (MB):");
            ui.text_edit_singleline(&mut self.memory_mb);
        });

        ui.horizontal(|ui| {
            if ui.button("List VMs").clicked() {
                self.spawn_vms();
            }
            if ui.button("Info").clicked() {
                let name = self.vm_name.clone();
                self.spawn_command("VM Info", Command::VmInfo { vm: name });
            }
            if ui.button("IP").clicked() {
                let name = self.vm_name.clone();
                self.spawn_command("VM IP", Command::VmIp { vm: name });
            }
            if ui.button("Create").clicked() {
                let mem = self.memory_mb.trim().parse::<u32>().unwrap_or(4096);
                self.spawn_command(
                    "VM Create",
                    Command::VmCreate {
                        vm: self.vm_name.clone(),
                        ostype: self.ostype.clone(),
                        memory_mb: mem,
                        confirm: self.confirm(),
                    },
                );
            }
            if ui.button("Start").clicked() {
                self.spawn_command(
                    "VM Start",
                    Command::VmStart {
                        vm: self.vm_name.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
            if ui.button("Stop").clicked() {
                self.spawn_command(
                    "VM Stop",
                    Command::VmStop {
                        vm: self.vm_name.clone(),
                        force: false,
                        confirm: self.confirm(),
                    },
                );
            }
            if ui.button("Delete").clicked() {
                self.spawn_command(
                    "VM Delete",
                    Command::VmDelete {
                        vm: self.vm_name.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
        });

        ui.separator();
        let skin_pal = self.skin_state.palette();
        if !self.vms.is_empty() {
            let mut vms_action: Option<(String, Option<(&'static str, Command)>)> = None;
            skin_card(ui, &skin_pal, |ui| {
                ui.label(RichText::new(format!("Registered VMs ({})", self.vms.len())).strong());
                ui.add_space(4.0);
                egui::Grid::new("vms_page_table")
                    .striped(true)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Name").strong());
                        ui.label(RichText::new("State").strong());
                        ui.label(RichText::new("Provider").strong());
                        ui.label(RichText::new("UUID").strong());
                        ui.label(RichText::new("Actions").strong());
                        ui.end_row();
                        for vm in &self.vms {
                            let selected = self.vm_name == vm.name;
                            if ui.selectable_label(selected, &vm.name).clicked() {
                                vms_action = Some((vm.name.clone(), None));
                            }
                            render_state_pill(ui, pal, &vm.state);
                            render_provider_pill(ui, pal, &vm.provider);
                            ui.label(
                                RichText::new(&vm.uuid)
                                    .monospace()
                                    .small()
                                    .color(pal.text_muted),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Info").clicked() {
                                    vms_action = Some((
                                        vm.name.clone(),
                                        Some((
                                            "VM Info",
                                            Command::VmInfo {
                                                vm: vm.name.clone(),
                                            },
                                        )),
                                    ));
                                }
                                if ui.button("Start").clicked() {
                                    vms_action = Some((
                                        vm.name.clone(),
                                        Some((
                                            "VM Start",
                                            Command::VmStart {
                                                vm: vm.name.clone(),
                                                confirm: self.confirm(),
                                            },
                                        )),
                                    ));
                                }
                                if ui.button("Stop").clicked() {
                                    vms_action = Some((
                                        vm.name.clone(),
                                        Some((
                                            "VM Stop",
                                            Command::VmStop {
                                                vm: vm.name.clone(),
                                                force: false,
                                                confirm: self.confirm(),
                                            },
                                        )),
                                    ));
                                }
                            });
                            ui.end_row();
                        }
                    });
            });
            if let Some((name, cmd_opt)) = vms_action {
                self.vm_name = name;
                if let Some((title, cmd)) = cmd_opt {
                    self.spawn_command(title, cmd);
                }
            }
            ui.add_space(6.0);
        }

        if !self.vm_info_fields.is_empty() {
            skin_card(ui, &skin_pal, |ui| {
                ui.label(RichText::new("Selected VM Details").strong());
                ui.add_space(4.0);
                egui::Grid::new("vm_info_details_grid")
                    .striped(true)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        for (k, v) in &self.vm_info_fields {
                            ui.label(RichText::new(k).strong().color(pal.text_muted));
                            ui.label(RichText::new(v).color(pal.text_primary));
                            ui.end_row();
                        }
                    });
            });
            ui.add_space(6.0);
        }

        // Guest Shell & Clean-Room Linux Craft Test Card
        skin_card(ui, &skin_pal, |ui| {
            ui.label(RichText::new("Guest Runner & Clean-Room Linux Craft Test").strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("User:");
                ui.add(egui::TextEdit::singleline(&mut self.guest_user).desired_width(90.0));
                ui.label("Pass:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.guest_pass)
                        .password(true)
                        .desired_width(90.0),
                );
                ui.label("Guest Cmd:");
                ui.add(egui::TextEdit::singleline(&mut self.guest_cmd).desired_width(260.0));
                if ui.button("Run in Guest").clicked() {
                    self.spawn_command(
                        "Guest Exec",
                        Command::GuestExec {
                            vm: self.vm_name.clone(),
                            user: self.guest_user.clone(),
                            pass: self.guest_pass.clone(),
                            exe: "/bin/bash".to_string(),
                            args: vec!["-lc".to_string(), self.guest_cmd.clone()],
                            timeout_secs: Some(60),
                        },
                    );
                }
            });
            ui.horizontal(|ui| {
                ui.label("Repo:");
                ui.add(egui::TextEdit::singleline(&mut self.naked_repo).desired_width(180.0));
                ui.label("Snapshot:");
                ui.add(egui::TextEdit::singleline(&mut self.naked_snapshot).desired_width(180.0));
                ui.checkbox(&mut self.naked_linux, "Linux guest");
                if ui.button("Run Naked Test").clicked() {
                    self.spawn_command(
                        "Naked Test",
                        Command::PipelineNakedInstall {
                            repo: self.naked_repo.clone(),
                            baseline_vm: Some(self.vm_name.clone()),
                            user: self.guest_user.clone(),
                            pass: self.guest_pass.clone(),
                            snapshot: if self.naked_snapshot.trim().is_empty() {
                                None
                            } else {
                                Some(self.naked_snapshot.clone())
                            },
                            command: None,
                            linux: self.naked_linux,
                            confirm: self.confirm(),
                        },
                    );
                }
            });
            if !self.guest_output.is_empty() {
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .max_height(120.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.guest_output)
                                .desired_rows(5)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace),
                        );
                    });
            }
        });
        ui.add_space(4.0);

        egui::CollapsingHeader::new("Raw Command Output (JSON)")
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.vm_output)
                            .desired_rows(10)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });
    }
}
