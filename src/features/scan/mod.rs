use crate::entities::duplicate::{DuplicateGroup, FileEntry, ScanReport};
use crate::shared::i18n;
use blake3::Hasher;
use jwalk::WalkDir;
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

const SAMPLE_SIZE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum ScanStage {
    #[default]
    Listing = 0,
    PartialHash = 1,
    FullHash = 2,
}

#[derive(Default)]
pub struct ScanProgress {
    stage: AtomicU8,
    files_scanned: AtomicUsize,
    work_done: AtomicU64,
    work_total: AtomicU64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ScanProgressSnapshot {
    pub stage: ScanStage,
    pub files_scanned: usize,
    pub work_done: u64,
    pub work_total: u64,
}

impl ScanProgress {
    pub fn snapshot(&self) -> ScanProgressSnapshot {
        let stage = match self.stage.load(Ordering::Relaxed) {
            1 => ScanStage::PartialHash,
            2 => ScanStage::FullHash,
            _ => ScanStage::Listing,
        };
        ScanProgressSnapshot {
            stage,
            files_scanned: self.files_scanned.load(Ordering::Relaxed),
            work_done: self.work_done.load(Ordering::Relaxed),
            work_total: self.work_total.load(Ordering::Relaxed),
        }
    }

    fn set_stage(&self, stage: ScanStage, total: u64) {
        self.work_done.store(0, Ordering::Relaxed);
        self.work_total.store(total, Ordering::Relaxed);
        self.stage.store(stage as u8, Ordering::Relaxed);
    }
}

pub fn scan_directory_with_progress(
    root: &Path,
    progress: &ScanProgress,
) -> Result<ScanReport, String> {
    if !root.is_dir() {
        return Err(format!("{}: {}", i18n::INVALID_FOLDER, root.display()));
    }

    let started = Instant::now();
    progress.set_stage(ScanStage::Listing, 0);
    progress.files_scanned.store(0, Ordering::Relaxed);
    let mut size_groups: HashMap<u64, Vec<FileEntry>> = HashMap::new();
    let mut scanned_files = 0;

    for result in WalkDir::new(root).skip_hidden(false) {
        let entry = result.map_err(|error| format!("{}: {error}", i18n::WALK_ERROR))?;
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path();
        let metadata = entry
            .metadata()
            .map_err(|error| format!("{} {}: {error}", i18n::METADATA_ERROR, path.display()))?;
        scanned_files += 1;
        if scanned_files % 256 == 0 {
            progress
                .files_scanned
                .store(scanned_files, Ordering::Relaxed);
        }
        size_groups
            .entry(metadata.len())
            .or_default()
            .push(FileEntry {
                is_sensitive: is_sensitive_path(&path),
                path,
                size: metadata.len(),
            });
    }
    progress
        .files_scanned
        .store(scanned_files, Ordering::Relaxed);

    let candidates: Vec<(u64, FileEntry)> = size_groups
        .into_iter()
        .filter(|(size, files)| *size > 0 && files.len() > 1)
        .flat_map(|(size, files)| files.into_iter().map(move |file| (size, file)))
        .collect();

    progress.set_stage(ScanStage::PartialHash, candidates.len() as u64);
    let partial_hashes: Vec<(u64, [u8; 32], FileEntry)> = candidates
        .into_par_iter()
        .map(|(size, file)| {
            let hash = compute_partial_hash(&file.path, size).map_err(|error| {
                format!("{} {}: {error}", i18n::READ_ERROR, file.path.display())
            })?;
            progress.work_done.fetch_add(1, Ordering::Relaxed);
            Ok((size, hash, file))
        })
        .collect::<Result<_, String>>()?;

    let mut partial_groups: HashMap<(u64, [u8; 32]), Vec<FileEntry>> = HashMap::new();
    for (size, hash, file) in partial_hashes {
        partial_groups.entry((size, hash)).or_default().push(file);
    }

    let full_candidates: Vec<(u64, FileEntry)> = partial_groups
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .flat_map(|((size, _), files)| files.into_iter().map(move |file| (size, file)))
        .collect();
    let full_hash_bytes = full_candidates
        .iter()
        .map(|(_, file)| file.size)
        .fold(0_u64, u64::saturating_add);
    progress.set_stage(ScanStage::FullHash, full_hash_bytes);
    let full_hashes: Vec<(u64, String, FileEntry)> = full_candidates
        .into_par_iter()
        .map(|(size, file)| {
            let hash = compute_full_hash(&file.path, progress).map_err(|error| {
                format!("{} {}: {error}", i18n::READ_ERROR, file.path.display())
            })?;
            Ok((size, hash, file))
        })
        .collect::<Result<_, String>>()?;

    let mut exact_groups: HashMap<(u64, String), Vec<FileEntry>> = HashMap::new();
    for (size, hash, file) in full_hashes {
        exact_groups.entry((size, hash)).or_default().push(file);
    }

    let mut groups: Vec<DuplicateGroup> = exact_groups
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|((size, hash), files)| DuplicateGroup {
            hash,
            file_size: size,
            category: classify_extension(&files[0].path).to_owned(),
            files,
        })
        .collect();

    groups.sort_by_key(|group| std::cmp::Reverse(group.recoverable_size()));

    Ok(ScanReport {
        groups,
        scanned_files,
        elapsed_seconds: started.elapsed().as_secs_f64(),
    })
}

fn is_sensitive_path(path: &Path) -> bool {
    let normalized = path.to_string_lossy().replace('\\', "/").to_lowercase();
    normalized.contains("/android/data")
        || normalized.contains("/pictures/qianniao")
        || normalized.contains("appdata")
        || normalized.contains("system32")
}

fn classify_extension(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("apk" | "exe" | "msi" | "deb" | "dmg") => i18n::CATEGORY_INSTALLER,
        Some("mp4" | "mkv" | "avi" | "mov") => i18n::CATEGORY_VIDEO,
        Some("jpg" | "jpeg" | "png" | "webp" | "gif") => i18n::CATEGORY_IMAGE,
        Some("mp3" | "wav" | "flac" | "aac") => i18n::CATEGORY_AUDIO,
        Some("pdf" | "docx" | "xlsx" | "txt" | "md") => i18n::CATEGORY_DOCUMENT,
        Some("zip" | "rar" | "7z" | "tar" | "gz") => i18n::CATEGORY_ARCHIVE,
        _ => i18n::CATEGORY_OTHER,
    }
}

fn compute_partial_hash(path: &Path, size: u64) -> std::io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = Hasher::new();
    let mut buffer = [0u8; SAMPLE_SIZE];
    let count = file.read(&mut buffer)?;
    hasher.update(&buffer[..count]);

    if size > (SAMPLE_SIZE * 2) as u64 {
        file.seek(SeekFrom::End(-(SAMPLE_SIZE as i64)))?;
        let count = file.read(&mut buffer)?;
        hasher.update(&buffer[..count]);
    }

    Ok(*hasher.finalize().as_bytes())
}

fn compute_full_hash(path: &Path, progress: &ScanProgress) -> std::io::Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::with_capacity(65_536, file);
    let mut hasher = Hasher::new();
    let mut buffer = [0u8; 65_536];

    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
        progress
            .work_done
            .fetch_add(count as u64, Ordering::Relaxed);
    }

    Ok(hasher.finalize().to_hex().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn scan_groups_identical_files_and_keeps_distinct_content_separate() {
        let unique_id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "fast-dedup-test-{}-{unique_id}",
            std::process::id()
        ));
        fs::create_dir(&root).expect("create test directory");
        let duplicate_a = root.join("copy-a.txt");
        let duplicate_b = root.join("copy-b.txt");
        let distinct = root.join("different.txt");
        let empty = root.join("empty.txt");
        fs::write(&duplicate_a, b"same content").expect("write test file");
        fs::write(&duplicate_b, b"same content").expect("write test file");
        fs::write(&distinct, b"other contnt").expect("write test file");
        fs::write(&empty, b"").expect("write empty test file");

        let progress = ScanProgress::default();
        let report = scan_directory_with_progress(&root, &progress).expect("scan test directory");

        assert_eq!(report.scanned_files, 4);
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].files.len(), 2);
        assert_eq!(report.groups[0].recoverable_size(), 12);
        let progress = progress.snapshot();
        assert_eq!(progress.stage, ScanStage::FullHash);
        assert_eq!(progress.work_done, 24);
        assert_eq!(progress.work_total, 24);

        fs::remove_dir_all(root).expect("clean test directory");
    }

    #[test]
    fn scan_rejects_a_missing_directory() {
        let missing = Path::new("directory-that-does-not-exist-fast-dedup");
        assert!(scan_directory_with_progress(missing, &ScanProgress::default()).is_err());
    }
}
