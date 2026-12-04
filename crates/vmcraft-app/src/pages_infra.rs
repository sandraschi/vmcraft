//! Infrastructure workstation pages: Snapshots, Network, Disks, and Shot.

use crate::app::VmApp;
use crate::theme::Palette;
use eframe::egui::{self, RichText};
use vmcraft_core::Command;

impl VmApp {
    pub(crate) fn render_snapshots_page(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.heading("Snapshot Management");
        ui.horizontal(|ui| {
            ui.label("Target VM:");
            ui.text_edit_singleline(&mut self.vm_name);
            ui.label("Snapshot Name:");
            ui.text_edit_singleline(&mut self.snap_name);
        });
        ui.horizontal(|ui| {
            if ui.button("List Snapshots").clicked() {
                let name = self.vm_name.clone();
                self.spawn_command("Snapshot List", Command::SnapshotList { vm: name });
            }
            if ui.button("Take Snapshot").clicked() {
                self.spawn_command(
                    "Snapshot Create",
                    Command::SnapshotCreate {
                        vm: self.vm_name.clone(),
                        snap: self.snap_name.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
            if ui.button("Restore Snapshot").clicked() {
                self.spawn_command(
                    "Snapshot Restore",
                    Command::SnapshotRestore {
                        vm: self.vm_name.clone(),
                        snap: self.snap_name.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
            if ui.button("Delete Snapshot").clicked() {
                self.spawn_command(
                    "Snapshot Delete",
                    Command::SnapshotDelete {
                        vm: self.vm_name.clone(),
                        snap: self.snap_name.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
        });

        if !self.snapshots.is_empty() {
            ui.separator();
            ui.label(RichText::new(format!("Snapshots for '{}':", self.vm_name)).strong());
            let mut snap_cmd: Option<(&'static str, Command)> = None;
            egui::ScrollArea::vertical()
                .max_height(160.0)
                .show(ui, |ui| {
                    egui::Grid::new("snapshots_grid")
                        .striped(true)
                        .spacing([16.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Name").strong());
                            ui.label(RichText::new("UUID").strong());
                            ui.label(RichText::new("Description").strong());
                            ui.label(RichText::new("Actions").strong());
                            ui.end_row();

                            for s in &self.snapshots {
                                ui.label(RichText::new(&s.name).strong().color(pal.text_primary));
                                ui.label(RichText::new(&s.uuid).weak());
                                ui.label(RichText::new(&s.description).weak());
                                ui.horizontal(|ui| {
                                    if ui.button("Restore").clicked() {
                                        snap_cmd = Some((
                                            "Snapshot Restore",
                                            Command::SnapshotRestore {
                                                vm: self.vm_name.clone(),
                                                snap: s.name.clone(),
                                                confirm: self.confirm(),
                                            },
                                        ));
                                    }
                                    if ui.button("Delete").clicked() {
                                        snap_cmd = Some((
                                            "Snapshot Delete",
                                            Command::SnapshotDelete {
                                                vm: self.vm_name.clone(),
                                                snap: s.name.clone(),
                                                confirm: self.confirm(),
                                            },
                                        ));
                                    }
                                });
                                ui.end_row();
                            }
                        });
                });
            if let Some((title, cmd)) = snap_cmd {
                self.spawn_command(title, cmd);
            }
        }

        ui.separator();
        if !self.last_action_summary.is_empty() {
            ui.label(RichText::new(&self.last_action_summary).strong());
        }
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

    pub(crate) fn render_network_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Host-Only Network Management");
        ui.horizontal(|ui| {
            ui.label("IP:");
            ui.text_edit_singleline(&mut self.net_ip);
            ui.label("Mask:");
            ui.text_edit_singleline(&mut self.netmask);
            ui.label("Interface:");
            ui.text_edit_singleline(&mut self.net_name);
        });
        ui.horizontal(|ui| {
            if ui.button("List Networks").clicked() {
                self.spawn_command("Network List", Command::NetworkList);
            }
            if ui.button("Create Host-Only Interface").clicked() {
                self.spawn_command(
                    "Network Create",
                    Command::NetworkCreate {
                        ip: self.net_ip.clone(),
                        netmask: self.netmask.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
            if ui.button("Remove Interface").clicked() {
                self.spawn_command(
                    "Network Remove",
                    Command::NetworkRemove {
                        net: self.net_name.clone(),
                        confirm: self.confirm(),
                    },
                );
            }
        });
        ui.separator();
        if !self.last_action_summary.is_empty() {
            ui.label(RichText::new(&self.last_action_summary).strong());
        }
        if self.networks.is_empty() {
            ui.label("No host-only networks reported. Click 'List Networks' to query VirtualBox.");
        } else {
            let mut picked_net: Option<String> = None;
            egui::Grid::new("network_list_grid")
                .striped(true)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Name").strong());
                    ui.label(RichText::new("IP").strong());
                    ui.label(RichText::new("Mask").strong());
                    ui.label(RichText::new("Status").strong());
                    ui.label(RichText::new("Action").strong());
                    ui.end_row();
                    for n in &self.networks {
                        ui.label(&n.name);
                        ui.label(&n.ip);
                        ui.label(&n.mask);
                        ui.label(&n.status);
                        if ui.button("Select").clicked() {
                            picked_net = Some(n.name.clone());
                        }
                        ui.end_row();
                    }
                });
            if let Some(name) = picked_net {
                self.net_name = name;
            }
        }
        ui.separator();
        egui::CollapsingHeader::new("Raw Command Output (JSON)")
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.vm_output)
                            .desired_rows(8)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });
    }

    pub(crate) fn render_disks_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Disk Management");
        ui.horizontal(|ui| {
            ui.label("VDI Path:");
            ui.text_edit_singleline(&mut self.disk_path);
            ui.label("Size (GB):");
            ui.text_edit_singleline(&mut self.disk_gb);
        });
        ui.horizontal(|ui| {
            if ui.button("List Hard Disks").clicked() {
                self.spawn_command("Disk List", Command::DiskList);
            }
            if ui.button("Create VDI Disk").clicked() {
                let gb = self.disk_gb.trim().parse::<u32>().unwrap_or(20);
                self.spawn_command(
                    "Disk Create",
                    Command::DiskCreate {
                        path: self.disk_path.clone(),
                        size_gb: gb,
                        confirm: self.confirm(),
                    },
                );
            }
        });
        ui.separator();
        if !self.last_action_summary.is_empty() {
            ui.label(RichText::new(&self.last_action_summary).strong());
        }
        if self.disks.is_empty() {
            ui.label("No virtual disks listed yet. Click 'List Hard Disks' to query VirtualBox.");
        } else {
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    egui::Grid::new("disk_list_grid")
                        .striped(true)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("State").strong());
                            ui.label(RichText::new("Format").strong());
                            ui.label(RichText::new("Capacity").strong());
                            ui.label(RichText::new("Location").strong());
                            ui.label(RichText::new("UUID").strong());
                            ui.end_row();
                            for d in &self.disks {
                                ui.label(&d.state);
                                ui.label(&d.format);
                                ui.label(&d.capacity);
                                ui.label(&d.location);
                                ui.label(RichText::new(&d.uuid).weak());
                                ui.end_row();
                            }
                        });
                });
        }
        ui.separator();
        egui::CollapsingHeader::new("Raw Command Output (JSON)")
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.vm_output)
                            .desired_rows(8)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });
    }

    pub(crate) fn render_shot_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("VM Screenshot Capture");
        ui.horizontal(|ui| {
            ui.label("Target VM:");
            ui.text_edit_singleline(&mut self.vm_name);
            ui.label("Output PNG Path:");
            ui.text_edit_singleline(&mut self.shot_out);
            if ui.button("Capture Screenshot").clicked() {
                let out_path = if self.shot_out.trim().is_empty() {
                    let p = std::env::temp_dir()
                        .join("vmcraft-screenshot.png")
                        .to_string_lossy()
                        .to_string();
                    self.shot_out = p.clone();
                    p
                } else {
                    self.shot_out.clone()
                };
                self.spawn_command(
                    "VM Screenshot",
                    Command::VmShot {
                        vm: self.vm_name.clone(),
                        out: out_path,
                    },
                );
            }
        });
        ui.separator();
        if let Some(ref img) = self.shot_image {
            ui.label(RichText::new("Captured Framebuffer:").strong());
            if self.shot_texture.is_none() {
                self.shot_texture = Some(ui.ctx().load_texture(
                    "vm_framebuffer",
                    img.clone(),
                    Default::default(),
                ));
            } else if let Some(ref mut tex) = self.shot_texture {
                tex.set(img.clone(), Default::default());
            }
            if let Some(ref tex) = self.shot_texture {
                egui::ScrollArea::both().max_height(320.0).show(ui, |ui| {
                    ui.image(tex);
                });
            }
            ui.separator();
        }
        if !self.last_action_summary.is_empty() {
            ui.label(RichText::new(&self.last_action_summary).strong());
        }
        egui::CollapsingHeader::new("Raw Command Output (JSON)")
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.vm_output)
                            .desired_rows(8)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            });
    }
}
