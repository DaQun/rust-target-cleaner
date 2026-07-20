use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::SystemTime;

use eframe::egui;

use crate::clean::{self, CleanOutcome, CleanResult};
use crate::i18n::{self, Language, Texts};
use crate::scan::{self, FoundTarget, ScanConfig};
use crate::settings::{self, Settings};
use crate::size;
use crate::util::{format_bytes, format_system_time, path_modified};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryStatus {
    Pending,
    Deleted,
    Error,
}

#[derive(Debug, Clone)]
pub struct TargetEntry {
    pub project_dir: PathBuf,
    pub target_dir: PathBuf,
    pub size_bytes: u64,
    /// target 目录最近修改时间。
    pub modified: Option<SystemTime>,
    pub selected: bool,
    pub status: EntryStatus,
    /// 仅 Error 时使用（原始错误信息，语言无关）。
    pub error_detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Phase {
    Idle,
    Scanning,
    Ready,
    Cleaning,
}

enum WorkerMsg {
    ScanDone {
        entries: Vec<TargetEntry>,
        warnings: Vec<String>,
    },
    CleanProgress {
        index: usize,
        result: CleanResult,
    },
    CleanDone,
}

pub struct TargetCleanerApp {
    lang: Language,
    scan_root: String,
    max_depth: usize,
    entries: Vec<TargetEntry>,
    phase: Phase,
    status_line: String,
    warnings: Vec<String>,
    show_confirm: bool,
    sort_desc: bool,
    /// 首帧自动扫描（`--auto-scan`，便于截图/演示）。
    auto_scan_pending: bool,
    rx: Receiver<WorkerMsg>,
    tx: Sender<WorkerMsg>,
}

impl TargetCleanerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = mpsc::channel();
        let saved = settings::load();
        let home = dirs::home_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| ".".into());

        let scan_root = saved
            .scan_root
            .filter(|p| PathBuf::from(p).is_dir())
            .unwrap_or(home);
        // 默认 6：覆盖 root/a/b/c/d/project 一类常见布局，避免从主目录扫得过深过慢
        let max_depth = saved.max_depth.unwrap_or(6).clamp(1, 64);
        let lang = saved.language.unwrap_or_else(Language::detect_system);
        let t = lang.texts();
        let auto_scan_pending = std::env::args().any(|a| a == "--auto-scan");

        Self {
            lang,
            scan_root,
            max_depth,
            entries: Vec::new(),
            phase: Phase::Idle,
            status_line: t.welcome.into(),
            warnings: Vec::new(),
            show_confirm: false,
            sort_desc: true,
            auto_scan_pending,
            rx,
            tx,
        }
    }

    fn t(&self) -> Texts {
        self.lang.texts()
    }

    fn persist_prefs(&self) {
        let root = self.scan_root.trim();
        settings::save(&Settings {
            scan_root: if root.is_empty() {
                None
            } else {
                Some(root.to_string())
            },
            max_depth: Some(self.max_depth),
            language: Some(self.lang),
        });
    }

    fn set_language(&mut self, lang: Language) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        self.persist_prefs();
        self.refresh_status_line();
    }

    /// 切换语言后，按当前状态重写状态栏（避免停留在旧语言）。
    fn refresh_status_line(&mut self) {
        let t = self.t();
        self.status_line = match self.phase {
            Phase::Idle => t.welcome.into(),
            Phase::Scanning => {
                i18n::fill(
                    "{scanning} {path} …",
                    &[
                        ("scanning", t.scanning),
                        ("path", self.scan_root.trim()),
                    ],
                )
            }
            Phase::Ready => {
                if self.entries.is_empty() {
                    t.welcome.into()
                } else {
                    let n = self.entries.len().to_string();
                    let size = format_bytes(self.total_size());
                    i18n::fill(
                        t.scan_done,
                        &[("n", &n), ("size", &size)],
                    )
                }
            }
            Phase::Cleaning => {
                let finished = self
                    .entries
                    .iter()
                    .filter(|e| matches!(e.status, EntryStatus::Deleted | EntryStatus::Error))
                    .count();
                let remaining = self
                    .entries
                    .iter()
                    .filter(|e| e.selected && e.status == EntryStatus::Pending)
                    .count();
                let finished_s = finished.to_string();
                let remaining_s = remaining.to_string();
                i18n::fill(
                    t.cleaning_progress,
                    &[
                        ("finished", &finished_s),
                        ("remaining", &remaining_s),
                    ],
                )
            }
        };
    }

    fn busy(&self) -> bool {
        matches!(self.phase, Phase::Scanning | Phase::Cleaning)
    }

    fn selected_count_and_size(&self) -> (usize, u64) {
        self.entries
            .iter()
            .filter(|e| e.selected && e.status == EntryStatus::Pending)
            .fold((0usize, 0u64), |(n, s), e| (n + 1, s + e.size_bytes))
    }

    fn total_size(&self) -> u64 {
        self.entries.iter().map(|e| e.size_bytes).sum()
    }

    fn sort_entries(&mut self) {
        if self.sort_desc {
            self.entries
                .sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
        } else {
            self.entries
                .sort_by(|a, b| a.size_bytes.cmp(&b.size_bytes));
        }
    }

    fn format_outcome(&self, outcome: &CleanOutcome) -> String {
        let t = self.t();
        match outcome {
            CleanOutcome::AlreadyMissing => t.clean_already_gone.into(),
            CleanOutcome::NotDirectory => t.clean_not_dir.into(),
            CleanOutcome::RejectedNotTarget => t.clean_reject.into(),
            CleanOutcome::Removed => t.clean_removed.into(),
            CleanOutcome::Failed(err) => i18n::fill(t.clean_failed, &[("err", err)]),
        }
    }

    fn entry_status_text(&self, entry: &TargetEntry) -> String {
        let t = self.t();
        match entry.status {
            EntryStatus::Pending => t.status_pending.into(),
            EntryStatus::Deleted => t.status_deleted.into(),
            EntryStatus::Error => entry
                .error_detail
                .clone()
                .unwrap_or_else(|| t.clean_failed.replace("{err}", "")),
        }
    }

    fn start_scan(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        let t = self.t();
        let root = PathBuf::from(self.scan_root.trim());
        if !root.is_dir() {
            self.status_line = format!("{}: {}", t.invalid_path, root.display());
            return;
        }

        self.persist_prefs();

        self.phase = Phase::Scanning;
        self.entries.clear();
        self.warnings.clear();
        self.status_line = format!("{} {} …", t.scanning, root.display());
        self.show_confirm = false;

        let tx = self.tx.clone();
        let max_depth = self.max_depth;
        let ctx = ctx.clone();

        thread::spawn(move || {
            let config = ScanConfig { root, max_depth };
            let found: Vec<FoundTarget> = scan::find_targets(&config);
            let paths: Vec<PathBuf> = found.iter().map(|f| f.target_dir.clone()).collect();
            let sizes = size::dir_sizes(&paths);

            let entries: Vec<TargetEntry> = found
                .into_iter()
                .zip(sizes)
                .map(|(f, size_bytes)| {
                    let modified = path_modified(&f.target_dir);
                    TargetEntry {
                        project_dir: f.project_dir,
                        target_dir: f.target_dir,
                        size_bytes,
                        modified,
                        // 默认勾选大于 100MB 的项，其余不勾选
                        selected: size_bytes >= 100 * 1024 * 1024,
                        status: EntryStatus::Pending,
                        error_detail: None,
                    }
                })
                .collect();

            let _ = tx.send(WorkerMsg::ScanDone {
                entries,
                warnings: Vec::new(),
            });
            ctx.request_repaint();
        });
    }

    fn start_clean(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        let t = self.t();
        let indices: Vec<usize> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.selected && e.status == EntryStatus::Pending)
            .map(|(i, _)| i)
            .collect();

        if indices.is_empty() {
            self.status_line = t.nothing_selected.into();
            self.show_confirm = false;
            return;
        }

        let targets: Vec<(usize, PathBuf)> = indices
            .iter()
            .map(|&i| (i, self.entries[i].target_dir.clone()))
            .collect();

        self.phase = Phase::Cleaning;
        let total = targets.len().to_string();
        self.status_line = i18n::fill(t.cleaning, &[("total", &total)]);
        self.show_confirm = false;

        let tx = self.tx.clone();
        let ctx = ctx.clone();

        thread::spawn(move || {
            for (index, path) in targets {
                let result = clean::remove_target(&path);
                let _ = tx.send(WorkerMsg::CleanProgress { index, result });
                ctx.request_repaint();
            }
            let _ = tx.send(WorkerMsg::CleanDone);
            ctx.request_repaint();
        });
    }

    fn poll_worker(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::ScanDone { mut entries, warnings } => {
                    if self.sort_desc {
                        entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
                    } else {
                        entries.sort_by(|a, b| a.size_bytes.cmp(&b.size_bytes));
                    }
                    let n = entries.len();
                    let total: u64 = entries.iter().map(|e| e.size_bytes).sum();
                    self.entries = entries;
                    self.warnings = warnings;
                    self.phase = Phase::Ready;
                    let t = self.t();
                    let n_s = n.to_string();
                    let size = format_bytes(total);
                    self.status_line =
                        i18n::fill(t.scan_done, &[("n", &n_s), ("size", &size)]);
                }
                WorkerMsg::CleanProgress { index, result } => {
                    let err_text = if result.outcome.ok() {
                        None
                    } else {
                        Some(self.format_outcome(&result.outcome))
                    };
                    if let Some(entry) = self.entries.get_mut(index) {
                        if result.outcome.ok() {
                            entry.status = EntryStatus::Deleted;
                            entry.selected = false;
                            entry.size_bytes = 0;
                            entry.modified = None;
                            entry.error_detail = None;
                        } else {
                            entry.status = EntryStatus::Error;
                            entry.error_detail = err_text;
                        }
                    }
                    let remaining = self
                        .entries
                        .iter()
                        .filter(|e| e.selected && e.status == EntryStatus::Pending)
                        .count();
                    let finished = self
                        .entries
                        .iter()
                        .filter(|e| matches!(e.status, EntryStatus::Deleted | EntryStatus::Error))
                        .count();
                    let t = self.t();
                    let finished_s = finished.to_string();
                    let remaining_s = remaining.to_string();
                    self.status_line = i18n::fill(
                        t.cleaning_progress,
                        &[
                            ("finished", &finished_s),
                            ("remaining", &remaining_s),
                        ],
                    );
                }
                WorkerMsg::CleanDone => {
                    if self.phase == Phase::Cleaning {
                        let ok = self
                            .entries
                            .iter()
                            .filter(|e| e.status == EntryStatus::Deleted)
                            .count();
                        let err = self
                            .entries
                            .iter()
                            .filter(|e| e.status == EntryStatus::Error)
                            .count();
                        self.phase = Phase::Ready;
                        let t = self.t();
                        let ok_s = ok.to_string();
                        let err_s = err.to_string();
                        self.status_line =
                            i18n::fill(t.clean_done, &[("ok", &ok_s), ("err", &err_s)]);
                    }
                }
            }
        }
    }

    fn ui_language_bar(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        ui.horizontal(|ui| {
            ui.label(t.language);
            ui.spacing_mut().item_spacing.x = 4.0;
            for lang in [Language::Zh, Language::En] {
                let selected = self.lang == lang;
                if ui
                    .selectable_label(selected, lang.label())
                    .on_hover_text(lang.label())
                    .clicked()
                {
                    self.set_language(lang);
                }
            }
        });
    }

    fn ui_toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = self.t();
        ui.horizontal(|ui| {
            ui.label(t.scan_path);
            ui.add(
                egui::TextEdit::singleline(&mut self.scan_root)
                    .desired_width(360.0)
                    .hint_text(t.scan_path_hint),
            );

            if ui
                .add_enabled(!self.busy(), egui::Button::new(t.browse))
                .clicked()
            {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_title(t.browse_dialog_title)
                    .pick_folder()
                {
                    self.scan_root = folder.display().to_string();
                    self.persist_prefs();
                }
            }

            if ui
                .add_enabled(!self.busy(), egui::Button::new(t.scan))
                .clicked()
            {
                self.start_scan(ctx);
            }
        });

        ui.horizontal(|ui| {
            ui.label(t.max_depth);
            ui.add(
                egui::DragValue::new(&mut self.max_depth)
                    .range(1..=64)
                    .speed(0.5),
            );
            ui.label(t.max_depth_hint).on_hover_text(t.max_depth_hover);
            ui.separator();
            ui.label(t.rule_hint);
        });
    }

    fn ui_list_actions(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.busy(), egui::Button::new(t.select_all_pending))
                .clicked()
            {
                for e in &mut self.entries {
                    if e.status == EntryStatus::Pending {
                        e.selected = true;
                    }
                }
            }
            if ui
                .add_enabled(!self.busy(), egui::Button::new(t.select_none))
                .clicked()
            {
                for e in &mut self.entries {
                    e.selected = false;
                }
            }
            let sort_label = if self.sort_desc {
                t.sort_size_desc
            } else {
                t.sort_size_asc
            };
            if ui
                .add_enabled(!self.busy(), egui::Button::new(sort_label))
                .clicked()
            {
                self.sort_desc = !self.sort_desc;
                self.sort_entries();
            }
        });
    }

    fn ui_table(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let available = ui.available_height() - 72.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(available.max(120.0))
            .show(ui, |ui| {
                egui::Grid::new("target_table")
                    .num_columns(6)
                    .striped(true)
                    .min_col_width(40.0)
                    .show(ui, |ui| {
                        ui.strong("");
                        ui.strong(t.col_project);
                        ui.strong(t.col_target);
                        ui.strong(t.col_size);
                        ui.strong(t.col_modified);
                        ui.strong(t.col_status);
                        ui.end_row();

                        let busy = self.busy();
                        // 先收集展示用文案，避免与 entries 可变借用冲突
                        let status_texts: Vec<String> = self
                            .entries
                            .iter()
                            .map(|e| self.entry_status_text(e))
                            .collect();

                        for (idx, entry) in self.entries.iter_mut().enumerate() {
                            let can_select = entry.status == EntryStatus::Pending && !busy;
                            ui.add_enabled(can_select, egui::Checkbox::new(&mut entry.selected, ""));

                            ui.label(entry.project_dir.display().to_string())
                                .on_hover_text(entry.project_dir.display().to_string());
                            ui.label(entry.target_dir.display().to_string())
                                .on_hover_text(entry.target_dir.display().to_string());

                            let size_text = if entry.status == EntryStatus::Deleted {
                                "—".to_string()
                            } else {
                                format_bytes(entry.size_bytes)
                            };
                            ui.label(size_text);

                            let mtime_text = if entry.status == EntryStatus::Deleted {
                                "—".to_string()
                            } else {
                                format_system_time(entry.modified)
                            };
                            ui.label(mtime_text).on_hover_text(t.modified_hover);

                            let text = &status_texts[idx];
                            let color = match entry.status {
                                EntryStatus::Pending => ui.visuals().text_color(),
                                EntryStatus::Deleted => egui::Color32::from_rgb(80, 180, 80),
                                EntryStatus::Error => egui::Color32::from_rgb(220, 80, 80),
                            };
                            ui.colored_label(color, text).on_hover_text(text);
                            ui.end_row();
                        }
                    });
            });
    }

    fn ui_footer(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let (sel_n, sel_size) = self.selected_count_and_size();
        let total_n = self.entries.len();
        let total_size = self.total_size();

        let total_n_s = total_n.to_string();
        let sel_n_s = sel_n.to_string();
        let total_size_s = format_bytes(total_size);
        let sel_size_s = format_bytes(sel_size);
        let summary = i18n::fill(
            t.summary,
            &[
                ("total_n", &total_n_s),
                ("total_size", &total_size_s),
                ("sel_n", &sel_n_s),
                ("sel_size", &sel_size_s),
            ],
        );

        ui.horizontal(|ui| {
            ui.label(summary);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let can_clean = !self.busy() && sel_n > 0;
                if ui
                    .add_enabled(can_clean, egui::Button::new(t.clean_selected))
                    .on_hover_text(t.clean_selected_hover)
                    .clicked()
                {
                    self.show_confirm = true;
                }
            });
        });

        ui.label(&self.status_line);

        if !self.warnings.is_empty() {
            let n = self.warnings.len().to_string();
            ui.colored_label(
                egui::Color32::from_rgb(200, 160, 40),
                i18n::fill(t.warnings, &[("n", &n)]),
            );
        }
    }

    fn ui_confirm_modal(&mut self, ctx: &egui::Context) {
        if !self.show_confirm {
            return;
        }
        let t = self.t();
        let (sel_n, sel_size) = self.selected_count_and_size();
        let sel_n_s = sel_n.to_string();
        let size_s = format_bytes(sel_size);
        let body = match self.lang {
            Language::Zh => format!("将永久删除 {sel_n_s} 个 target 目录，约 {size_s}。"),
            Language::En => {
                format!("Permanently delete {sel_n_s} target director(y/ies), about {size_s}.")
            }
        };

        egui::Window::new(t.confirm_title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(body);
                ui.label(t.confirm_irreversible);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t.cancel).clicked() {
                        self.show_confirm = false;
                    }
                    if ui
                        .add(
                            egui::Button::new(t.confirm_delete)
                                .fill(egui::Color32::from_rgb(180, 60, 60)),
                        )
                        .clicked()
                    {
                        self.start_clean(ctx);
                    }
                });
            });
    }
}

impl eframe::App for TargetCleanerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();

        if self.auto_scan_pending && self.phase == Phase::Idle {
            self.auto_scan_pending = false;
            self.start_scan(ctx);
        }

        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        let t = self.t();

        egui::TopBottomPanel::top("lang_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(t.app_title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.ui_language_bar(ui);
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(t.subtitle);
            ui.separator();

            self.ui_toolbar(ui, ctx);
            ui.add_space(4.0);
            self.ui_list_actions(ui);
            ui.separator();

            if self.entries.is_empty() && self.phase != Phase::Scanning {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(t.empty_hint);
                });
            } else if self.phase == Phase::Scanning {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.spinner();
                    ui.label(t.scanning_hint);
                });
            } else {
                self.ui_table(ui);
            }

            ui.separator();
            self.ui_footer(ui);
        });

        self.ui_confirm_modal(ctx);
    }
}
