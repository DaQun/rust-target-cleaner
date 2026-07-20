//! 本地设置持久化（扫描路径、语言等）。

use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n::Language;

const APP_DIR: &str = "rust-target-cleaner";
const SETTINGS_FILE: &str = "settings.ini";

#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub scan_root: Option<String>,
    pub max_depth: Option<usize>,
    pub language: Option<Language>,
}

fn settings_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join(APP_DIR).join(SETTINGS_FILE))
}

/// 从用户配置目录加载设置；失败则返回空默认。
pub fn load() -> Settings {
    let Some(path) = settings_path() else {
        return Settings::default();
    };
    load_from(&path)
}

fn load_from(path: &Path) -> Settings {
    let Ok(text) = fs::read_to_string(path) else {
        return Settings::default();
    };
    let mut settings = Settings::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "scan_root" if !value.is_empty() => {
                settings.scan_root = Some(value.to_string());
            }
            "max_depth" => {
                if let Ok(n) = value.parse::<usize>()
                    && (1..=64).contains(&n)
                {
                    settings.max_depth = Some(n);
                }
            }
            "language" => {
                settings.language = Language::from_code(value);
            }
            _ => {}
        }
    }
    settings
}

/// 保存设置；目录不存在时自动创建。
pub fn save(settings: &Settings) {
    let Some(path) = settings_path() else {
        eprintln!("warning: cannot resolve config dir; settings not saved");
        return;
    };
    if let Some(parent) = path.parent()
        && let Err(e) = fs::create_dir_all(parent)
    {
        eprintln!(
            "warning: create config dir failed {}: {e}",
            parent.display()
        );
        return;
    }

    let mut body = String::from("# rust-target-cleaner settings\n");
    if let Some(root) = &settings.scan_root {
        // 路径中的换行极少见；去掉以免破坏 ini
        let root = root.replace(['\r', '\n'], "");
        body.push_str(&format!("scan_root={root}\n"));
    }
    if let Some(depth) = settings.max_depth {
        body.push_str(&format!("max_depth={depth}\n"));
    }
    if let Some(lang) = settings.language {
        body.push_str(&format!("language={}\n", lang.as_code()));
    }

    if let Err(e) = fs::write(&path, body) {
        eprintln!("warning: write config failed {}: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn roundtrip_settings_file() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rtc-settings-{stamp}.ini"));
        let body = "\
# test
scan_root=D:\\workspace\\rust
max_depth=16
language=en
";
        fs::write(&path, body).unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.scan_root.as_deref(), Some(r"D:\workspace\rust"));
        assert_eq!(loaded.max_depth, Some(16));
        assert_eq!(loaded.language, Some(Language::En));

        let _ = fs::remove_file(&path);
    }
}
