mod app;
mod entities;
mod features;
mod pages;
mod shared;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let windows_directory = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Windows environment variable WINDIR is not set",
            )
        })?;
    let font_path = windows_directory.join("Fonts").join("segoeui.ttf");
    let vietnamese_font = std::fs::read(font_path)?;

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([820.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        shared::i18n::APP_NAME,
        options,
        Box::new(move |creation_context| {
            shared::ui::theme::configure(&creation_context.egui_ctx, vietnamese_font);
            Ok(Box::new(app::DedupApp::default()))
        }),
    )?;
    Ok(())
}
