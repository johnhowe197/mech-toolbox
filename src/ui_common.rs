//! 公共 UI 组件与主题管理（供三个子模块共享，避免重复加载字体和样式不一致）。

use std::path::PathBuf;

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, RichText, Stroke};

/// 全局调色板
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub accent: Color32,
    pub card_fill: Color32,
    pub card_stroke: Stroke,
    pub muted: Color32,
}

impl Palette {
    pub fn new(dark: bool, accent: Color32) -> Self {
        if dark {
            Self {
                dark: true,
                accent,
                card_fill: Color32::from_rgb(38, 43, 52),
                card_stroke: Stroke::new(1.0_f32, Color32::from_rgb(66, 74, 88)),
                muted: Color32::from_rgb(165, 175, 190),
            }
        } else {
            Self {
                dark: false,
                accent,
                card_fill: Color32::from_rgb(248, 250, 253),
                card_stroke: Stroke::new(1.0_f32, Color32::from_rgb(212, 221, 232)),
                muted: Color32::from_rgb(94, 107, 124),
            }
        }
    }
}

/// 一次性加载系统中文字体
pub fn install_chinese_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates: &[&str] = &[
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".to_owned(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "cjk".to_owned());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "cjk".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

/// 应用统一明暗主题
pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    if !dark {
        visuals.panel_fill = Color32::from_rgb(242, 245, 249);
        visuals.window_fill = Color32::WHITE;
        visuals.extreme_bg_color = Color32::WHITE;
        visuals.widgets.inactive.bg_fill = Color32::WHITE;
        visuals.widgets.inactive.bg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(202, 212, 224));
    }
    visuals.selection.bg_fill = if dark {
        Color32::from_rgb(37, 99, 235)
    } else {
        Color32::from_rgb(28, 92, 166)
    };
    ctx.set_visuals(visuals);
}

/// 统一卡片容器
pub fn section_box(ui: &mut egui::Ui, p: Palette, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(p.card_fill)
        .stroke(p.card_stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).strong().size(13.5).color(p.accent));
            ui.add_space(4.0);
            body(ui);
        });
    ui.add_space(8.0);
}

/// 自适应等宽 KPI 卡片网格（卡片内部显式垂直排版，避免在水平容器里被拉长）
pub fn kpi_row(ui: &mut egui::Ui, p: Palette, cards: &[(&str, String, String)]) {
    if cards.is_empty() {
        return;
    }
    let gap = 8.0_f32;
    let avail = ui.available_width().max(240.0);
    let min_card_w = 148.0_f32;
    let max_cols = ((avail + gap) / (min_card_w + gap)).floor() as usize;
    let cols = max_cols.max(1).min(cards.len());
    let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(120.0);
    let inner_w = (card_w - 20.0).max(96.0);

    for chunk in cards.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (title, value, sub) in chunk {
                egui::Frame::new()
                    .fill(p.card_fill)
                    .stroke(p.card_stroke)
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(inner_w);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(RichText::new(*title).size(11.5).color(p.muted));
                            ui.label(RichText::new(value).size(17.5).strong().color(p.accent));
                            ui.label(RichText::new(sub).size(11.0).color(p.muted));
                        });
                    });
            }
        });
        ui.add_space(gap);
    }
}

/// 状态徽章
pub fn status_badge(ui: &mut egui::Ui, label: &str, ok: bool, ok_text: &str, bad_text: &str) {
    let (bg, fg, status) = if ok {
        (Color32::from_rgb(220, 252, 231), Color32::from_rgb(22, 101, 52), ok_text)
    } else {
        (Color32::from_rgb(254, 226, 226), Color32::from_rgb(153, 27, 27), bad_text)
    };
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(format!("{label}: {status}")).size(12.0).color(fg));
        });
}

/// 系统另存为对话框
pub fn pick_save_path(default_name: &str, ext: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_file_name(default_name)
        .add_filter(ext.to_uppercase(), &[ext])
        .save_file()
}
