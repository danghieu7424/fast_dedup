use crate::entities::duplicate::ScanReport;
use crate::pages::duplicates;
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[derive(Default)]
pub struct DedupApp {
    pub folder: String,
    pub report: Option<ScanReport>,
    pub search: String,
    pub category: String,
    pub scan_receiver: Option<Receiver<Result<ScanReport, String>>>,
    pub scanning: bool,
    pub error: Option<String>,
}

impl DedupApp {
    pub fn start_scan(&mut self) {
        let root = PathBuf::from(self.folder.trim());
        if self.folder.trim().is_empty() {
            self.error = Some(crate::shared::i18n::EMPTY_FOLDER_ERROR.to_owned());
            return;
        }

        let (sender, receiver) = mpsc::channel();
        self.scanning = true;
        self.error = None;
        self.report = None;
        self.search.clear();
        self.category.clear();
        self.scan_receiver = Some(receiver);

        thread::spawn(move || {
            let result = crate::features::scan::scan_directory(&root);
            let _ = sender.send(result);
        });
    }

    fn poll_scan(&mut self) {
        let Some(receiver) = &self.scan_receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(report)) => {
                self.report = Some(report);
                self.scanning = false;
                self.scan_receiver = None;
            }
            Ok(Err(error)) => {
                self.error = Some(error);
                self.scanning = false;
                self.scan_receiver = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.error = Some(crate::shared::i18n::SCAN_INTERRUPTED_ERROR.to_owned());
                self.scanning = false;
                self.scan_receiver = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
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
