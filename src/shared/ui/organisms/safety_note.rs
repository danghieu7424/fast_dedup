use crate::shared::{i18n, ui::theme};
use eframe::egui::{self, Align, Layout, RichText};

pub fn show(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("ⓘ").color(theme::ACCENT));
        ui.label(
            RichText::new(i18n::SAFETY_NOTE)
                .size(11.0)
                .color(theme::MUTED),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(i18n::VERSION).size(10.0).color(theme::MUTED));
        });
    });
}
