//! 为 egui 加载系统 CJK 字体，避免中文显示为方框（tofu）。

use eframe::egui;

/// 按优先级尝试的系统字体路径（Windows 常见中文字体，优先 TTF 单文件）。
const CANDIDATE_FONTS: &[&str] = &[
    // 等线 / 黑体 —— 单文件 TTF，egui/ab_glyph 兼容性最好
    r"C:\Windows\Fonts\Deng.ttf",
    r"C:\Windows\Fonts\Dengl.ttf",
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\simsunb.ttf",
    // 部分环境只有 TTC
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\msyhl.ttc",
    r"C:\Windows\Fonts\simsun.ttc",
    // macOS
    "/System/Library/Fonts/PingFang.ttc",
    "/System/Library/Fonts/STHeiti Light.ttc",
    "/Library/Fonts/Arial Unicode.ttf",
    // Linux 常见 Noto
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
];

const FONT_NAME: &str = "cjk_fallback";

/// 将系统中文字体插入 egui 默认字体族最前，作为主字体以正确渲染中文。
pub fn install_cjk_fonts(ctx: &egui::Context) {
    let Some((path, data)) = load_first_available() else {
        eprintln!(
            "警告: 未找到可用的中文字体，界面中文可能显示为方框。\
             请安装「等线」或「黑体」等系统字体。"
        );
        return;
    };

    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        FONT_NAME.to_owned(),
        std::sync::Arc::new(egui::FontData::from_owned(data)),
    );

    // 插到最前：中英混排时优先用该字体（多数中文字体也含基本拉丁字符）
    for family in [
        egui::FontFamily::Proportional,
        egui::FontFamily::Monospace,
    ] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, FONT_NAME.to_owned());
    }

    ctx.set_fonts(fonts);
    eprintln!("已加载中文字体: {}", path.display());
}

fn load_first_available() -> Option<(std::path::PathBuf, Vec<u8>)> {
    for path in CANDIDATE_FONTS {
        let path = std::path::Path::new(path);
        if !path.is_file() {
            continue;
        }
        match std::fs::read(path) {
            Ok(data) if !data.is_empty() => {
                return Some((path.to_path_buf(), data));
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("读取字体失败 {}: {e}", path.display());
            }
        }
    }
    None
}
