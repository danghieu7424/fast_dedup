use crate::shared::ui::theme;
use eframe::egui::{self, RichText};

pub fn show(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).strong().color(egui::Color32::WHITE))
            .fill(theme::ACCENT),
    )
    .clicked()
}
