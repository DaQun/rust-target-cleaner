//! 界面中英文文案。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    Zh,
    En,
}

impl Language {
    pub fn as_code(self) -> &'static str {
        match self {
            Language::Zh => "zh",
            Language::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "zh" | "zh-cn" | "zh_cn" | "cn" | "chinese" => Some(Language::Zh),
            "en" | "en-us" | "en_us" | "english" => Some(Language::En),
            _ => None,
        }
    }

    /// 根据环境变量粗略猜测默认语言（无配置时使用）。
    pub fn detect_system() -> Self {
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(key) {
                let lower = val.to_ascii_lowercase();
                if lower.starts_with("zh") {
                    return Language::Zh;
                }
                if lower.starts_with("en") {
                    return Language::En;
                }
            }
        }
        // 本工具中文用户居多，默认中文
        Language::Zh
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::Zh => "中文",
            Language::En => "English",
        }
    }
}

/// 某一语言下的全部 UI 字符串。
#[derive(Clone, Copy)]
pub struct Texts {
    pub app_title: &'static str,
    pub subtitle: &'static str,
    pub scan_path: &'static str,
    pub scan_path_hint: &'static str,
    pub browse: &'static str,
    pub browse_dialog_title: &'static str,
    pub scan: &'static str,
    pub max_depth: &'static str,
    pub max_depth_hint: &'static str,
    pub max_depth_hover: &'static str,
    pub rule_hint: &'static str,
    pub select_all_pending: &'static str,
    pub select_none: &'static str,
    pub sort_label: &'static str,
    pub sort_size: &'static str,
    pub sort_size_desc: &'static str,
    pub sort_size_asc: &'static str,
    pub sort_size_hover: &'static str,
    pub sort_mtime: &'static str,
    pub sort_mtime_desc: &'static str,
    pub sort_mtime_asc: &'static str,
    pub sort_mtime_hover: &'static str,
    pub col_project: &'static str,
    pub col_target: &'static str,
    pub col_size: &'static str,
    pub col_modified: &'static str,
    pub col_status: &'static str,
    pub modified_hover: &'static str,
    pub status_pending: &'static str,
    pub status_deleted: &'static str,
    pub empty_hint: &'static str,
    pub scanning_hint: &'static str,
    pub clean_selected: &'static str,
    pub clean_selected_hover: &'static str,
    pub confirm_title: &'static str,
    pub confirm_irreversible: &'static str,
    pub cancel: &'static str,
    pub confirm_delete: &'static str,
    pub language: &'static str,
    pub welcome: &'static str,
    pub invalid_path: &'static str,
    pub scanning: &'static str,
    pub scan_done: &'static str,
    pub nothing_selected: &'static str,
    pub cleaning: &'static str,
    pub cleaning_progress: &'static str,
    pub clean_done: &'static str,
    pub summary: &'static str,
    pub warnings: &'static str,
    pub clean_already_gone: &'static str,
    pub clean_not_dir: &'static str,
    pub clean_reject: &'static str,
    pub clean_removed: &'static str,
    pub clean_failed: &'static str,
}

pub const ZH: Texts = Texts {
    app_title: "Rust Target Cleaner",
    subtitle: "扫描 Cargo 项目的 target 目录，预览体积后安全清理。",
    scan_path: "扫描路径:",
    scan_path_hint: "选择或输入要扫描的根目录",
    browse: "浏览…",
    browse_dialog_title: "选择扫描根目录",
    scan: "扫描",
    max_depth: "最大深度:",
    max_depth_hint: "（相对扫描根的层数，默认 6 通常够用）",
    max_depth_hover: "例如根为 D:\\dev 时，深度 3 可扫到 D:\\dev\\a\\b\\Cargo.toml。\n扫整个用户目录时建议 4–6；只扫项目区可适当加大。",
    rule_hint: "识别规则: 父目录含 Cargo.toml 的 target/",
    select_all_pending: "全选待清理",
    select_none: "全不选",
    sort_label: "排序:",
    sort_size: "体积",
    sort_size_desc: "体积 ▼",
    sort_size_asc: "体积 ▲",
    sort_size_hover: "按占用体积排序（再次点击切换升/降序）",
    sort_mtime: "最近修改",
    sort_mtime_desc: "最近修改 ▼",
    sort_mtime_asc: "最近修改 ▲",
    sort_mtime_hover: "按 target 最近修改时间排序（再次点击切换升/降序）",
    col_project: "项目路径",
    col_target: "target 路径",
    col_size: "体积",
    col_modified: "最近修改",
    col_status: "状态",
    modified_hover: "target 目录的最近修改时间",
    status_pending: "待清理",
    status_deleted: "已删除",
    empty_hint: "暂无结果。选择一个包含 Rust 项目的目录并点击「扫描」。",
    scanning_hint: "扫描并计算体积中，请稍候…",
    clean_selected: "清理选中…",
    clean_selected_hover: "永久删除选中的 target 目录",
    confirm_title: "确认清理",
    confirm_irreversible: "此操作不可恢复（不会进入回收站）。项目源码不会被删除。",
    cancel: "取消",
    confirm_delete: "确认永久删除",
    language: "语言",
    welcome: "选择扫描路径后点击「扫描」",
    invalid_path: "路径无效或不是目录",
    scanning: "正在扫描",
    scan_done: "扫描完成：找到 {n} 个 target，合计 {size}",
    nothing_selected: "没有选中可清理的项",
    cleaning: "正在清理 0/{total} …",
    cleaning_progress: "正在清理… 已处理约 {finished} 项，剩余选中 {remaining}",
    clean_done: "清理完成：成功 {ok}，失败 {err}",
    summary: "共 {total_n} 项 · 合计 {total_size} · 选中 {sel_n} · 可释放约 {sel_size}",
    warnings: "{n} 条警告",
    clean_already_gone: "目录已不存在",
    clean_not_dir: "路径不是目录",
    clean_reject: "安全拒绝：目录名不是 target",
    clean_removed: "已删除",
    clean_failed: "删除失败: {err}",
};

pub const EN: Texts = Texts {
    app_title: "Rust Target Cleaner",
    subtitle: "Scan Cargo project target directories, preview size, then clean safely.",
    scan_path: "Scan path:",
    scan_path_hint: "Choose or type a root directory to scan",
    browse: "Browse…",
    browse_dialog_title: "Select scan root",
    scan: "Scan",
    max_depth: "Max depth:",
    max_depth_hint: "(levels under the root; 6 is usually enough)",
    max_depth_hover: "E.g. root D:\\dev with depth 3 reaches D:\\dev\\a\\b\\Cargo.toml.\nUse 4–6 when scanning the home folder; increase for deep project trees.",
    rule_hint: "Rule: only target/ next to a Cargo.toml",
    select_all_pending: "Select all pending",
    select_none: "Select none",
    sort_label: "Sort:",
    sort_size: "Size",
    sort_size_desc: "Size ▼",
    sort_size_asc: "Size ▲",
    sort_size_hover: "Sort by size (click again to toggle direction)",
    sort_mtime: "Modified",
    sort_mtime_desc: "Modified ▼",
    sort_mtime_asc: "Modified ▲",
    sort_mtime_hover: "Sort by last modified time (click again to toggle direction)",
    col_project: "Project",
    col_target: "target path",
    col_size: "Size",
    col_modified: "Modified",
    col_status: "Status",
    modified_hover: "Last modification time of the target directory",
    status_pending: "Pending",
    status_deleted: "Deleted",
    empty_hint: "No results yet. Pick a folder with Rust projects and click Scan.",
    scanning_hint: "Scanning and measuring sizes…",
    clean_selected: "Clean selected…",
    clean_selected_hover: "Permanently delete selected target directories",
    confirm_title: "Confirm clean",
    confirm_irreversible: "This cannot be undone (no Recycle Bin). Project source files are not deleted.",
    cancel: "Cancel",
    confirm_delete: "Delete permanently",
    language: "Language",
    welcome: "Choose a path, then click Scan",
    invalid_path: "Invalid path or not a directory",
    scanning: "Scanning",
    scan_done: "Scan done: {n} target dir(s), total {size}",
    nothing_selected: "Nothing selected to clean",
    cleaning: "Cleaning 0/{total} …",
    cleaning_progress: "Cleaning… ~{finished} done, {remaining} selected left",
    clean_done: "Clean finished: {ok} ok, {err} failed",
    summary: "{total_n} item(s) · total {total_size} · selected {sel_n} · free ~{sel_size}",
    warnings: "{n} warning(s)",
    clean_already_gone: "Already gone",
    clean_not_dir: "Not a directory",
    clean_reject: "Rejected: folder name is not target",
    clean_removed: "Deleted",
    clean_failed: "Delete failed: {err}",
};

impl Language {
    pub fn texts(self) -> Texts {
        match self {
            Language::Zh => ZH,
            Language::En => EN,
        }
    }
}

/// 简单占位替换：`{name}` → value（按顺序传入）。
pub fn fill(template: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (k, v) in pairs {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_codes() {
        assert_eq!(Language::from_code("zh"), Some(Language::Zh));
        assert_eq!(Language::from_code("EN"), Some(Language::En));
        assert_eq!(Language::from_code("xx"), None);
    }

    #[test]
    fn fill_template() {
        assert_eq!(
            fill("a {n} b {size}", &[("n", "3"), ("size", "1 GB")]),
            "a 3 b 1 GB"
        );
    }
}
