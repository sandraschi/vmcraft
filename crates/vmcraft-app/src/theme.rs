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

/// Deep Slate-950 workstation dark visuals.
pub fn harsh_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(egui::Color32::from_rgb(241, 245, 249));
    visuals.window_fill = egui::Color32::from_rgb(11, 17, 32);
    visuals.panel_fill = egui::Color32::from_rgb(11, 17, 32);
    visuals.extreme_bg_color = egui::Color32::from_rgb(2, 6, 23);
    visuals.code_bg_color = egui::Color32::from_rgb(17, 24, 39);
    visuals.faint_bg_color = egui::Color32::from_rgb(23, 33, 52);
    visuals.warn_fg_color = egui::Color32::from_rgb(251, 191, 36);
    visuals.error_fg_color = egui::Color32::from_rgb(248, 113, 113);

    visuals.widgets.noninteractive.fg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(203, 213, 225));
    visuals.widgets.inactive.fg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(226, 232, 240));
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);

    visuals.selection.bg_fill = egui::Color32::from_rgb(14, 116, 144);
    visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    visuals.hyperlink_color = egui::Color32::from_rgb(56, 189, 248);

    visuals.window_corner_radius = egui::CornerRadius::same(8);
    visuals.menu_corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(4);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(6);

    visuals.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(51, 65, 85));
    visuals.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(71, 85, 105));
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5, ACCENT_CYAN);
    visuals
}

/// Crisp light visuals (soft cool-slate canvas with pure white elevated cards).
pub fn crisp_light_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    let ink = egui::Color32::from_rgb(15, 23, 42);
    visuals.override_text_color = Some(ink);
    visuals.weak_text_color = Some(egui::Color32::from_rgb(71, 85, 105));
    visuals.window_fill = egui::Color32::from_rgb(248, 250, 252);
    visuals.panel_fill = egui::Color32::from_rgb(248, 250, 252);
    visuals.extreme_bg_color = egui::Color32::WHITE;
    visuals.faint_bg_color = egui::Color32::from_rgb(241, 245, 249);
    visuals.code_bg_color = egui::Color32::from_rgb(241, 245, 249);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, ink);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, ink);
    visuals.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(203, 213, 225));
    visuals.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(148, 163, 184));
    visuals.widgets.hovered.bg_stroke =
        egui::Stroke::new(1.5, egui::Color32::from_rgb(3, 105, 161));
    visuals.window_corner_radius = egui::CornerRadius::same(8);
    visuals.menu_corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);
    visuals
}

/// Apply typography and visuals to context.
pub fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    ctx.set_visuals(if dark_mode {
        harsh_visuals()
    } else {
        crisp_light_visuals()
    });
    ctx.style_mut_of(
        if dark_mode {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        },
        |style| {
            use egui::TextStyle::*;
            for (text_style, size) in [
                (Body, 14.5),
                (Button, 14.0),
                (Heading, 20.0),
                (Monospace, 13.0),
                (Small, 11.5),
            ] {
                if let Some(font) = style.text_styles.get_mut(&text_style) {
                    font.size = size;
                }
            }
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
            style.spacing.button_padding = egui::vec2(8.0, 4.0);
        },
    );
}

/// Theme toggle button: renders vector sun / moon.
pub fn theme_toggle_button(ui: &mut egui::Ui, dark_mode: &mut bool) {
    let size = egui::vec2(28.0, 24.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&resp);
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(6),
            visuals.bg_fill,
            visuals.bg_stroke,
            egui::StrokeKind::Inside,
        );
        let center = rect.center();
        let painter = ui.painter();
        if *dark_mode {
            let sun_color = egui::Color32::from_rgb(251, 191, 36);
            painter.circle_filled(center, 4.0, sun_color);
            for i in 0..8 {
                let angle = (i as f32) * std::f32::consts::TAU / 8.0;
                let dir = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + dir * 5.5, center + dir * 8.0],
                    egui::Stroke::new(1.5, sun_color),
                );
            }
        } else {
            let moon_color = egui::Color32::from_rgb(51, 65, 85);
            painter.circle_filled(center, 5.5, moon_color);
            painter.circle_filled(center + egui::vec2(2.5, -1.8), 4.8, visuals.bg_fill);
        }
    }
    if resp.on_hover_text("Toggle theme").clicked() {
        *dark_mode = !*dark_mode;
        apply_theme(ui.ctx(), *dark_mode);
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
