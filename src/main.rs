use blake3::Hasher;
use jwalk::WalkDir;
use rayon::prelude::*;
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Instant;

// Kích thước mẫu để băm nhanh ở Phễu 2 (4KB)
const SAMPLE_SIZE: usize = 4096;

/// Cấu trúc lưu trữ thông tin một tệp tin tìm thấy
#[derive(Debug, Clone)]
struct FileEntry {
    path: PathBuf,
    size: u64,
    is_sensitive: bool, // Tương đương nhãn "Cẩn thận xóa" trên ES File Explorer
}

/// Cấu trúc đại diện cho một nhóm các tệp tin trùng lặp (như từng block trong ảnh)
#[derive(Debug)]
struct DuplicateGroup {
    hash: String,
    file_size: u64,
    total_size: u64,
    category: String,
    files: Vec<FileEntry>,
}

fn main() {
    // 1. Lấy đường dẫn thư mục/ổ đĩa từ tham số dòng lệnh
    let args: Vec<String> = env::args().collect();
    let target_dir = args.get(1).map(PathBuf::from).unwrap_or_else(|| {
        eprintln!("Sử dụng: cargo run --release -- <đường_dẫn_thư_mục>");
        std::process::exit(1);
    });

    let start_time = Instant::now();
    println!("Đang quét: {:?}", target_dir);

    // 2. PHỄU 1: Duyệt cây thư mục đa luồng và gom nhóm theo kích thước (Size)
    let size_groups = group_by_size(&target_dir);

    // Lọc bỏ các kích thước chỉ có 1 file (không thể trùng) và gom thành danh sách phẳng để xử lý song song
    let candidates: Vec<(u64, Vec<FileEntry>)> = size_groups
        .into_iter()
        .filter(|(size, files)| *size > 0 && files.len() > 1)
        .collect();

    // 3. PHỄU 2 & 3: Xử lý song song bằng Rayon (Partial Hash -> Full Hash)
    let mut duplicate_groups: Vec<DuplicateGroup> = candidates
        .into_par_iter()
        .flat_map(|(size, files)| find_exact_duplicates(size, files))
        .collect();

    // Sắp xếp nhóm trùng lặp theo tổng dung lượng giảm dần (giống ES File Explorer: 15,26 MB -> 7,58 MB -> 3,27 MB)
    duplicate_groups.sort_by(|a, b| b.total_size.cmp(&a.total_size));

    // 4. Xuất báo cáo kết quả
    print_report(&duplicate_groups, start_time.elapsed().as_secs_f64());
}

/// Phễu 1: Quét toàn bộ file và gom nhóm theo kích thước byte
fn group_by_size(root: &Path) -> HashMap<u64, Vec<FileEntry>> {
    let mut map: HashMap<u64, Vec<FileEntry>> = HashMap::new();

    for entry in WalkDir::new(root).skip_hidden(false).into_iter().flatten() {
        // Chỉ xử lý file thực, bỏ qua thư mục và symlink để tránh vòng lặp vô hạn
        if entry.file_type().is_file() {
            if let Ok(metadata) = entry.metadata() {
                let size = metadata.len();
                let path = entry.path();
                let is_sensitive = check_sensitive_path(&path);

                map.entry(size).or_default().push(FileEntry {
                    path,
                    size,
                    is_sensitive,
                });
            }
        }
    }
    map
}

/// Kiểm tra đường dẫn có nằm trong vùng dữ liệu ứng dụng/hệ thống hay không
fn check_sensitive_path(path: &Path) -> bool {
    let path_str = path.to_string_lossy().to_lowercase();
    // Các từ khóa nhận diện thư mục dữ liệu nội bộ của app hoặc hệ thống
    path_str.contains("/android/data")
        || path_str.contains("/pictures/qianniao")
        || path_str.contains("appdata")
        || path_str.contains("system32")
}

/// Phân loại định dạng cơ bản dựa trên phần mở rộng (Extension)
fn classify_extension(path: &Path) -> String {
    match path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()).as_deref() {
        Some("apk" | "exe" | "msi" | "deb" | "dmg") => "Ứng dụng / Bộ cài".to_string(),
        Some("mp4" | "mkv" | "avi" | "mov") => "Video".to_string(),
        Some("jpg" | "jpeg" | "png" | "webp" | "gif") => "Hình ảnh".to_string(),
        Some("mp3" | "wav" | "flac" | "aac") => "Âm thanh".to_string(),
        Some("pdf" | "docx" | "xlsx" | "txt" | "md") => "Tài liệu".to_string(),
        Some("zip" | "rar" | "7z" | "tar" | "gz") => "Tệp nén".to_string(),
        _ => "Khác".to_string(),
    }
}

/// Phễu 2 & Phễu 3: Lọc bằng băm một phần, sau đó xác nhận bằng băm toàn bộ file
fn find_exact_duplicates(size: u64, files: Vec<FileEntry>) -> Vec<DuplicateGroup> {
    // Bước 2A: Gom nhóm theo Partial Hash (4KB đầu + 4KB cuối)
    let mut partial_map: HashMap<[u8; 32], Vec<FileEntry>> = HashMap::new();
    for file in files {
        if let Ok(p_hash) = compute_partial_hash(&file.path, size) {
            partial_map.entry(p_hash).or_default().push(file);
        }
    }

    let mut result = Vec::new();

    // Bước 2B: Với các nhóm vẫn còn >= 2 file sau Partial Hash, tiến hành Full Hash
    for (_, p_files) in partial_map {
        if p_files.len() < 2 {
            continue;
        }

        let mut full_map: HashMap<String, Vec<FileEntry>> = HashMap::new();
        for file in p_files {
            if let Ok(f_hash) = compute_full_hash(&file.path) {
                full_map.entry(f_hash).or_default().push(file);
            }
        }

        for (hash, exact_files) in full_map {
            if exact_files.len() > 1 {
                let count = exact_files.len() as u64;
                let category = classify_extension(&exact_files[0].path);
                result.push(DuplicateGroup {
                    hash,
                    file_size: size,
                    total_size: size * count,
                    category,
                    files: exact_files,
                });
            }
        }
    }

    result
}

/// Tính mã băm BLAKE3 cho 4KB đầu và 4KB cuối của file
fn compute_partial_hash(path: &Path, size: u64) -> std::io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = Hasher::new();
    let mut buffer = [0u8; SAMPLE_SIZE];

    // Đọc tối đa 4KB đầu
    let n = file.read(&mut buffer)?;
    hasher.update(&buffer[..n]);

    // Nếu file lớn hơn 8KB, nhảy tới 4KB cuối cùng để đọc tiếp
    if size > (SAMPLE_SIZE * 2) as u64 {
        file.seek(SeekFrom::End(-(SAMPLE_SIZE as i64)))?;
        let n_end = file.read(&mut buffer)?;
        hasher.update(&buffer[..n_end]);
    }

    Ok(*hasher.finalize().as_bytes())
}

/// Tính mã băm BLAKE3 cho toàn bộ nội dung file bằng Buffered Reader
fn compute_full_hash(path: &Path) -> std::io::Result<String> {
    let file = File::open(path)?;
    // Dùng buffer 64KB để tối ưu số lần gọi syscall read()
    let mut reader = BufReader::with_capacity(65536, file);
    let mut hasher = Hasher::new();
    let mut buffer = [0u8; 65536];

    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }

    Ok(hasher.finalize().to_hex().to_string())
}

/// Định dạng dung lượng sang MB/GB dễ đọc
fn format_bytes(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = MB * 1024.0;
    if bytes as f64 >= GB {
        format!("{:.2} GB", bytes as f64 / GB)
    } else {
        format!("{:.2} MB", bytes as f64 / MB)
    }
}

/// In kết quả ra màn hình theo cấu trúc gom nhóm
fn print_report(groups: &[DuplicateGroup], elapsed_secs: f64) {
    let total_files: usize = groups.iter().map(|g| g.files.len()).sum();
    let total_wasted_bytes: u64 = groups
        .iter()
        .map(|g| g.file_size * (g.files.len() as u64 - 1))
        .sum();

    println!("\n==========================================");
    println!("Hoàn tất trong: {:.2} giây", elapsed_secs);
    println!(
        "Tổng số nhóm trùng: {} | Tổng file: {} | Dung lượng có thể giải phóng: {}",
        groups.len(),
        total_files,
        format_bytes(total_wasted_bytes)
    );
    println!("==========================================\n");

    for (idx, group) in groups.iter().enumerate() {
        println!(
            "Nhóm #{} [{}] - {} mục (Tổng: {} | Mỗi file: {})",
            idx + 1,
            group.category,
            group.files.len(),
            format_bytes(group.total_size),
            format_bytes(group.file_size)
        );
        for f in &group.files {
            let warning = if f.is_sensitive { " [CẨN THẬN XÓA]" } else { "" };
            println!("   ├── {:?}{}", f.path, warning);
        }
        println!();
    }
}