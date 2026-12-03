use crate::entities::duplicate::ScanReport;
use crate::features::scan::ScanProgress;
use crate::pages::duplicates;
use eframe::egui;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[derive(Default)]
pub struct DedupApp {
    pub folder: String,
    pub report: Option<ScanReport>,
    pub search: String,
    pub category: String,
    pub selected_paths: HashSet<PathBuf>,
    pub confirm_delete: bool,
    pub feedback: Option<ActionFeedback>,
    pub scan_receiver: Option<Receiver<Result<ScanReport, String>>>,
    pub progress: Option<Arc<ScanProgress>>,
    pub scanning: bool,
    pub hide_scan_controls: bool,
    pub error: Option<String>,
}

pub struct ActionFeedback {
    pub message: String,
    pub is_error: bool,
}

impl DedupApp {
    pub fn start_scan(&mut self) {
        let root = PathBuf::from(self.folder.trim());
        if self.folder.trim().is_empty() {
            self.error = Some(crate::shared::i18n::EMPTY_FOLDER_ERROR.to_owned());
            return;
        }

        let (sender, receiver) = mpsc::channel();
        let progress = Arc::new(ScanProgress::default());
        let thread_progress = Arc::clone(&progress);
        self.scanning = true;
        self.hide_scan_controls = false;
        self.error = None;
        self.report = None;
        self.search.clear();
        self.category.clear();
        self.selected_paths.clear();
        self.confirm_delete = false;
        self.feedback = None;
        self.scan_receiver = Some(receiver);
        self.progress = Some(progress);

        thread::spawn(move || {
            let result =
                crate::features::scan::scan_directory_with_progress(&root, &thread_progress);
            let _ = sender.send(result);
        });
    }

    pub fn delete_selected(&mut self) {
        let mut paths: Vec<PathBuf> = self.selected_paths.iter().cloned().collect();
        paths.sort();
        let mut deleted_paths = HashSet::new();
        let mut failures = Vec::new();

        for path in paths {
            match crate::features::file_actions::move_to_recycle_bin(&path) {
                Ok(()) => {
                    deleted_paths.insert(path);
                }
                Err(error) => failures.push(format!("{}: {error}", path.display())),
            }
        }

        self.selected_paths
            .retain(|path| !deleted_paths.contains(path));
        if let Some(report) = &mut self.report {
            prune_deleted_files(report, &deleted_paths, &self.selected_paths);
        }

        let deleted_count = deleted_paths.len();
        let (message, is_error) = if failures.is_empty() {
            (
                crate::shared::i18n::DELETE_SUCCESS.replace("{}", &deleted_count.to_string()),
                false,
            )
        } else {
            let heading = if deleted_count == 0 {
                crate::shared::i18n::DELETE_FAILED.to_owned()
            } else {
                crate::shared::i18n::DELETE_PARTIAL
                    .replace("{deleted}", &deleted_count.to_string())
                    .replace("{failed}", &failures.len().to_string())
            };
            (format!("{heading}\n{}", failures.join("\n")), true)
        };
        self.feedback = Some(ActionFeedback { message, is_error });
    }

    fn poll_scan(&mut self) {
        let Some(receiver) = &self.scan_receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(report)) => {
                self.report = Some(report);
                self.scanning = false;
                self.hide_scan_controls = true;
                self.scan_receiver = None;
                self.progress = None;
            }
            Ok(Err(error)) => {
                self.error = Some(error);
                self.scanning = false;
                self.scan_receiver = None;
                self.progress = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.error = Some(crate::shared::i18n::SCAN_INTERRUPTED_ERROR.to_owned());
                self.scanning = false;
                self.scan_receiver = None;
                self.progress = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
}

fn prune_deleted_files(
    report: &mut ScanReport,
    deleted_paths: &HashSet<PathBuf>,
    selected_paths: &HashSet<PathBuf>,
) {
    for group in &mut report.groups {
        group
            .files
            .retain(|file| !deleted_paths.contains(&file.path));
    }
    report.groups.retain(|group| {
        group.files.len() > 1
            || group
                .files
                .iter()
                .any(|file| selected_paths.contains(&file.path))
    });
}

impl eframe::App for DedupApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_scan();
        if self.scanning {
            context.request_repaint_after(std::time::Duration::from_millis(100));
        }
        duplicates::show(context, self);
    }
}

#[cfg(test)]
mod tests {
    use super::{DedupApp, prune_deleted_files};
    use crate::entities::duplicate::{DuplicateGroup, FileEntry, ScanReport};
    use std::collections::HashSet;
    use std::path::PathBuf;

    #[test]
    fn completed_scan_hides_folder_controls() {
        let (sender, receiver) = std::sync::mpsc::channel();
        sender
            .send(Ok(ScanReport {
                groups: Vec::new(),
                scanned_files: 0,
                elapsed_seconds: 0.0,
            }))
            .unwrap();
        let mut app = DedupApp {
            scan_receiver: Some(receiver),
            scanning: true,
            ..DedupApp::default()
        };

        app.poll_scan();

        assert!(app.hide_scan_controls);
        assert!(!app.scanning);
        assert!(app.report.is_some());
    }

    #[test]
    fn prune_removes_moved_files_and_keeps_selected_failures_visible() {
        let moved = PathBuf::from("moved.bin");
        let failed = PathBuf::from("failed.bin");
        let mut report = ScanReport {
            groups: vec![DuplicateGroup {
                hash: "hash".to_owned(),
                file_size: 10,
                category: "bin".to_owned(),
                files: vec![
                    FileEntry {
                        path: moved.clone(),
                        size: 10,
                        is_sensitive: false,
                    },
                    FileEntry {
                        path: failed.clone(),
                        size: 10,
                        is_sensitive: false,
                    },
                ],
            }],
            scanned_files: 2,
            elapsed_seconds: 0.0,
        };
        let deleted_paths = HashSet::from([moved]);
        let selected_paths = HashSet::from([failed.clone()]);

        prune_deleted_files(&mut report, &deleted_paths, &selected_paths);

        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].files.len(), 1);
        assert_eq!(report.groups[0].files[0].path, failed);
    }
}
