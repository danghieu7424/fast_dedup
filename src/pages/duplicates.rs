use crate::app::{ActionFeedback, DedupApp};
use crate::entities::duplicate::DuplicateGroup;
use crate::shared::{
    i18n,
    ui::{atoms::primary_button, molecules::metric_card, organisms::safety_note, templates, theme},
};
use eframe::egui::{self, Align, Color32, Layout, RichText, TextEdit};
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

pub fn show(context: &egui::Context, app: &mut DedupApp) {
    templates::page_frame::show(context, |ui| {
        if app.hide_scan_controls {
            if let Some(report) = &app.report {
                completed_scan_summary(
                    ui,
                    &app.folder,
                    report.scanned_files,
                    report.elapsed_seconds,
                    &mut app.hide_scan_controls,
                );
            }
        } else {
            header(ui);
            ui.add_space(18.0);
            folder_picker(ui, app);
        }
        if let Some(error) = &app.error {
            error_banner(ui, error);
        }
        if let Some(feedback) = &app.feedback {
            feedback_banner(ui, feedback);
        }
        if let Some(report) = &app.report {
            ui.add_space(22.0);
            results(
                ui,
                &mut app.search,
                &mut app.category,
                &mut app.selected_paths,
                &mut app.confirm_delete,
                &mut app.feedback,
                report,
            );
        } else if app.scanning {
            scanning_panel(ui, app);
        } else {
            empty_state(ui);
        }
        ui.add_space(20.0);
        safety_note::show(ui);
    });
    if app.confirm_delete {
        delete_confirmation(context, app);
    }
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
            ui.set_width(ui.available_width());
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
                let button_label = if app.scanning {
                    i18n::SCANNING
                } else {
                    i18n::START_SCAN
                };
                if primary_button::show(ui, button_label, !app.scanning) {
                    app.start_scan();
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(i18n::FOLDER_GUIDANCE)
                    .size(11.0)
                    .color(theme::MUTED),
            );
        });
}

fn completed_scan_summary(
    ui: &mut egui::Ui,
    folder: &str,
    scanned_files: usize,
    elapsed_seconds: f64,
    hide_scan_controls: &mut bool,
) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(i18n::CURRENT_SCAN_FOLDER)
                        .strong()
                        .color(theme::TEXT),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(i18n::SCAN_ANOTHER).clicked() {
                        *hide_scan_controls = false;
                    }
                    ui.label(
                        RichText::new(format!(
                            "{}: {} · {:.1} {}",
                            i18n::FILES_SCANNED,
                            scanned_files,
                            elapsed_seconds,
                            i18n::SECONDS,
                        ))
                        .size(12.0)
                        .color(theme::MUTED),
                    );
                });
            });
            ui.add(egui::Label::new(RichText::new(folder).size(12.0).color(theme::MUTED)).wrap())
                .on_hover_text(folder);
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
    selected_paths: &mut HashSet<PathBuf>,
    confirm_delete: &mut bool,
    feedback: &mut Option<ActionFeedback>,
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
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(i18n::SEARCH)
                        .strong()
                        .size(12.0)
                        .color(theme::MUTED),
                )
                .on_hover_text(i18n::SEARCH_HELP);
                let search_width = (ui.available_width() * 0.4).clamp(180.0, 330.0);
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                    .corner_radius(7)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.add(
                            TextEdit::singleline(search)
                                .frame(false)
                                .hint_text(i18n::SEARCH_HINT)
                                .desired_width(search_width),
                        )
                        .on_hover_text(i18n::SEARCH_HELP);
                    });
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

    selection_toolbar(ui, &visible_groups, selected_paths, confirm_delete);
    ui.add_space(10.0);
    if visible_groups.is_empty() {
        empty_results(ui, report.groups.is_empty());
        return;
    }

    let list_height = (ui.available_height() - 56.0).max(0.0);
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.spacing_mut().scroll.floating = false;
            ui.spacing_mut().scroll.bar_width = 12.0;
            egui::ScrollArea::vertical()
                .id_salt("duplicate-results")
                .auto_shrink([false, false])
                .max_height(list_height)
                .show(ui, |ui| {
                    for (index, group) in visible_groups.iter().enumerate() {
                        group_card(ui, group, index, selected_paths, feedback);
                        ui.add_space(8.0);
                    }
                });
        });
}

fn selection_toolbar(
    ui: &mut egui::Ui,
    visible_groups: &[&DuplicateGroup],
    selected_paths: &mut HashSet<PathBuf>,
    confirm_delete: &mut bool,
) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(format!(
            "{} {} {}",
            i18n::SELECTED_FILES,
            selected_paths.len(),
            i18n::GROUP_FILE_COUNT
        ));
        if ui.button(i18n::SELECT_VISIBLE).clicked() {
            for file in visible_groups.iter().flat_map(|group| &group.files) {
                selected_paths.insert(file.path.clone());
            }
        }
        if ui
            .add_enabled(
                !selected_paths.is_empty(),
                egui::Button::new(i18n::CLEAR_SELECTION),
            )
            .clicked()
        {
            selected_paths.clear();
        }
        if ui
            .add_enabled(
                !selected_paths.is_empty(),
                egui::Button::new(format!(
                    "{} ({})",
                    i18n::DELETE_SELECTED,
                    selected_paths.len()
                ))
                .fill(theme::DANGER),
            )
            .clicked()
        {
            *confirm_delete = true;
        }
    });
}

fn group_card(
    ui: &mut egui::Ui,
    group: &DuplicateGroup,
    index: usize,
    selected_paths: &mut HashSet<PathBuf>,
    feedback: &mut Option<ActionFeedback>,
) {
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
                    ui.push_id(&file.path, |ui| {
                        ui.horizontal(|ui| {
                            let mut selected = selected_paths.contains(&file.path);
                            if ui.checkbox(&mut selected, "").changed() {
                                if selected {
                                    selected_paths.insert(file.path.clone());
                                } else {
                                    selected_paths.remove(&file.path);
                                }
                            }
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
                                if ui.small_button(i18n::OPEN_LOCATION).clicked() {
                                    *feedback = Some(
                                        match crate::features::file_actions::open_location(
                                            &file.path,
                                        ) {
                                            Ok(()) => ActionFeedback {
                                                message: i18n::LOCATION_OPENED.to_owned(),
                                                is_error: false,
                                            },
                                            Err(message) => ActionFeedback {
                                                message,
                                                is_error: true,
                                            },
                                        },
                                    );
                                }
                            });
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

fn scanning_panel(ui: &mut egui::Ui, app: &DedupApp) {
    let progress = app
        .progress
        .as_ref()
        .map(|progress| progress.snapshot())
        .unwrap_or_default();
    let (title, details) = match progress.stage {
        crate::features::scan::ScanStage::Listing => (
            i18n::SCAN_LISTING,
            format!(
                "{}: {}",
                i18n::PROGRESS_SCANNED_FILES,
                progress.files_scanned
            ),
        ),
        crate::features::scan::ScanStage::PartialHash => (
            i18n::SCAN_PARTIAL_HASH,
            format!(
                "{}: {} / {} {}",
                i18n::PROGRESS_PARTIAL_FILES,
                progress.work_done,
                progress.work_total,
                i18n::PROGRESS_CANDIDATES,
            ),
        ),
        crate::features::scan::ScanStage::FullHash => (
            i18n::SCAN_FULL_HASH,
            format!(
                "{}: {} / {}",
                i18n::PROGRESS_FULL_BYTES,
                format_bytes(progress.work_done),
                format_bytes(progress.work_total),
            ),
        ),
    };

    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(12)
        .inner_margin(28.0)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add(egui::Spinner::new().size(28.0).color(theme::ACCENT));
                ui.add_space(12.0);
                ui.label(RichText::new(title).strong().color(theme::TEXT));
                ui.label(RichText::new(details).size(12.0).color(theme::MUTED));
                if matches!(
                    progress.stage,
                    crate::features::scan::ScanStage::PartialHash
                        | crate::features::scan::ScanStage::FullHash
                ) && progress.work_total > 0
                {
                    let fraction = progress.work_done as f64 / progress.work_total as f64;
                    ui.add(
                        egui::ProgressBar::new(fraction.clamp(0.0, 1.0) as f32)
                            .desired_width(360.0)
                            .show_percentage(),
                    );
                }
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

fn feedback_banner(ui: &mut egui::Ui, feedback: &ActionFeedback) {
    let (background, border, foreground) = if feedback.is_error {
        (
            Color32::from_rgb(255, 242, 240),
            Color32::from_rgb(252, 205, 198),
            Color32::from_rgb(153, 44, 35),
        )
    } else {
        (
            Color32::from_rgb(237, 250, 241),
            Color32::from_rgb(190, 230, 202),
            Color32::from_rgb(31, 110, 63),
        )
    };
    egui::Frame::new()
        .fill(background)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .corner_radius(8)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.label(RichText::new(&feedback.message).color(foreground));
        });
}

fn delete_confirmation(context: &egui::Context, app: &mut DedupApp) {
    let selected_files: Vec<(PathBuf, u64)> = app
        .report
        .as_ref()
        .into_iter()
        .flat_map(|report| &report.groups)
        .flat_map(|group| &group.files)
        .filter(|file| app.selected_paths.contains(&file.path))
        .map(|file| (file.path.clone(), file.size))
        .collect();
    let selected_count = app.selected_paths.len();
    let selected_size = selected_files
        .iter()
        .map(|(_, size)| *size)
        .fold(0_u64, u64::saturating_add);
    let mut confirmed = false;
    let mut cancelled = false;

    let modal = egui::Modal::new(egui::Id::new("confirm-delete-modal")).show(context, |ui| {
        ui.set_min_width(420.0);
        ui.set_max_width(580.0);
        ui.vertical(|ui| {
            ui.heading(i18n::CONFIRM_DELETE_TITLE);
            ui.add_space(8.0);
            ui.label(i18n::CONFIRM_DELETE_BODY);
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    i18n::CONFIRM_DELETE_SUMMARY
                        .replace("{count}", &selected_count.to_string())
                        .replace("{size}", &format_bytes(selected_size)),
                )
                .strong(),
            );
            egui::ScrollArea::vertical()
                .max_height(160.0)
                .show(ui, |ui| {
                    for (path, _) in selected_files.iter().take(8) {
                        ui.add(egui::Label::new(path.display().to_string()).wrap());
                    }
                    if selected_count > 8 {
                        ui.label(
                            i18n::CONFIRM_MORE_FILES
                                .replace("{}", &(selected_count - 8).to_string()),
                        );
                    }
                });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new(i18n::DELETE_CONFIRM_BUTTON).fill(theme::DANGER))
                    .clicked()
                {
                    confirmed = true;
                }
                if ui.button(i18n::CANCEL).clicked() {
                    cancelled = true;
                }
            });
        });
    });

    if confirmed {
        app.confirm_delete = false;
        app.delete_selected();
    } else if cancelled
        || modal.backdrop_response.clicked()
        || context.input(|input| input.key_pressed(egui::Key::Escape))
    {
        app.confirm_delete = false;
    }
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
