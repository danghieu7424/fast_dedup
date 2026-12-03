use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
    pub is_sensitive: bool,
}

#[derive(Debug)]
pub struct DuplicateGroup {
    pub hash: String,
    pub file_size: u64,
    pub category: String,
    pub files: Vec<FileEntry>,
}

impl DuplicateGroup {
    pub fn recoverable_size(&self) -> u64 {
        self.file_size
            .saturating_mul(self.files.len().saturating_sub(1) as u64)
    }
}

#[derive(Debug)]
pub struct ScanReport {
    pub groups: Vec<DuplicateGroup>,
    pub scanned_files: usize,
    pub elapsed_seconds: f64,
}
