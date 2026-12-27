//! Dedicated full-window Settings page (`Ctrl+,`) for vmcraft:
//! - Appearance & Skins (`craft_biz_ui::skins::skin_settings_card`)
//! - Language (`craft_biz_ui::i18n::locale_selector`, 7 fleet locales)
//! - LLM & Chat settings with live Ollama/LM Studio discovery, BYOK key input, Test Connection
//! - Agentic DE Coop (MCP) card for Antigravity / Claude / Cursor without an API key

use craft_biz_ui::i18n::{locale_selector, t, ChromeKey};
use craft_biz_ui::skins::{skin_card, skin_settings_card};
use eframe::egui::{self, RichText};
use vmcraft_core::llm::{env_key_presence, Provider};

use crate::app::VmApp;
use crate::theme::{render_badge, Palette, ACCENT_CYAN, ACCENT_EMERALD};

impl VmApp {
    pub(crate) fn render_settings_page(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let loc = self.locale_state.locale;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(t(ChromeKey::Settings, loc))
                    .size(18.0)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new("Appearance, Language (7 locales), LLM & Chat, and Agentic DE Coop")
                    .small()
                    .color(pal.text_muted),
            );
        });
        ui.add_space(8.0);

        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .show(ui, |ui| {
                // 1. Appearance & Skins (craft-biz-ui)
                skin_settings_card(ui, &mut self.skin_state);
                let skin_pal = self.skin_state.palette();
                ui.add_space(10.0);

                // 2. Language (7 fleet locales)
                skin_card(ui, &skin_pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Language / Sprache / Idioma / \u{8a00}\u{8a9e}")
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.add_space(12.0);
                        let mut selected = self.locale_state.locale;
                        if locale_selector(ui, "vmcraft_settings_locale", &mut selected) {
                            self.locale_state.select(selected);
                        }
                        ui.label(
                            RichText::new(format!(
                                "Active: {} ({})",
                                self.locale_state.locale.display_name(),
                                self.locale_state.locale.code()
                            ))
                            .small()
                            .color(pal.text_muted),
                        );
                    });
                });
                ui.add_space(10.0);

                // 3. LLM & Chat Settings (two-column layout per CRAFT_SKILLS_AND_CHAT_STANDARD 3.9)
                skin_card(ui, &skin_pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(t(ChromeKey::LlmSettings, loc))
                                .size(15.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.add_space(8.0);
                        if ui.button("Discover Local Models").clicked() {
                            self.spawn_llm_discovery();
                        }
                        if ui.button("Test Connection").clicked() {
                            self.spawn_llm_test();
                        }
                        if ui.button(t(ChromeKey::Save, loc)).clicked() {
                            match self.llm_settings.save("vmcraft") {
                                Ok(()) => {
                                    self.llm_status_note =
                                        "Saved LLM settings to %LOCALAPPDATA%\\vmcraft\\llm_settings.json"
                                            .to_string();
                                }
                                Err(e) => {
                                    self.llm_status_note = format!("Save failed: {e}");
                                }
                            }
                        }
                    });
                    if !self.llm_status_note.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&self.llm_status_note)
                                .small()
                                .color(pal.accent),
                        );
                    }
                    ui.add_space(8.0);

                    ui.columns(2, |cols| {
                        // Left column: Live Discovery & Clickable Model Picker
                        cols[0].label(
                            RichText::new("Live Local Discovery (Ollama / LM Studio)")
                                .strong()
                                .color(pal.text_primary),
                        );
                        cols[0].label(
                            RichText::new(&self.llm_discovery.note)
                                .small()
                                .color(pal.text_muted),
                        );
                        cols[0].add_space(6.0);

                        if self.llm_discovery.models.is_empty() {
                            cols[0].label(
                                RichText::new(
                                    "No local models discovered yet. Click 'Discover Local Models' or configure a cloud provider.",
                                )
                                .small()
                                .color(pal.text_muted),
                            );
                        } else {
                            let models_snapshot = self.llm_discovery.models.clone();
                            for m in &models_snapshot {
                                cols[0].horizontal(|ui| {
                                    let active = self.llm_settings.provider == m.provider
                                        && self.llm_settings.model == m.name;
                                    let size_txt = m
                                        .size_gb
                                        .map(|g| format!(" ({g:.1} GB)"))
                                        .unwrap_or_default();
                                    let label = format!("{}{size_txt}", m.name);
                                    if m.is_embedding {
                                        ui.add_enabled(
                                            false,
                                            egui::Button::new(format!("{label} [embed]")),
                                        );
                                    } else if ui.selectable_label(active, label).clicked() {
                                        self.llm_settings.provider = m.provider;
                                        self.llm_settings.model = m.name.clone();
                                        let _ = self.llm_settings.save("vmcraft");
                                    }
                                    if m.loaded_in_vram {
                                        render_badge(ui, "VRAM", pal.ok_bg, pal.ok_fg);
                                    }
                                    render_badge(
                                        ui,
                                        m.provider.id(),
                                        pal.muted_pill_bg,
                                        pal.muted_pill_fg,
                                    );
                                });
                            }
                        }

                        cols[0].add_space(10.0);
                        cols[0].label(
                            RichText::new("Environment API Key Presence (values never displayed)")
                                .strong()
                                .color(pal.text_primary),
                        );
                        cols[0].horizontal_wrapped(|ui| {
                            for (env_name, present) in env_key_presence() {
                                let (bg, fg, tag) = if present {
                                    (pal.ok_bg, pal.ok_fg, format!("{env_name}: SET"))
                                } else {
                                    (
                                        pal.muted_pill_bg,
                                        pal.muted_pill_fg,
                                        format!("{env_name}: unset"),
                                    )
                                };
                                render_badge(ui, &tag, bg, fg);
                            }
                        });

                        // Right column: Provider, Base URL, Model, BYOK Key, Options
                        cols[1].label(
                            RichText::new("Provider & Model Configuration")
                                .strong()
                                .color(pal.text_primary),
                        );
                        cols[1].add_space(4.0);
                        egui::Grid::new("llm_cfg_grid")
                            .num_columns(2)
                            .spacing([8.0, 6.0])
                            .show(&mut cols[1], |ui| {
                                ui.label("Provider");
                                egui::ComboBox::from_id_salt("vmcraft_llm_provider")
                                    .selected_text(self.llm_settings.provider.label())
                                    .show_ui(ui, |ui| {
                                        for p in Provider::ALL {
                                            if ui
                                                .selectable_value(
                                                    &mut self.llm_settings.provider,
                                                    p,
                                                    p.label(),
                                                )
                                                .changed()
                                            {
                                                self.llm_settings.model.clear();
                                                self.llm_settings.base_url.clear();
                                            }
                                        }
                                    });
                                ui.end_row();

                                ui.label("Base URL");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.llm_settings.base_url)
                                        .hint_text(self.llm_settings.provider.default_base())
                                        .desired_width(260.0),
                                );
                                ui.end_row();

                                ui.label("Model");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.llm_settings.model)
                                        .hint_text("pick from discovery or type model id")
                                        .desired_width(260.0),
                                );
                                ui.end_row();

                                ui.label("API Key (BYOK)");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.llm_api_key_input)
                                        .password(true)
                                        .hint_text("empty = use environment variable")
                                        .desired_width(260.0),
                                );
                                ui.end_row();
                            });

                        cols[1].add_space(6.0);
                        cols[1].checkbox(
                            &mut self.llm_settings.tools_enabled,
                            "Enable tool context in Chat",
                        );
                        cols[1].checkbox(
                            &mut self.llm_settings.save_transcripts,
                            "Save chat transcripts (%LOCALAPPDATA%\\vmcraft\\chat\\)",
                        );
                        cols[1].add_space(4.0);
                        cols[1].label(
                            RichText::new("Extra system instructions (appended to preprompt)")
                                .small()
                                .color(pal.text_muted),
                        );
                        cols[1].add(
                            egui::TextEdit::multiline(&mut self.llm_settings.user_extra_prompt)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY),
                        );
                    });
                });
                ui.add_space(10.0);

                // 4. Agentic DE Coop (MCP) card
                skin_card(ui, &skin_pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Agentic DE Coop (MCP)")
                                .size(15.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                        render_badge(ui, "NO API KEY NEEDED", pal.ok_bg, ACCENT_EMERALD);
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Run vmcraft tools and bundled skills directly inside Antigravity, Claude Desktop, or Cursor over stdio MCP:",
                        )
                        .small()
                        .color(pal.text_muted),
                    );
                    ui.add_space(6.0);
                    for (label, cmd) in [
                        ("Stdio MCP server", "vmcraft-mcp mcp"),
                        ("List bundled skills", "vmcraft-mcp skills list"),
                        ("Export skills to Claude", "vmcraft-mcp skills export"),
                        ("Dev launcher (MCP)", ".\\start.ps1 -Mcp"),
                        ("Smoke check", ".\\start.ps1 -Smoke"),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{label}:")).strong().color(pal.text_primary));
                            ui.label(RichText::new(cmd).monospace().color(ACCENT_CYAN));
                            if ui.small_button("Copy").clicked() {
                                ui.ctx().copy_text(cmd.to_string());
                            }
                        });
                    }
                });
            });
    }
}
