mod app;
mod entities;
mod features;
mod pages;
mod shared;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([820.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        shared::i18n::APP_NAME,
        options,
        Box::new(|creation_context| {
            shared::ui::theme::configure(&creation_context.egui_ctx);
            Ok(Box::new(app::DedupApp::default()))
        }),
    )
}
