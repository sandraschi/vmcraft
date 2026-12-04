//! Modal overlays: Command Palette, Keyboard Shortcuts, Licenses & Notices, and About.

use crate::app::{Page, VmApp};
use crate::parsers::filter_palette_commands;
use eframe::egui::{self, RichText};
use vmcraft_core::Command;

impl VmApp {
    pub(crate) fn render_modals(&mut self, ui: &mut egui::Ui) {
        // Command Palette modal (Ctrl+K / Ctrl+Shift+P)
        if self.show_palette {
            let mut open = self.show_palette;
            let mut exec_cmd: Option<(String, Command)> = None;
            egui::Window::new("Command Palette")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .show(ui.ctx(), |ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.palette_query)
                            .hint_text(
                                "Type a command ID or keyword (e.g. vm.list, firecracker, snapshot)...",
                            )
                            .desired_width(f32::INFINITY),
                    );
                    resp.request_focus();
                    let matches = filter_palette_commands(&self.palette_query);
                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if enter_pressed {
                        if let Some((id, _, _)) = matches.first() {
                            if let Ok(cmd) = vmcraft_core::parse_command(id, &serde_json::json!({}))
                            {
                                exec_cmd = Some((format!("Palette: {id}"), cmd));
                                self.show_palette = false;
                            } else {
                                self.bus_cmd = id.clone();
                                self.bus_params = "{}".to_string();
                                self.page = Page::Commands;
                                self.show_palette = false;
                            }
                        }
                    }
                    ui.separator();
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        for (id, label, desc) in matches.into_iter().take(20) {
                            if ui
                                .selectable_label(false, format!("{id}  -  {label} ({desc})"))
                                .clicked()
                            {
                                self.bus_cmd = id;
                                self.bus_params = "{}".to_string();
                                self.page = Page::Commands;
                                self.show_palette = false;
                            }
                        }
                    });
                });
            if !open {
                self.show_palette = false;
            }
            if let Some((title, cmd)) = exec_cmd {
                self.spawn_command(title, cmd);
            }
        }

        // Keyboard Shortcuts modal (F1 / Ctrl+/)
        if self.show_shortcuts {
            let mut open = self.show_shortcuts;
            egui::Window::new("Keyboard Shortcuts")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    egui::Grid::new("shortcuts_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Ctrl+K / Ctrl+Shift+P").strong());
                            ui.label("Open Command Palette");
                            ui.end_row();
                            ui.label(RichText::new("F1 / Ctrl+/").strong());
                            ui.label("Open Keyboard Shortcuts");
                            ui.end_row();
                            ui.label(RichText::new("F5").strong());
                            ui.label("Refresh Hypervisors & VM List");
                            ui.end_row();
                            ui.label(RichText::new("Ctrl+MouseWheel / Ctrl+= / Ctrl+-").strong());
                            ui.label("Zoom In / Out");
                            ui.end_row();
                            ui.label(RichText::new("Ctrl+1").strong());
                            ui.label("Reset Zoom (100%)");
                            ui.end_row();
                            ui.label(RichText::new("Ctrl+B").strong());
                            ui.label("Show / Hide Tab Bar");
                            ui.end_row();
                            ui.label(RichText::new("Ctrl+Q").strong());
                            ui.label("Quit Application");
                            ui.end_row();
                        });
                });
            self.show_shortcuts = open;
        }

        // Licenses & Notices modal
        if self.show_licenses {
            let mut open = self.show_licenses;
            egui::Window::new("Licenses & Notices")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label("Dual-licensed under MIT OR Apache-2.0.");
                    ui.label("Zero-unwrap / zero-panic workspace clippy policy enforced.");
                    ui.label("Independent community ArtCraft workstation (not affiliated with Storyteller / Storytold).");
                });
            self.show_licenses = open;
        }

        // About modal
        if self.show_about {
            let mut open = self.show_about;
            egui::Window::new("About vmcraft")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.heading(format!("vmcraft v{}", env!("CARGO_PKG_VERSION")));
                    ui.label("Pure-Rust ArtCraft VM Workstation (L1 Core + L2 CLI/MCP + L3 egui).");
                    ui.label("Supports VirtualBox 7+, Windows Hyper-V, WSL2 Firecracker KVM, and Linux/UEFI/Fido ISO Library.");
                });
            self.show_about = open;
        }
    }
}
