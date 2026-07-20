use std::path::Path;

use rayon::prelude::*;
use walkdir::WalkDir;

/// 递归计算目录占用的磁盘字节数。权限错误等会被忽略（计为 0）。
pub fn dir_size(path: &Path) -> u64 {
    if !path.is_dir() {
        return path.metadata().map(|m| m.len()).unwrap_or(0);
    }

    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.metadata().map(|m| m.len()).unwrap_or(0))
        .sum()
}

/// 并行计算多个目录的体积，顺序与输入一致。
pub fn dir_sizes(paths: &[impl AsRef<Path> + Sync]) -> Vec<u64> {
    paths
        .par_iter()
        .map(|p| dir_size(p.as_ref()))
        .collect()
}
