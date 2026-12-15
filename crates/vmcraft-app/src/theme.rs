//! Workstation color palette, visuals, cards, pills, and menu helpers.

use eframe::egui::{self, RichText};

pub const ACCENT_CYAN: egui::Color32 = egui::Color32::from_rgb(56, 189, 248);
pub const ACCENT_AMBER: egui::Color32 = egui::Color32::from_rgb(251, 146, 60);
pub const ACCENT_EMERALD: egui::Color32 = egui::Color32::from_rgb(52, 211, 153);

#[derive(Clone, Copy)]
pub struct Palette {
    pub card_bg: egui::Color32,
    pub card_border: egui::Color32,
    pub text_primary: egui::Color32,
    pub text_muted: egui::Color32,
    pub accent: egui::Color32,
    pub ok_bg: egui::Color32,
    pub ok_fg: egui::Color32,
    pub warn_bg: egui::Color32,
    pub warn_fg: egui::Color32,
    pub muted_pill_bg: egui::Color32,
    pub muted_pill_fg: egui::Color32,
    pub info_bg: egui::Color32,
    pub info_fg: egui::Color32,
    pub tab_active_bg: egui::Color32,
}

impl Palette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                card_bg: egui::Color32::from_rgb(17, 24, 39),
                card_border: egui::Color32::from_rgb(30, 41, 59),
                text_primary: egui::Color32::from_rgb(241, 245, 249),
                text_muted: egui::Color32::from_rgb(148, 163, 184),
                accent: ACCENT_CYAN,
                ok_bg: egui::Color32::from_rgb(6, 78, 59),
                ok_fg: ACCENT_EMERALD,
                warn_bg: egui::Color32::from_rgb(67, 20, 7),
                warn_fg: ACCENT_AMBER,
                muted_pill_bg: egui::Color32::from_rgb(30, 41, 59),
                muted_pill_fg: egui::Color32::from_rgb(148, 163, 184),
                info_bg: egui::Color32::from_rgb(8, 51, 68),
                info_fg: ACCENT_CYAN,
                tab_active_bg: egui::Color32::from_rgb(12, 74, 110),
            }
        } else {
            Self {
                card_bg: egui::Color32::WHITE,
                card_border: egui::Color32::from_rgb(203, 213, 225),
                text_primary: egui::Color32::from_rgb(15, 23, 42),
                text_muted: egui::Color32::from_rgb(71, 85, 105),
                accent: egui::Color32::from_rgb(3, 105, 161),
                ok_bg: egui::Color32::from_rgb(209, 250, 229),
                ok_fg: egui::Color32::from_rgb(4, 120, 87),
                warn_bg: egui::Color32::from_rgb(254, 243, 199),
                warn_fg: egui::Color32::from_rgb(180, 83, 9),
                muted_pill_bg: egui::Color32::from_rgb(226, 232, 240),
                muted_pill_fg: egui::Color32::from_rgb(51, 65, 85),
                info_bg: egui::Color32::from_rgb(224, 242, 254),
                info_fg: egui::Color32::from_rgb(3, 105, 161),
                tab_active_bg: egui::Color32::from_rgb(224, 242, 254),
            }
        }
    }

    pub fn from_skin(skin: &craft_biz_ui::skins::SkinState) -> Self {
        let p = skin.palette();
        let mut base = Self::for_mode(!p.is_light);
        base.card_bg = p.card_fill;
        base.card_border = p.card_border;
        base.text_primary = p.text_primary;
        base.text_muted = p.text_secondary;
        base.accent = p.accent_a;
        base.ok_fg = p.accent_ok;
        base.warn_fg = p.accent_warn;
        base.info_fg = p.accent_b;
        base.tab_active_bg = if p.is_light {
            egui::Color32::from_rgba_unmultiplied(
                p.accent_a.r(),
                p.accent_a.g(),
                p.accent_a.b(),
                40,
            )
        } else {
            egui::Color32::from_rgba_unmultiplied(
                p.accent_a.r(),
                p.accent_a.g(),
                p.accent_a.b(),
                56,
            )
        };
        base
    }
}

pub fn card_frame(pal: Palette) -> egui::Frame {
    egui::Frame::NONE
        .fill(pal.card_bg)
        .stroke(egui::Stroke::new(1.0, pal.card_border))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
}

pub fn render_kpi_card(
    ui: &mut egui::Ui,
    pal: Palette,
    label: &str,
    value: &str,
    value_color: egui::Color32,
    sub: &str,
) {
    card_frame(pal).show(ui, |ui| {
        ui.set_min_width(150.0);
        ui.label(RichText::new(label).small().color(pal.text_muted));
        ui.add_space(2.0);
        ui.label(RichText::new(value).size(20.0).strong().color(value_color));
        ui.add_space(2.0);
        ui.label(RichText::new(sub).small().color(pal.text_muted));
    });
}

pub fn render_state_pill(ui: &mut egui::Ui, pal: Palette, state: &str) {
    if state.eq_ignore_ascii_case("running") {
        render_badge(ui, "RUNNING", pal.ok_bg, pal.ok_fg);
    } else {
        render_badge(ui, "STOPPED", pal.muted_pill_bg, pal.muted_pill_fg);
    }
}

pub fn render_provider_pill(ui: &mut egui::Ui, pal: Palette, provider: &str) {
    if provider == "hyperv" {
        render_badge(ui, "Hyper-V", pal.info_bg, pal.info_fg);
    } else {
        render_badge(ui, "VirtualBox", pal.warn_bg, pal.warn_fg);
    }
}

/// Ctrl+MouseWheel global UI zoom handler.
pub fn handle_zoom(ctx: &egui::Context) {
    let zoom = ctx.input(|input| input.zoom_delta());
    if (zoom - 1.0).abs() > f32::EPSILON {
        ctx.set_zoom_factor((ctx.zoom_factor() * zoom).clamp(0.6, 2.5));
    }
}

/// Render a glowing badge pill.
pub fn render_badge(ui: &mut egui::Ui, label: &str, bg: egui::Color32, fg: egui::Color32) {
    let padding = egui::vec2(8.0, 2.0);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), egui::FontId::proportional(11.5), fg);
    let size = galley.size() + padding * 2.0;
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(10),
            bg,
            egui::Stroke::new(1.0, fg),
            egui::StrokeKind::Inside,
        );
        let text_pos = rect.left_top() + padding;
        ui.painter().galley(text_pos, galley, fg);
    }
}

/// SOTA switch_on_hover implementation for egui top menu bars.
pub fn switch_on_hover(ctx: &egui::Context, titles: &[egui::Response]) {
    let is_open =
        |t: &egui::Response| egui::Popup::is_id_open(ctx, egui::Popup::default_response_id(t));
    if !titles.iter().any(is_open) {
        return;
    }
    if let Some(title) = titles
        .iter()
        .find(|t| t.hovered() && !t.clicked() && !is_open(t))
    {
        egui::Popup::open_id(ctx, egui::Popup::default_response_id(title));
    }
}
