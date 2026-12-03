use eframe::egui::{self, Color32, CornerRadius, Stroke, Style, Visuals};
use std::io;
use std::path::Path;
use std::sync::Arc;

pub const BACKGROUND: Color32 = Color32::from_rgb(246, 248, 251);
pub const SURFACE: Color32 = Color32::WHITE;
pub const TEXT: Color32 = Color32::from_rgb(31, 41, 55);
pub const MUTED: Color32 = Color32::from_rgb(107, 119, 137);
pub const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);
pub const BORDER: Color32 = Color32::from_rgb(229, 234, 241);
pub const SOFT_BLUE: Color32 = Color32::from_rgb(239, 245, 255);
pub const WARNING: Color32 = Color32::from_rgb(180, 83, 9);
pub const DANGER: Color32 = Color32::from_rgb(185, 28, 28);

pub fn load_windows_fonts(font_directory: &Path) -> io::Result<Vec<(String, Vec<u8>)>> {
    let mut fonts = vec![(
        "segoe-ui".to_owned(),
        std::fs::read(font_directory.join("segoeui.ttf"))?,
    )];

    if let Some(font) = read_first_font(
        font_directory,
        &[("microsoft-yahei", "msyh.ttc"), ("simsun", "simsun.ttc")],
    )? {
        fonts.push(font);
    }

    for (name, filename) in [
        ("segoe-ui-symbol", "seguisym.ttf"),
        ("segoe-ui-emoji", "seguiemj.ttf"),
    ] {
        if let Some(bytes) = read_optional_font(&font_directory.join(filename))? {
            fonts.push((name.to_owned(), bytes));
        }
    }

    Ok(fonts)
}

fn read_first_font(
    font_directory: &Path,
    candidates: &[(&str, &str)],
) -> io::Result<Option<(String, Vec<u8>)>> {
    for (name, filename) in candidates {
        if let Some(bytes) = read_optional_font(&font_directory.join(filename))? {
            return Ok(Some(((*name).to_owned(), bytes)));
        }
    }
    Ok(None)
}

fn read_optional_font(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn configure(context: &egui::Context, system_fonts: Vec<(String, Vec<u8>)>) {
    let mut fonts = egui::FontDefinitions::default();
    let mut font_names = Vec::with_capacity(system_fonts.len());
    for (name, bytes) in system_fonts {
        font_names.push(name.clone());
        fonts
            .font_data
            .insert(name, Arc::new(egui::FontData::from_owned(bytes)));
    }
    for family in fonts.families.values_mut() {
        for (index, name) in font_names.iter().enumerate() {
            family.insert(index, name.clone());
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_fallback_fonts_cover_chinese_and_emoji() {
        let windows_directory = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .expect("Windows provides WINDIR");
        let fonts =
            load_windows_fonts(&windows_directory.join("Fonts")).expect("load Windows fonts");
        let has_chinese_font = fonts
            .iter()
            .any(|(name, _)| name == "microsoft-yahei" || name == "simsun");
        let has_emoji_font = fonts.iter().any(|(name, _)| name == "segoe-ui-emoji");
        let context = egui::Context::default();
        configure(&context, fonts);

        let _ = context.run(egui::RawInput::default(), |context| {
            context.fonts(|fonts| {
                let font_id = egui::FontId::proportional(14.0);
                assert!(fonts.has_glyph(&font_id, 'Đ'));
                if has_chinese_font {
                    assert!(fonts.has_glyph(&font_id, '中'));
                }
                if has_emoji_font {
                    assert!(fonts.has_glyph(&font_id, '😀'));
                }
            });
        });
    }
}
