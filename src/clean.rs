use std::path::{Path, PathBuf};

/// 删除结果（消息在 UI 层按语言渲染）。
#[derive(Debug, Clone)]
pub enum CleanOutcome {
    AlreadyMissing,
    NotDirectory,
    RejectedNotTarget,
    Removed,
    Failed(String),
}

impl CleanOutcome {
    pub fn ok(&self) -> bool {
        matches!(self, CleanOutcome::AlreadyMissing | CleanOutcome::Removed)
    }
}

/// 单条删除结果。
#[derive(Debug, Clone)]
pub struct CleanResult {
    #[allow(dead_code)]
    pub target_dir: PathBuf,
    pub outcome: CleanOutcome,
}

/// 永久删除一个 target 目录。
pub fn remove_target(target_dir: &Path) -> CleanResult {
    let target_dir = target_dir.to_path_buf();
    if !target_dir.exists() {
        return CleanResult {
            target_dir,
            outcome: CleanOutcome::AlreadyMissing,
        };
    }
    if !target_dir.is_dir() {
        return CleanResult {
            target_dir,
            outcome: CleanOutcome::NotDirectory,
        };
    }
    // 最后一道安全阀：目录名必须是 target
    if target_dir.file_name().and_then(|n| n.to_str()) != Some("target") {
        return CleanResult {
            target_dir,
            outcome: CleanOutcome::RejectedNotTarget,
        };
    }

    match std::fs::remove_dir_all(&target_dir) {
        Ok(()) => CleanResult {
            target_dir,
            outcome: CleanOutcome::Removed,
        },
        Err(e) => CleanResult {
            target_dir,
            outcome: CleanOutcome::Failed(e.to_string()),
        },
    }
}
