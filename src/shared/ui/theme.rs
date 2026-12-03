use eframe::egui::{self, Color32, CornerRadius, Stroke, Style, Visuals};
use std::sync::Arc;

pub const BACKGROUND: Color32 = Color32::from_rgb(246, 248, 251);
pub const SURFACE: Color32 = Color32::WHITE;
pub const TEXT: Color32 = Color32::from_rgb(31, 41, 55);
pub const MUTED: Color32 = Color32::from_rgb(107, 119, 137);
pub const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);
pub const BORDER: Color32 = Color32::from_rgb(229, 234, 241);
pub const SOFT_BLUE: Color32 = Color32::from_rgb(239, 245, 255);
pub const WARNING: Color32 = Color32::from_rgb(180, 83, 9);

pub fn configure(context: &egui::Context, vietnamese_font: Vec<u8>) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "segoe-ui".to_owned(),
        Arc::new(egui::FontData::from_owned(vietnamese_font)),
    );
    for family in fonts.families.values_mut() {
        family.insert(0, "segoe-ui".to_owned());
    }
    context.set_fonts(fonts);

    let mut visuals = Visuals::light();
    visuals.window_fill = BACKGROUND;
    visuals.panel_fill = BACKGROUND;
    visuals.extreme_bg_color = SURFACE;
    visuals.faint_bg_color = BACKGROUND;
    visuals.selection.bg_fill = ACCENT;
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.hovered.bg_fill = SOFT_BLUE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, SURFACE);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    let mut style = Style {
        visuals,
        ..Default::default()
    };
    style.spacing.item_spacing = egui::vec2(12.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 10.0);
    context.set_style(style);
}
