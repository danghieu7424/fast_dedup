use crate::entities::duplicate::{DuplicateGroup, FileEntry, ScanReport};
use crate::shared::i18n;
use blake3::Hasher;
use jwalk::WalkDir;
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Instant;

const SAMPLE_SIZE: usize = 4096;

pub fn scan_directory(root: &Path) -> Result<ScanReport, String> {
    if !root.is_dir() {
        return Err(format!("{}: {}", i18n::INVALID_FOLDER, root.display()));
    }

    let started = Instant::now();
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
        size_groups
            .entry(metadata.len())
            .or_default()
            .push(FileEntry {
                is_sensitive: is_sensitive_path(&path),
                path,
                size: metadata.len(),
            });
    }

    let candidates: Vec<(u64, Vec<FileEntry>)> = size_groups
        .into_iter()
        .filter(|(size, files)| *size > 0 && files.len() > 1)
        .collect();
    let mut groups: Vec<DuplicateGroup> = candidates
        .into_par_iter()
        .map(|(size, files)| find_exact_duplicates(size, files))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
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

fn find_exact_duplicates(size: u64, files: Vec<FileEntry>) -> Result<Vec<DuplicateGroup>, String> {
    let partial_hashes: Vec<([u8; 32], FileEntry)> = files
        .into_par_iter()
        .map(|file| {
            let hash = compute_partial_hash(&file.path, size).map_err(|error| {
                format!("{} {}: {error}", i18n::READ_ERROR, file.path.display())
            })?;
            Ok((hash, file))
        })
        .collect::<Result<_, String>>()?;

    let mut partial_groups: HashMap<[u8; 32], Vec<FileEntry>> = HashMap::new();
    for (hash, file) in partial_hashes {
        partial_groups.entry(hash).or_default().push(file);
    }

    let mut result = Vec::new();
    for partial_files in partial_groups.into_values().filter(|files| files.len() > 1) {
        let full_hashes: Vec<(String, FileEntry)> = partial_files
            .into_par_iter()
            .map(|file| {
                let hash = compute_full_hash(&file.path).map_err(|error| {
                    format!("{} {}: {error}", i18n::READ_ERROR, file.path.display())
                })?;
                Ok((hash, file))
            })
            .collect::<Result<_, String>>()?;

        let mut exact_groups: HashMap<String, Vec<FileEntry>> = HashMap::new();
        for (hash, file) in full_hashes {
            exact_groups.entry(hash).or_default().push(file);
        }

        for (hash, exact_files) in exact_groups
            .into_iter()
            .filter(|(_, files)| files.len() > 1)
        {
            result.push(DuplicateGroup {
                hash,
                file_size: size,
                category: classify_extension(&exact_files[0].path).to_owned(),
                files: exact_files,
            });
        }
    }

    Ok(result)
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

fn compute_full_hash(path: &Path) -> std::io::Result<String> {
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

        let report = scan_directory(&root).expect("scan test directory");

        assert_eq!(report.scanned_files, 4);
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].files.len(), 2);
        assert_eq!(report.groups[0].recoverable_size(), 12);

        fs::remove_dir_all(root).expect("clean test directory");
    }

    #[test]
    fn scan_rejects_a_missing_directory() {
        let missing = Path::new("directory-that-does-not-exist-fast-dedup");
        assert!(scan_directory(missing).is_err());
    }
}
