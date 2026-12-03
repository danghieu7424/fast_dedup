use crate::shared::ui::theme;
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, label: &str, value: &str, suffix: &str) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(12.0).color(theme::MUTED));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(value).size(21.0).strong().color(theme::TEXT));
                ui.label(RichText::new(suffix).size(11.0).color(theme::MUTED));
            });
        });
}
