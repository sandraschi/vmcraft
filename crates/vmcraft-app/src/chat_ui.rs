//! In-app Chat right-dock (`Window -> Chat`, `Ctrl+J`) following
//! CRAFT_SKILLS_AND_CHAT_STANDARD section 3:
//! - Bounded right-dock width (280..480px) with wrap_mode = Wrap
//! - Preprompt grounded in bundled skills + live VM status + selected VM
//! - Native tool-calling loop (up to 6 rounds): read-only tools run directly;
//!   mutating tools show an inline Confirm Card ("Allow once" / "Deny")
//! - View prompt transparency pane + token estimate meter + Tools on/off toggle
//! - Cloud privacy banner + first-send confirm
//! - Real errors with Retry / Settings buttons (never invented fallback text)
//! - Optional JSONL transcript persistence under %LOCALAPPDATA%\vmcraft\chat\

use craft_biz_ui::i18n::{t, ChromeKey};
use craft_biz_ui::skins::{skin_card, status_led};
use eframe::egui::{self, RichText};
use serde_json::json;
use vmcraft_core::llm::{chat_turn_with_tools, ChatMessage, ChatTurnReply, ToolCall, ToolSpec};
use vmcraft_core::{dispatch, parse_command};

use crate::app::{AppMessage, Page, VmApp};
use crate::theme::{render_badge, Palette, ACCENT_AMBER, ACCENT_CYAN};

const MAX_TOOL_ROUNDS: usize = 6;

#[derive(Debug, Clone)]
pub struct ChatEntry {
    pub role: String,
    pub content: String,
    pub is_error: bool,
    pub tool_args: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PendingToolConfirm {
    pub call: ToolCall,
    pub effect: String,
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
    pub round: usize,
    pub pending_confirm: Option<PendingToolConfirm>,
}

/// Canonical tool specs exposed to the in-app Chat dock.
/// `read_only: true` tools run directly; `read_only: false` require an inline Confirm Card.
pub fn vmcraft_chat_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "status",
            description: "Check VirtualBox and Hyper-V availability on this host (read-only).",
            parameters: json!({"type": "object", "properties": {}}),
            read_only: true,
        },
        ToolSpec {
            name: "vm.list",
            description: "List all registered VirtualBox and Hyper-V VMs with live running state (read-only).",
            parameters: json!({"type": "object", "properties": {"limit": {"type": "integer"}}}),
            read_only: true,
        },
        ToolSpec {
            name: "vm.info",
            description: "Show hardware and state details for a named VM (read-only).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}}, "required": ["vm"]}),
            read_only: true,
        },
        ToolSpec {
            name: "vm.ip",
            description: "Query guest IPv4 address for a running VM (read-only).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}}, "required": ["vm"]}),
            read_only: true,
        },
        ToolSpec {
            name: "snapshot.list",
            description: "List VirtualBox snapshots for a VM (read-only).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}}, "required": ["vm"]}),
            read_only: true,
        },
        ToolSpec {
            name: "hyperv.snapshot.list",
            description: "List Hyper-V checkpoints for a VM (read-only).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}}, "required": ["vm"]}),
            read_only: true,
        },
        ToolSpec {
            name: "network.list",
            description: "List host-only virtual networks (read-only).",
            parameters: json!({"type": "object", "properties": {}}),
            read_only: true,
        },
        ToolSpec {
            name: "disk.list",
            description: "List registered virtual disks (read-only).",
            parameters: json!({"type": "object", "properties": {}}),
            read_only: true,
        },
        ToolSpec {
            name: "host.info",
            description: "Show host CPU, RAM, and virtualization telemetry (read-only).",
            parameters: json!({"type": "object", "properties": {}}),
            read_only: true,
        },
        ToolSpec {
            name: "iso.list",
            description: "List local ISO images in ~/.vmcraft/isos (read-only).",
            parameters: json!({"type": "object", "properties": {}}),
            read_only: true,
        },
        ToolSpec {
            name: "vm.start",
            description: "Start a VirtualBox VM headless (mutating - requires user confirm).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}}, "required": ["vm"]}),
            read_only: false,
        },
        ToolSpec {
            name: "vm.stop",
            description: "Stop a VirtualBox VM (mutating - requires user confirm).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}, "force": {"type": "boolean"}}, "required": ["vm"]}),
            read_only: false,
        },
        ToolSpec {
            name: "snapshot.create",
            description: "Create a VirtualBox snapshot (mutating - requires user confirm).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}, "snap": {"type": "string"}}, "required": ["vm", "snap"]}),
            read_only: false,
        },
        ToolSpec {
            name: "snapshot.restore",
            description: "Restore a VirtualBox snapshot (mutating - requires user confirm).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}, "snap": {"type": "string"}}, "required": ["vm", "snap"]}),
            read_only: false,
        },
        ToolSpec {
            name: "hyperv.start",
            description: "Start a Hyper-V VM (mutating - requires user confirm).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}}, "required": ["vm"]}),
            read_only: false,
        },
        ToolSpec {
            name: "hyperv.stop",
            description: "Stop a Hyper-V VM (mutating - requires user confirm).",
            parameters: json!({"type": "object", "properties": {"vm": {"type": "string"}, "force": {"type": "boolean"}}, "required": ["vm"]}),
            read_only: false,
        },
    ]
}

fn is_read_only_tool(name: &str) -> bool {
    vmcraft_chat_tools()
        .iter()
        .find(|t| t.name == name)
        .map(|t| t.read_only)
        .unwrap_or(false)
}

fn tool_effect_summary(name: &str, args: &serde_json::Value) -> String {
    let vm = args.get("vm").and_then(|v| v.as_str()).unwrap_or("?");
    let snap = args.get("snap").and_then(|v| v.as_str()).unwrap_or("");
    match name {
        "vm.start" => format!("Start VirtualBox VM '{vm}' headless"),
        "vm.stop" => format!("Stop VirtualBox VM '{vm}'"),
        "snapshot.create" => format!("Create snapshot '{snap}' on VM '{vm}'"),
        "snapshot.restore" => format!("Restore snapshot '{snap}' on VM '{vm}'"),
        "hyperv.start" => format!("Start Hyper-V VM '{vm}'"),
        "hyperv.stop" => format!("Stop Hyper-V VM '{vm}'"),
        _ => format!("Run mutating command '{name}'"),
    }
}

impl VmApp {
    pub(crate) fn build_chat_preprompt(&self) -> String {
        let mut parts = Vec::new();
        parts.push(
            "You are the vmcraft workstation assistant. Follow these rules strictly:\n\
             - Answer from the bundled skill, tool results, and live workstation state below.\n\
             - Say when you do not know. Never invent tool names, VM names, or statuses.\n\
             - Quote the tool result you relied on.\n\
             - Changing VM state requires calling a tool, which the user will confirm."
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

    fn build_chat_messages(&self) -> Vec<ChatMessage> {
        let mut messages = vec![ChatMessage::system(self.build_chat_preprompt())];
        for e in self.chat.entries.iter().filter(|e| !e.is_error) {
            let role = if e.role == "tool" {
                "user".to_string()
            } else {
                e.role.clone()
            };
            messages.push(ChatMessage {
                role,
                content: e.content.clone(),
            });
        }
        messages
    }

    pub(crate) fn spawn_chat_turn(&mut self) {
        let messages = self.build_chat_messages();
        let settings = self.llm_settings.clone();
        let api_key = if self.llm_api_key_input.trim().is_empty() {
            None
        } else {
            Some(self.llm_api_key_input.clone())
        };
        let tools = if settings.tools_enabled && self.chat.round < MAX_TOOL_ROUNDS {
            vmcraft_chat_tools()
        } else {
            Vec::new()
        };
        self.chat.busy = true;
        self.spawn_task(move |tx| async move {
            let res = chat_turn_with_tools(&settings, api_key, messages, &tools)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppMessage::ChatTurn(res));
        });
    }

    pub(crate) fn handle_chat_turn(&mut self, res: Result<ChatTurnReply, String>) {
        self.chat.busy = false;
        match res {
            Ok(ChatTurnReply::Text(reply)) => {
                self.chat.round = 0;
                if self.llm_settings.save_transcripts {
                    append_transcript("assistant", &reply);
                }
                self.chat.entries.push(ChatEntry {
                    role: "assistant".to_string(),
                    content: reply,
                    is_error: false,
                    tool_args: None,
                });
            }
            Ok(ChatTurnReply::ToolCalls(calls)) => {
                let Some(first) = calls.into_iter().next() else {
                    return;
                };
                if is_read_only_tool(&first.name) {
                    self.execute_chat_tool_call(first, false);
                } else {
                    let effect = tool_effect_summary(&first.name, &first.arguments);
                    self.chat.pending_confirm = Some(PendingToolConfirm {
                        call: first,
                        effect,
                    });
                }
            }
            Err(e) => {
                self.chat.round = 0;
                self.chat.entries.push(ChatEntry {
                    role: "error".to_string(),
                    content: e,
                    is_error: true,
                    tool_args: None,
                });
            }
        }
    }

    pub(crate) fn execute_chat_tool_call(&mut self, call: ToolCall, confirmed: bool) {
        let mut params = call.arguments.clone();
        if confirmed {
            if let Some(obj) = params.as_object_mut() {
                obj.insert("confirm".to_string(), json!(true));
            }
        }
        let name = call.name.clone();
        let args_str = serde_json::to_string_pretty(&call.arguments).unwrap_or_default();
        self.chat.busy = true;
        self.chat.round += 1;
        self.spawn_task(move |tx| async move {
            let val = match parse_command(&name, &params) {
                Ok(cmd) => dispatch(cmd).await,
                Err(e) => json!({"status": "error", "reason": e}),
            };
            let _ = tx.send(AppMessage::ChatToolResult {
                name,
                args: args_str,
                value: val,
            });
        });
    }

    pub(crate) fn handle_chat_tool_result(
        &mut self,
        name: String,
        args: String,
        value: serde_json::Value,
    ) {
        let pretty = serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
        let clipped: String = pretty.chars().take(1800).collect();
        self.chat.entries.push(ChatEntry {
            role: "tool".to_string(),
            content: format!("Tool `{name}` result:\n{clipped}"),
            is_error: false,
            tool_args: Some(args),
        });
        if self.llm_settings.save_transcripts {
            append_transcript("tool", &format!("{name}: {clipped}"));
        }
        self.spawn_chat_turn();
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
                tool_args: None,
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
                tool_args: None,
            });
            return;
        }

        self.chat.round = 0;
        self.chat.pending_confirm = None;
        self.chat.last_user_prompt = trimmed.clone();
        self.chat.entries.push(ChatEntry {
            role: "user".to_string(),
            content: trimmed.clone(),
            is_error: false,
            tool_args: None,
        });
        if self.llm_settings.save_transcripts {
            append_transcript("user", &trimmed);
        }
        self.spawn_chat_turn();
    }

    pub(crate) fn render_chat_dock(&mut self, ui: &mut egui::Ui, pal: Palette) {
        if !self.chat.open {
            return;
        }
        let loc = self.locale_state.locale;
        let skin_pal = self.skin_state.palette();
        egui::Panel::right("vmcraft_chat_dock")
            .default_size(360.0)
            .min_size(280.0)
            .max_size(480.0)
            .resizable(true)
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                // Header
                ui.horizontal_wrapped(|ui| {
                    status_led(
                        ui,
                        if self.chat.busy {
                            ACCENT_AMBER
                        } else if self.llm_settings.model.trim().is_empty() {
                            pal.text_muted
                        } else {
                            pal.ok_fg
                        },
                    );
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
                    let tools_lbl = if self.llm_settings.tools_enabled {
                        "Tools: ON"
                    } else {
                        "Tools: OFF"
                    };
                    if ui.small_button(tools_lbl).clicked() {
                        self.llm_settings.tools_enabled = !self.llm_settings.tools_enabled;
                        let _ = self.llm_settings.save("vmcraft");
                    }
                    if ui.small_button("View prompt").clicked() {
                        self.chat.show_prompt = !self.chat.show_prompt;
                    }
                    if ui.small_button(t(ChromeKey::Clear, loc)).clicked() {
                        self.chat.entries.clear();
                        self.chat.pending_confirm = None;
                        self.chat.round = 0;
                    }
                    if ui.small_button("x").on_hover_text("Close Chat (Ctrl+J)").clicked() {
                        self.chat.open = false;
                    }
                });

                let preprompt = self.build_chat_preprompt();
                let est_tokens = preprompt.len() / 4;
                ui.label(
                    RichText::new(format!(
                        "Preprompt: ~{est_tokens} tokens / 16384 ctx | Tools: {}",
                        if self.llm_settings.tools_enabled {
                            "10 read-only + 6 gated"
                        } else {
                            "off (Q&A only)"
                        }
                    ))
                    .small()
                    .color(pal.text_muted),
                );

                // Cloud privacy banner
                if self.llm_settings.provider.is_cloud() {
                    ui.add_space(4.0);
                    skin_card(ui, &skin_pal, |ui| {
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
                    skin_card(ui, &skin_pal, |ui| {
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

                let mut pending_send: Option<String> = None;
                let mut open_settings = false;
                let mut do_retry = false;
                let mut confirm_decision: Option<bool> = None;

                egui::Panel::bottom("vmcraft_chat_input").show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let send_clicked = ui
                            .add_enabled(
                                !self.chat.busy
                                    && self.chat.pending_confirm.is_none()
                                    && !self.chat.input.trim().is_empty(),
                                egui::Button::new(t(ChromeKey::Send, loc)),
                            )
                            .clicked();
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.chat.input)
                                .hint_text("Ask about VMs, snapshots, IP, or workflows...")
                                .desired_width(f32::INFINITY),
                        );
                        let enter_pressed =
                            resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if (send_clicked || enter_pressed)
                            && !self.chat.busy
                            && self.chat.pending_confirm.is_none()
                        {
                            pending_send = Some(std::mem::take(&mut self.chat.input));
                        }
                    });
                });

                egui::ScrollArea::vertical()
                    .id_salt("vmcraft_chat_messages")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if self.chat.entries.is_empty() {
                            ui.label(
                                RichText::new(
                                    "Ask about your VirtualBox/Hyper-V VMs, snapshots, port forwarding, or Linux dogfooding workflows. Read-only tools run directly; mutating tools ask before executing.",
                                )
                                .small()
                                .color(pal.text_muted),
                            );
                        }
                        for (idx, entry) in self.chat.entries.iter().enumerate() {
                            ui.add_space(4.0);
                            skin_card(ui, &skin_pal, |ui| {
                                ui.set_width(ui.available_width());
                                if entry.role == "tool" {
                                    egui::CollapsingHeader::new(
                                        RichText::new("Tool Call Result")
                                            .small()
                                            .strong()
                                            .color(ACCENT_CYAN),
                                    )
                                    .id_salt(format!("chat_tool_card_{idx}"))
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        if let Some(ref args) = entry.tool_args {
                                            ui.label(
                                                RichText::new(format!("Args: {args}"))
                                                    .monospace()
                                                    .small()
                                                    .color(pal.text_muted),
                                            );
                                        }
                                        ui.label(
                                            RichText::new(&entry.content)
                                                .monospace()
                                                .small()
                                                .color(pal.text_primary),
                                        );
                                    });
                                } else {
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
                                            if ui.small_button(t(ChromeKey::Settings, loc)).clicked()
                                            {
                                                open_settings = true;
                                            }
                                        });
                                    }
                                }
                            });
                        }

                        // Inline Confirm Card for mutating tool calls
                        if let Some(ref pending) = self.chat.pending_confirm {
                            ui.add_space(6.0);
                            skin_card(ui, &skin_pal, |ui| {
                                ui.set_width(ui.available_width());
                                render_badge(
                                    ui,
                                    "CONFIRM MUTATING TOOL",
                                    pal.warn_bg,
                                    ACCENT_AMBER,
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(&pending.effect)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        pending.call.name, pending.call.arguments
                                    ))
                                    .monospace()
                                    .small()
                                    .color(pal.text_muted),
                                );
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if ui.button("Allow once").clicked() {
                                        confirm_decision = Some(true);
                                    }
                                    if ui.button("Deny").clicked() {
                                        confirm_decision = Some(false);
                                    }
                                });
                            });
                        }

                        if self.chat.busy {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new("Waiting for model / tool...").weak());
                            });
                        }
                    });

                if open_settings {
                    self.page = Page::Settings;
                }
                if let Some(allow) = confirm_decision {
                    if let Some(pending) = self.chat.pending_confirm.take() {
                        if allow {
                            self.execute_chat_tool_call(pending.call, true);
                        } else {
                            self.chat.entries.push(ChatEntry {
                                role: "tool".to_string(),
                                content: format!(
                                    "Tool `{}` denied by user; no changes were made.",
                                    pending.call.name
                                ),
                                is_error: false,
                                tool_args: None,
                            });
                            self.spawn_chat_turn();
                        }
                    }
                } else if let Some(msg) = pending_send {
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
