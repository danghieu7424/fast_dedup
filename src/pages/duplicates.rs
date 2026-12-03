use crate::app::DedupApp;
use crate::entities::duplicate::DuplicateGroup;
use crate::shared::{
    i18n,
    ui::{atoms::primary_button, molecules::metric_card, organisms::safety_note, templates, theme},
};
use eframe::egui::{self, Align, Color32, Layout, RichText, TextEdit};
use std::collections::BTreeSet;

pub fn show(context: &egui::Context, app: &mut DedupApp) {
    templates::page_frame::show(context, |ui| {
        header(ui);
        ui.add_space(18.0);
        folder_picker(ui, app);
        if let Some(error) = &app.error {
            error_banner(ui, error);
        }
        if let Some(report) = &app.report {
            ui.add_space(22.0);
            results(ui, &mut app.search, &mut app.category, report);
        } else if app.scanning {
            scanning_panel(ui);
        } else {
            empty_state(ui);
        }
        ui.add_space(20.0);
        safety_note::show(ui);
    });
}

fn header(ui: &mut egui::Ui) {
    ui.label(
        RichText::new(i18n::EYEBROW)
            .size(11.0)
            .strong()
            .color(theme::ACCENT),
    );
    ui.add_space(6.0);
    ui.label(
        RichText::new(i18n::HEADLINE)
            .size(30.0)
            .strong()
            .color(theme::TEXT),
    );
    ui.add_space(4.0);
    ui.label(RichText::new(i18n::INTRO).size(14.0).color(theme::MUTED));
}

fn folder_picker(ui: &mut egui::Ui, app: &mut DedupApp) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.label(
                RichText::new(i18n::FOLDER_LABEL)
                    .size(13.0)
                    .strong()
                    .color(theme::TEXT),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let input_width = (ui.available_width() - 280.0).max(180.0);
                let input = ui.add_enabled(
                    !app.scanning,
                    TextEdit::singleline(&mut app.folder)
                        .hint_text(i18n::FOLDER_HINT)
                        .desired_width(input_width),
                );
                input.on_hover_text(i18n::FOLDER_HINT);
                if ui
                    .add_enabled(!app.scanning, egui::Button::new(i18n::BROWSE))
                    .clicked()
                {
                    choose_folder(app);
                }
                if primary_button::show(ui, i18n::START_SCAN, !app.scanning) {
                    app.start_scan();
                }
            });
        });
}

fn choose_folder(app: &mut DedupApp) {
    if let Some(path) = rfd::FileDialog::new().pick_folder() {
        app.folder = path.display().to_string();
    }
}

fn results(
    ui: &mut egui::Ui,
    search: &mut String,
    category: &mut String,
    report: &crate::entities::duplicate::ScanReport,
) {
    let search_text = search.trim().to_lowercase();
    let visible_groups: Vec<&DuplicateGroup> = report
        .groups
        .iter()
        .filter(|group| {
            (category.is_empty() || group.category == *category)
                && (search_text.is_empty()
                    || group.files.iter().any(|file| {
                        file.path
                            .to_string_lossy()
                            .to_lowercase()
                            .contains(&search_text)
                    }))
        })
        .collect();
    let file_count: usize = visible_groups.iter().map(|group| group.files.len()).sum();
    let recoverable: u64 = visible_groups
        .iter()
        .map(|group| group.recoverable_size())
        .sum();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(i18n::RESULTS)
                .size(19.0)
                .strong()
                .color(theme::TEXT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{}: {} · {:.1} {}",
                    i18n::FILES_SCANNED,
                    report.scanned_files,
                    report.elapsed_seconds,
                    i18n::SECONDS,
                ))
                .size(12.0)
                .color(theme::MUTED),
            );
        });
    });

    ui.add_space(12.0);
    ui.columns(3, |columns| {
        metric_card::show(
            &mut columns[0],
            i18n::FOUND_GROUPS,
            &visible_groups.len().to_string(),
            i18n::GROUP_SUFFIX,
        );
        metric_card::show(
            &mut columns[1],
            i18n::FOUND_FILES,
            &file_count.to_string(),
            i18n::GROUP_FILE_COUNT,
        );
        metric_card::show(
            &mut columns[2],
            i18n::RECOVERABLE,
            &format_bytes(recoverable),
            i18n::FILES_IF_MANUALLY_HANDLED,
        );
    });

    ui.add_space(14.0);
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(i18n::SEARCH)
                        .strong()
                        .size(12.0)
                        .color(theme::MUTED),
                );
                let search_width = (ui.available_width() * 0.4).clamp(180.0, 330.0);
                ui.add(
                    TextEdit::singleline(search)
                        .hint_text(i18n::SEARCH_HINT)
                        .desired_width(search_width),
                );
                ui.label(
                    RichText::new(i18n::FILTER)
                        .strong()
                        .size(12.0)
                        .color(theme::MUTED),
                );
                let categories: BTreeSet<&str> = report
                    .groups
                    .iter()
                    .map(|group| group.category.as_str())
                    .collect();
                let selected_category = category.clone();
                egui::ComboBox::from_id_salt("category-filter")
                    .selected_text(if selected_category.is_empty() {
                        i18n::ALL_CATEGORIES
                    } else {
                        &selected_category
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut *category, String::new(), i18n::ALL_CATEGORIES);
                        for category_name in categories {
                            ui.selectable_value(
                                &mut *category,
                                category_name.to_owned(),
                                category_name,
                            );
                        }
                    });
            });
        });

    ui.add_space(10.0);
    if visible_groups.is_empty() {
        empty_results(ui, report.groups.is_empty());
        return;
    }

    for (index, group) in visible_groups.iter().enumerate() {
        group_card(ui, group, index);
        ui.add_space(8.0);
    }
}

fn group_card(ui: &mut egui::Ui, group: &DuplicateGroup, index: usize) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(14.0)
        .show(ui, |ui| {
            egui::CollapsingHeader::new(
                RichText::new(format!(
                    "{} {:02}  ·  {}  ·  {} {}",
                    i18n::GROUP,
                    index + 1,
                    group.category,
                    group.files.len(),
                    i18n::GROUP_FILE_COUNT
                ))
                .strong()
                .color(theme::TEXT),
            )
            .default_open(true)
            .show(ui, |ui| {
                ui.add_space(5.0);
                for file in &group.files {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(file_name(&file.path))
                                    .size(14.0)
                                    .strong()
                                    .color(theme::TEXT),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(file.path.display().to_string())
                                        .size(12.0)
                                        .color(theme::MUTED),
                                )
                                .wrap(),
                            );
                            if file.is_sensitive {
                                ui.label(
                                    RichText::new(i18n::SENSITIVE_PATH)
                                        .size(11.0)
                                        .color(theme::WARNING),
                                );
                            }
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format_bytes(file.size))
                                    .size(12.0)
                                    .strong()
                                    .color(theme::TEXT),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    ui.separator();
                }
                ui.label(
                    RichText::new(format!(
                        "{} · {} · {}",
                        i18n::DUPLICATE_FILES,
                        format_bytes(group.file_size),
                        &group.hash[..8]
                    ))
                    .size(11.0)
                    .color(theme::MUTED),
                );
            });
        });
}

fn scanning_panel(ui: &mut egui::Ui) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(28.0)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add(egui::Spinner::new().size(28.0).color(theme::ACCENT));
                ui.add_space(12.0);
                ui.label(RichText::new(i18n::SCANNING).strong().color(theme::TEXT));
                ui.label(
                    RichText::new(i18n::SCANNING_DETAILS)
                        .size(12.0)
                        .color(theme::MUTED),
                );
            });
        });
}

fn empty_state(ui: &mut egui::Ui) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(28.0)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("⌕").size(34.0).color(theme::ACCENT));
                ui.label(
                    RichText::new(i18n::EMPTY_TITLE)
                        .strong()
                        .size(16.0)
                        .color(theme::TEXT),
                );
                ui.label(
                    RichText::new(i18n::EMPTY_HINT)
                        .size(12.0)
                        .color(theme::MUTED),
                );
            });
        });
}

fn empty_results(ui: &mut egui::Ui, no_duplicates: bool) {
    ui.label(
        RichText::new(if no_duplicates {
            i18n::NO_DUPLICATES
        } else {
            i18n::NO_MATCHES
        })
        .color(theme::MUTED),
    );
}

fn error_banner(ui: &mut egui::Ui, error: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(255, 242, 240))
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(252, 205, 198)))
        .corner_radius(8)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!("{}: {error}", i18n::ERROR_TITLE))
                    .color(Color32::from_rgb(153, 44, 35)),
            );
        });
}

fn file_name(path: &std::path::Path) -> &str {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(i18n::UNNAMED_FILE)
}

fn format_bytes(bytes: u64) -> String {
    const MB: f64 = 1_048_576.0;
    const GB: f64 = MB * 1024.0;
    if bytes as f64 >= GB {
        format!("{:.2} {}", bytes as f64 / GB, i18n::SIZE_GB)
    } else if bytes as f64 >= MB {
        format!("{:.2} {}", bytes as f64 / MB, i18n::SIZE_MB)
    } else {
        format!("{:.1} {}", bytes as f64 / 1024.0, i18n::SIZE_KB)
    }
}
