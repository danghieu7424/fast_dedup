use std::path::Path;
use std::process::Command;

pub fn open_location(path: &Path) -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(format!("/select,{}", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Không thể mở vị trí tệp: {error}"))
}

pub fn move_to_recycle_bin(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|error| error.to_string())
}
