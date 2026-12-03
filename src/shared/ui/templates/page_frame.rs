use crate::shared::ui::theme;
use eframe::egui;

pub fn show(context: &egui::Context, content: impl FnOnce(&mut egui::Ui)) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BACKGROUND)
                .inner_margin(24.0),
        )
        .show(context, |ui| {
            content(ui);
        });
}
