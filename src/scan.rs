use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

/// 扫描到的一条 target 记录（尚未含体积与选中状态）。
#[derive(Debug, Clone)]
pub struct FoundTarget {
    pub project_dir: PathBuf,
    pub target_dir: PathBuf,
}

/// 扫描配置。
#[derive(Debug, Clone)]
pub struct ScanConfig {
    pub root: PathBuf,
    /// 相对 root 的最大深度；0 表示只扫 root 本身。
    pub max_depth: usize,
}

/// 在 `root` 下查找「含 Cargo.toml 的目录」及其 `./target` 子目录。
///
/// 安全策略：仅当父目录存在 `Cargo.toml` 时才把 `target` 当作候选，
/// 避免误删无关的 `target` 文件夹。
pub fn find_targets(config: &ScanConfig) -> Vec<FoundTarget> {
    let root = &config.root;
    if !root.is_dir() {
        return Vec::new();
    }

    let mut results = Vec::new();

    let walker = WalkDir::new(root)
        .max_depth(config.max_depth)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| should_descend(e));

    for entry in walker.filter_map(|e| e.ok()) {
        if !entry.file_type().is_dir() {
            continue;
        }
        let dir = entry.path();
        if !is_cargo_project(dir) {
            continue;
        }
        let target_dir = dir.join("target");
        if target_dir.is_dir() && looks_like_cargo_target(&target_dir) {
            results.push(FoundTarget {
                project_dir: dir.to_path_buf(),
                target_dir,
            });
        }
    }

    // 同一 target 可能因 walk 顺序重复（极少见）；按 target 路径去重。
    results.sort_by(|a, b| a.target_dir.cmp(&b.target_dir));
    results.dedup_by(|a, b| a.target_dir == b.target_dir);
    results
}

fn should_descend(entry: &DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    // 剪枝：不进入 target / 常见噪音目录
    if entry.depth() > 0 {
        match name.as_ref() {
            "target" | "node_modules" | ".git" | ".svn" | ".hg" | "dist" | "build"
            | ".idea" | ".vscode" | "__pycache__" | ".tox" | "venv" | ".venv" => {
                return false;
            }
            _ => {}
        }
        // 隐藏目录（除 root）一般跳过，加快扫描
        if name.starts_with('.') {
            return false;
        }
    }
    true
}

fn is_cargo_project(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file()
}

/// 额外校验，降低误判：有典型 cargo 产物标记之一即可。
/// 若 target 几乎为空（刚 cargo init 后），父目录有 Cargo.toml 也接受。
fn looks_like_cargo_target(target: &Path) -> bool {
    if target.join("CACHEDIR.TAG").is_file() {
        return true;
    }
    if target.join(".rustc_info.json").is_file() {
        return true;
    }
    for name in ["debug", "release", "tmp", "package", "doc", "flycheck0"] {
        if target.join(name).exists() {
            return true;
        }
    }
    // 空或未知结构：只要父级是 Cargo 项目仍视为候选（用户可勾选）
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn finds_cargo_target() {
        let tmp = std::env::temp_dir().join(format!(
            "rtc-scan-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("proj/target/debug")).unwrap();
        fs::write(tmp.join("proj/Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();

        let found = find_targets(&ScanConfig {
            root: tmp.clone(),
            max_depth: 8,
        });
        assert_eq!(found.len(), 1);
        assert!(found[0].target_dir.ends_with("proj/target") || found[0].target_dir.ends_with(r"proj\target"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn ignores_bare_target_without_cargo_toml() {
        let tmp = std::env::temp_dir().join(format!(
            "rtc-scan-bare-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("other/target/debug")).unwrap();

        let found = find_targets(&ScanConfig {
            root: tmp.clone(),
            max_depth: 8,
        });
        assert!(found.is_empty());

        let _ = fs::remove_dir_all(&tmp);
    }
}
