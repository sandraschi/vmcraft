//! In-app Chat right-dock (`Window -> Chat`, `Ctrl+J`) following
//! CRAFT_SKILLS_AND_CHAT_STANDARD section 3:
//! - Bounded right-dock width (280..480px) with wrap_mode = Wrap
//! - Preprompt grounded in bundled skills + live VM status + selected VM
//! - View prompt transparency modal/pane + token estimate meter
//! - Cloud privacy banner + first-send confirm
//! - Real errors with Retry / Settings buttons (never invented fallback text)
//! - Optional JSONL transcript persistence under %LOCALAPPDATA%\vmcraft\chat\

use craft_biz_ui::i18n::{t, ChromeKey};
use eframe::egui::{self, RichText};
use serde_json::json;
use vmcraft_core::llm::{chat_with_settings, ChatMessage};

use crate::app::{AppMessage, Page, VmApp};
use crate::theme::{card_frame, render_badge, Palette, ACCENT_AMBER, ACCENT_CYAN};

#[derive(Debug, Clone)]
pub struct ChatEntry {
    pub role: String,
    pub content: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ChatDockState {
    pub open: bool,
    pub input: String,
    pub entries: Vec<ChatEntry>,
    pub busy: bool,
    pub show_prompt: bool,
    pub cloud_confirmed: bool,
    pub last_user_prompt: String,
}

impl VmApp {
    pub(crate) fn build_chat_preprompt(&self) -> String {
        let mut parts = Vec::new();
        parts.push(
            "You are the vmcraft workstation assistant. Follow these rules strictly:\n\
             - Answer from the bundled skill and live workstation state below.\n\
             - Say when you do not know. Never invent tool names, VM names, or statuses.\n\
             - Mutating VM actions require explicit user confirmation (--yes / confirm: true)."
                .to_string(),
        );

        for sk in vmcraft_core::skills::list_skills() {
            parts.push(format!("## Bundled Skill: {}\n{}", sk.name, sk.markdown));
        }

        let total_vms = self.vms.len();
        let running: Vec<&str> = self
            .vms
            .iter()
            .filter(|v| v.state.eq_ignore_ascii_case("running"))
            .map(|v| v.name.as_str())
            .collect();
        let vm_names: Vec<String> = self
            .vms
            .iter()
            .take(25)
            .map(|v| format!("{} ({}, {})", v.name, v.provider, v.state))
            .collect();
        parts.push(format!(
            "## Live Workstation Status\nHypervisors: {}\nTotal VMs: {total_vms} (running: {})\nVMs: {}\nAirgap active: {}\nMutate gate enabled: {}",
            self.status,
            if running.is_empty() {
                "none".to_string()
            } else {
                running.join(", ")
            },
            if vm_names.is_empty() {
                "none".to_string()
            } else {
                vm_names.join("; ")
            },
            self.airgap_active,
            self.mutate_confirm,
        ));

        if !self.vm_name.trim().is_empty() {
            parts.push(format!("## Selected VM\n{}", self.vm_name.trim()));
        }

        if !self.llm_settings.user_extra_prompt.trim().is_empty() {
            parts.push(format!(
                "## User Extra Instructions\n{}",
                self.llm_settings.user_extra_prompt.trim()
            ));
        }

        parts.join("\n\n")
    }

    pub(crate) fn send_chat_message(&mut self, text: String) {
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() || self.chat.busy {
            return;
        }
        if self.llm_settings.model.trim().is_empty() {
            self.chat.entries.push(ChatEntry {
                role: "error".to_string(),
                content:
                    "No model selected. Open Settings (Ctrl+,) and pick a local or cloud model."
                        .to_string(),
                is_error: true,
            });
            return;
        }
        if self.llm_settings.provider.is_cloud() && !self.chat.cloud_confirmed {
            self.chat.entries.push(ChatEntry {
                role: "error".to_string(),
                content: format!(
                    "Cloud provider ({}) requires confirming data sharing before first send.",
                    self.llm_settings.provider.label()
                ),
                is_error: true,
            });
            return;
        }

        self.chat.last_user_prompt = trimmed.clone();
        self.chat.entries.push(ChatEntry {
            role: "user".to_string(),
            content: trimmed.clone(),
            is_error: false,
        });
        if self.llm_settings.save_transcripts {
            append_transcript("user", &trimmed);
        }

        let mut messages = vec![ChatMessage::system(self.build_chat_preprompt())];
        for e in self.chat.entries.iter().filter(|e| !e.is_error) {
            messages.push(ChatMessage {
                role: e.role.clone(),
                content: e.content.clone(),
            });
        }

        let settings = self.llm_settings.clone();
        let api_key = if self.llm_api_key_input.trim().is_empty() {
            None
        } else {
            Some(self.llm_api_key_input.clone())
        };
        self.chat.busy = true;
        self.spawn_task(move |tx| async move {
            let res = chat_with_settings(&settings, api_key, messages)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppMessage::ChatReply(res));
        });
    }

    pub(crate) fn render_chat_dock(&mut self, ui: &mut egui::Ui, pal: Palette) {
        if !self.chat.open {
            return;
        }
        let loc = self.locale_state.locale;
        egui::Panel::right("vmcraft_chat_dock")
            .default_size(360.0)
            .min_size(280.0)
            .max_size(480.0)
            .resizable(true)
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                // Header
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(t(ChromeKey::Chat, loc))
                            .strong()
                            .size(15.0)
                            .color(pal.text_primary),
                    );
                    let pill = if self.llm_settings.model.trim().is_empty() {
                        format!("{}: (no model)", self.llm_settings.provider.id())
                    } else {
                        format!(
                            "{}: {}",
                            self.llm_settings.provider.id(),
                            self.llm_settings.model.trim()
                        )
                    };
                    if ui
                        .small_button(RichText::new(pill).color(ACCENT_CYAN))
                        .on_hover_text("Open LLM & Chat Settings (Ctrl+,)")
                        .clicked()
                    {
                        self.page = Page::Settings;
                    }
                    if ui.small_button("View prompt").clicked() {
                        self.chat.show_prompt = !self.chat.show_prompt;
                    }
                    if ui.small_button(t(ChromeKey::Clear, loc)).clicked() {
                        self.chat.entries.clear();
                    }
                    if ui.small_button("x").on_hover_text("Close Chat (Ctrl+J)").clicked() {
                        self.chat.open = false;
                    }
                });

                let preprompt = self.build_chat_preprompt();
                let est_tokens = preprompt.len() / 4;
                ui.label(
                    RichText::new(format!(
                        "Preprompt: ~{est_tokens} tokens / 16384 ctx (skill + live VMs)"
                    ))
                    .small()
                    .color(pal.text_muted),
                );

                // Cloud privacy banner
                if self.llm_settings.provider.is_cloud() {
                    ui.add_space(4.0);
                    card_frame(pal).show(ui, |ui| {
                        render_badge(
                            ui,
                            &format!(
                                "CLOUD: sends app data to {}",
                                self.llm_settings.provider.label()
                            ),
                            pal.warn_bg,
                            ACCENT_AMBER,
                        );
                        ui.checkbox(
                            &mut self.chat.cloud_confirmed,
                            "I confirm sending VM status to this cloud provider",
                        );
                    });
                }

                if self.chat.show_prompt {
                    ui.add_space(4.0);
                    card_frame(pal).show(ui, |ui| {
                        ui.label(
                            RichText::new("Exact System Preprompt").strong().color(pal.accent),
                        );
                        egui::ScrollArea::vertical()
                            .id_salt("chat_preprompt_scroll")
                            .max_height(150.0)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(&preprompt)
                                        .monospace()
                                        .small()
                                        .color(pal.text_muted),
                                );
                            });
                    });
                }

                ui.separator();

                // Input bar pinned at bottom using Layout::right_to_left per egui 0.37 guardrail
                let mut pending_send: Option<String> = None;
                let mut open_settings = false;
                let mut do_retry = false;

                egui::Panel::bottom("vmcraft_chat_input").show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let send_clicked = ui
                            .add_enabled(
                                !self.chat.busy && !self.chat.input.trim().is_empty(),
                                egui::Button::new(t(ChromeKey::Send, loc)),
                            )
                            .clicked();
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.chat.input)
                                .hint_text("Ask about VMs, snapshots, ISO, or workflows...")
                                .desired_width(f32::INFINITY),
                        );
                        let enter_pressed =
                            resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if (send_clicked || enter_pressed) && !self.chat.busy {
                            pending_send = Some(std::mem::take(&mut self.chat.input));
                        }
                    });
                });

                // Messages scroll area
                egui::ScrollArea::vertical()
                    .id_salt("vmcraft_chat_messages")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if self.chat.entries.is_empty() {
                            ui.label(
                                RichText::new(
                                    "Ask about your VirtualBox/Hyper-V VMs, snapshots, port forwarding, or Linux dogfooding workflows.",
                                )
                                .small()
                                .color(pal.text_muted),
                            );
                        }
                        for entry in &self.chat.entries {
                            ui.add_space(4.0);
                            card_frame(pal).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let header_color = if entry.is_error {
                                    egui::Color32::from_rgb(248, 113, 113)
                                } else if entry.role == "user" {
                                    pal.accent
                                } else {
                                    pal.ok_fg
                                };
                                ui.label(
                                    RichText::new(entry.role.to_uppercase())
                                        .small()
                                        .strong()
                                        .color(header_color),
                                );
                                ui.label(RichText::new(&entry.content).color(pal.text_primary));
                                if entry.is_error {
                                    ui.horizontal(|ui| {
                                        if ui.small_button(t(ChromeKey::Retry, loc)).clicked() {
                                            do_retry = true;
                                        }
                                        if ui.small_button(t(ChromeKey::Settings, loc)).clicked() {
                                            open_settings = true;
                                        }
                                    });
                                }
                            });
                        }
                        if self.chat.busy {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new("Waiting for model...").weak());
                            });
                        }
                    });

                if open_settings {
                    self.page = Page::Settings;
                }
                if let Some(msg) = pending_send {
                    self.send_chat_message(msg);
                } else if do_retry && !self.chat.last_user_prompt.is_empty() {
                    let retry_msg = self.chat.last_user_prompt.clone();
                    self.send_chat_message(retry_msg);
                }
            });
    }
}

pub(crate) fn append_transcript(role: &str, content: &str) {
    let base = std::env::var("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("."));
    let dir = base.join("vmcraft").join("chat");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let path = dir.join(format!("{day}.jsonl"));
    let line = json!({
        "ts": chrono::Utc::now().to_rfc3339(),
        "role": role,
        "content": content,
    });
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        use std::io::Write;
        let _ = writeln!(f, "{line}");
    }
}
