//! Real host functions for `.lumex` programs running in the native runtime.
//! The compiler routes `fs_*` builtins here when production mode is on, so the
//! app reads and writes the actual filesystem instead of simulated values.

use std::path::Path;

pub fn fs_exists(path: &str) -> bool {
    Path::new(path).exists()
}

pub fn fs_read_str(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

pub fn fs_write_str(path: &str, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{path}: {e}"))
}

/// Entry names (not full paths) of a directory, sorted.
pub fn fs_list_dir(path: &str) -> Result<Vec<String>, String> {
    let read = std::fs::read_dir(path).map_err(|e| format!("{path}: {e}"))?;
    let mut names: Vec<String> = read
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    Ok(names)
}

pub fn fs_mkdir(path: &str) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|e| format!("{path}: {e}"))
}

/// Removes a file, or a directory and everything under it.
pub fn fs_remove(path: &str) -> Result<(), String> {
    let target = Path::new(path);
    let result = if target.is_dir() {
        std::fs::remove_dir_all(target)
    } else {
        std::fs::remove_file(target)
    };
    result.map_err(|e| format!("{path}: {e}"))
}

pub fn fs_copy(from: &str, to: &str) -> Result<(), String> {
    std::fs::copy(from, to).map(|_| ()).map_err(|e| format!("{from} -> {to}: {e}"))
}

pub fn fs_move(from: &str, to: &str) -> Result<(), String> {
    std::fs::rename(from, to).map_err(|e| format!("{from} -> {to}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filesystem_round_trip() {
        let dir = std::env::temp_dir().join(format!("lumex_host_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let dir_text = dir.to_string_lossy().to_string();
        fs_mkdir(&dir_text).expect("mkdir");
        let file = format!("{dir_text}/a.txt");
        let moved = format!("{dir_text}/b.txt");
        assert!(!fs_exists(&file));
        fs_write_str(&file, "hello").expect("write");
        assert!(fs_exists(&file));
        assert_eq!(fs_read_str(&file).expect("read"), "hello");
        assert_eq!(fs_list_dir(&dir_text).expect("list"), vec!["a.txt".to_string()]);
        fs_copy(&file, &format!("{dir_text}/c.txt")).expect("copy");
        fs_move(&file, &moved).expect("move");
        assert!(!fs_exists(&file));
        assert!(fs_exists(&moved));
        assert!(fs_read_str(&file).is_err());
        fs_remove(&dir_text).expect("remove");
        assert!(!fs_exists(&dir_text));
    }
}
