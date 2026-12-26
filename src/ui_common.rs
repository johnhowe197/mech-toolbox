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
                card_fill: Color32::from_rgb(27, 33, 45),
                card_stroke: Stroke::new(1.0_f32, Color32::from_rgb(48, 59, 78)),
                muted: Color32::from_rgb(148, 163, 184),
            }
        } else {
            Self {
                dark: false,
                accent,
                card_fill: Color32::WHITE,
                card_stroke: Stroke::new(1.0_f32, Color32::from_rgb(214, 223, 235)),
                muted: Color32::from_rgb(100, 114, 134),
            }
        }
    }
}

/// 左侧参数面板背景框架（无四周边框黑线，仅保留柔和浅底区分层级）
pub fn sidebar_frame(dark: bool) -> egui::Frame {
    let fill = if dark {
        Color32::from_rgb(22, 27, 38)
    } else {
        Color32::from_rgb(245, 248, 252)
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::NONE)
        .inner_margin(egui::Margin::symmetric(10, 8))
}

/// 一次性加载系统中文字体（比例字体用雅黑/黑体；等宽字体优先 Consolas + 中文回退，确保报告与表格列对齐）
pub fn install_chinese_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // 等宽拉丁/数字/符号字体：Consolas 单字宽 1126/2048 ≈ 0.5498em，汉字宽 1.0em；
    // 按 1024/1126 ≈ 0.9094 缩放后，2 个英文/数字字符宽度严格等于 1 个汉字宽度，列对齐零偏移
    if let Ok(mono_bytes) = std::fs::read(r"C:\Windows\Fonts\consola.ttf") {
        let mut mono = FontData::from_owned(mono_bytes);
        mono.tweak.scale = 1024.0_f32 / 1126.0_f32;
        fonts
            .font_data
            .insert("mono_latin".to_owned(), mono.into());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "mono_latin".to_owned());
    }

    // 中文字体：比例族放首位，等宽族放末尾作汉字回退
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
                .push("cjk".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

/// 应用统一明暗主题（「精密机械 CAD 工作台」工业级配色与控件间距）
pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let r5 = CornerRadius::same(5);
    if dark {
        visuals.panel_fill = Color32::from_rgb(17, 22, 31);
        visuals.window_fill = Color32::from_rgb(24, 30, 42);
        visuals.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(52, 64, 86));
        visuals.faint_bg_color = Color32::from_rgb(32, 40, 55);
        visuals.extreme_bg_color = Color32::from_rgb(19, 25, 36);
        visuals.code_bg_color = Color32::from_rgb(20, 26, 38);

        visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(27, 33, 45);
        visuals.widgets.noninteractive.bg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(46, 57, 76));
        visuals.widgets.noninteractive.fg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(226, 234, 245));

        visuals.widgets.inactive.bg_fill = Color32::from_rgb(34, 42, 57);
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(34, 42, 57);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(56, 68, 90));
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(216, 225, 238));
        visuals.widgets.inactive.corner_radius = r5;

        visuals.widgets.hovered.bg_fill = Color32::from_rgb(44, 56, 77);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(44, 56, 77);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, Color32::from_rgb(96, 165, 250));
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.hovered.corner_radius = r5;

        visuals.widgets.active.bg_fill = Color32::from_rgb(30, 58, 108);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(30, 58, 108);
        visuals.widgets.active.bg_stroke = Stroke::new(1.4_f32, Color32::from_rgb(96, 165, 250));
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.active.corner_radius = r5;

        visuals.widgets.open.bg_fill = Color32::from_rgb(36, 46, 65);
        visuals.widgets.open.weak_bg_fill = Color32::from_rgb(36, 46, 65);
        visuals.widgets.open.bg_stroke = Stroke::new(1.2_f32, Color32::from_rgb(96, 165, 250));
        visuals.widgets.open.corner_radius = r5;

        visuals.selection.bg_fill = Color32::from_rgb(30, 64, 128);
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(147, 197, 253));
    } else {
        visuals.panel_fill = Color32::from_rgb(236, 241, 247);
        visuals.window_fill = Color32::WHITE;
        visuals.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(203, 214, 229));
        visuals.faint_bg_color = Color32::from_rgb(245, 248, 252);
        visuals.extreme_bg_color = Color32::from_rgb(243, 246, 250);
        visuals.code_bg_color = Color32::from_rgb(244, 247, 251);

        visuals.widgets.noninteractive.bg_fill = Color32::WHITE;
        visuals.widgets.noninteractive.bg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(218, 226, 237));
        visuals.widgets.noninteractive.fg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(30, 41, 59));

        visuals.widgets.inactive.bg_fill = Color32::from_rgb(243, 246, 250);
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(241, 245, 250);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225));
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(30, 41, 59));
        visuals.widgets.inactive.corner_radius = r5;

        visuals.widgets.hovered.bg_fill = Color32::from_rgb(232, 240, 252);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(232, 240, 252);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, Color32::from_rgb(59, 130, 246));
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(15, 23, 42));
        visuals.widgets.hovered.corner_radius = r5;

        visuals.widgets.active.bg_fill = Color32::from_rgb(219, 234, 254);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(219, 234, 254);
        visuals.widgets.active.bg_stroke = Stroke::new(1.4_f32, Color32::from_rgb(37, 99, 235));
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(15, 23, 42));
        visuals.widgets.active.corner_radius = r5;

        visuals.widgets.open.bg_fill = Color32::WHITE;
        visuals.widgets.open.weak_bg_fill = Color32::WHITE;
        visuals.widgets.open.bg_stroke = Stroke::new(1.2_f32, Color32::from_rgb(37, 99, 235));
        visuals.widgets.open.corner_radius = r5;

        visuals.selection.bg_fill = Color32::from_rgb(219, 234, 254);
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(29, 78, 216));
    }
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.menu_corner_radius = CornerRadius::same(6);
    visuals.slider_trailing_fill = true;
    ctx.set_visuals(visuals);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 4.5);
        s.spacing.interact_size.y = 24.0;
        s.spacing.window_margin = egui::Margin::same(12);
        s.spacing.combo_height = 280.0;
    });
}

/// 在顶栏绘制精密矢量 8 齿直齿轮标志（无外部图片依赖，高分屏绝对清晰）
pub fn draw_brand_gear_icon(ui: &mut egui::Ui, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    let c = rect.center();
    let r_out = size * 0.46;
    let r_root = size * 0.34;
    let r_bore = size * 0.16;
    let teeth = 8usize;
    let step = std::f32::consts::TAU / teeth as f32;
    let mut pts = Vec::with_capacity(teeth * 4 + 1);
    for i in 0..teeth {
        let a0 = i as f32 * step;
        for (ang, r) in [
            (a0, r_root),
            (a0 + step * 0.16, r_out),
            (a0 + step * 0.46, r_out),
            (a0 + step * 0.62, r_root),
        ] {
            pts.push(egui::pos2(c.x + ang.cos() * r, c.y + ang.sin() * r));
        }
    }
    if let Some(&first) = pts.first() {
        pts.push(first);
    }
    painter.add(egui::Shape::line(pts, Stroke::new(1.6_f32, color)));
    painter.circle_stroke(c, r_bore, Stroke::new(1.5_f32, color));
}

/// 绘制主题切换用的矢量太阳/月亮小图标（不依赖系统 Unicode 符号，永不出现缺字方框）
pub fn draw_theme_toggle_button(ui: &mut egui::Ui, dark_mode: bool) -> egui::Response {
    let label = if dark_mode { "浅色模式" } else { "深色模式" };
    let fg = Color32::from_rgb(226, 232, 240);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), egui::FontId::proportional(11.5), fg);
    let sz = egui::vec2(14.0 + 6.0 + galley.size().x + 18.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(sz, egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    let bg = if resp.hovered() {
        Color32::from_rgb(45, 61, 88)
    } else {
        Color32::from_rgb(33, 45, 66)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0_f32, Color32::from_rgb(58, 76, 106)),
        egui::StrokeKind::Inside,
    );

    let ic = egui::pos2(rect.left() + 14.0, rect.center().y);
    if dark_mode {
        // 太阳图标
        let sun = Color32::from_rgb(251, 191, 36);
        painter.circle_filled(ic, 3.2, sun);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            painter.line_segment(
                [
                    egui::pos2(ic.x + a.cos() * 4.8, ic.y + a.sin() * 4.8),
                    egui::pos2(ic.x + a.cos() * 6.5, ic.y + a.sin() * 6.5),
                ],
                Stroke::new(1.2_f32, sun),
            );
        }
    } else {
        // 新月图标（用背景色偏心圆切出月牙）
        let moon = Color32::from_rgb(147, 197, 253);
        painter.circle_filled(ic, 5.2, moon);
        painter.circle_filled(egui::pos2(ic.x + 2.4, ic.y - 1.4), 4.4, bg);
    }

    painter.galley(
        egui::pos2(rect.left() + 25.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    resp
}

/// 顶部深色机加工导航栏的模块切换胶囊按钮（高对比度标准副标 + 底部主题色指示条）
pub fn nav_module_button(
    ui: &mut egui::Ui,
    selected: bool,
    title: &str,
    std_tag: &str,
    accent: Color32,
) -> egui::Response {
    let pad_x = 12.0_f32;
    let height = 34.0_f32;
    let title_galley = ui.painter().layout_no_wrap(
        title.to_owned(),
        egui::FontId::proportional(13.0),
        if selected { Color32::WHITE } else { Color32::from_rgb(203, 213, 225) },
    );
    let tag_fg = if selected {
        Color32::from_rgb(226, 238, 255)
    } else {
        Color32::from_rgb(148, 163, 184)
    };
    let tag_galley = ui.painter().layout_no_wrap(
        std_tag.to_owned(),
        egui::FontId::proportional(10.5),
        tag_fg,
    );
    let w = pad_x * 2.0 + title_galley.size().x + 7.0 + tag_galley.size().x + if selected { 8.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, height), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    let bg = if selected {
        Color32::from_rgb(35, 50, 76)
    } else if resp.hovered() {
        Color32::from_rgb(28, 40, 60)
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    if bg != Color32::TRANSPARENT {
        painter.rect_filled(rect, CornerRadius::same(6), bg);
    }
    if selected {
        let bar = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 10.0, rect.bottom() - 2.6),
            egui::pos2(rect.right() - 10.0, rect.bottom() - 0.3),
        );
        painter.rect_filled(bar, CornerRadius::same(2), accent);
    }

    let x_title = rect.left() + pad_x;
    let y_title = rect.center().y - title_galley.size().y * 0.5;
    let title_w = title_galley.size().x;
    painter.galley(egui::pos2(x_title, y_title), title_galley, Color32::WHITE);

    if selected {
        let tag_rect = egui::Rect::from_min_size(
            egui::pos2(x_title + title_w + 6.0, rect.center().y - (tag_galley.size().y + 3.0) * 0.5),
            egui::vec2(tag_galley.size().x + 8.0, tag_galley.size().y + 3.0),
        );
        painter.rect_filled(
            tag_rect,
            CornerRadius::same(3),
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 58),
        );
        painter.galley(
            egui::pos2(tag_rect.left() + 4.0, tag_rect.center().y - tag_galley.size().y * 0.5),
            tag_galley,
            tag_fg,
        );
    } else {
        painter.galley(
            egui::pos2(x_title + title_w + 6.0, rect.center().y - tag_galley.size().y * 0.5 + 0.5),
            tag_galley,
            tag_fg,
        );
    }
    resp
}

/// 子模块主内容区统一的分段页签按钮（替代默认 egui 亮蓝方块）
pub fn sub_tab_button(
    ui: &mut egui::Ui,
    selected: bool,
    label: &str,
    accent: Color32,
    dark: bool,
) -> egui::Response {
    let fg = if selected {
        accent
    } else if dark {
        Color32::from_rgb(176, 189, 208)
    } else {
        Color32::from_rgb(71, 85, 105)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), egui::FontId::proportional(13.0), fg);
    let sz = egui::vec2(galley.size().x + 22.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(sz, egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    let painter = ui.painter();
    if selected {
        let fill = if dark {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 34)
        } else {
            Color32::WHITE
        };
        let stroke = if dark {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 110)
        } else {
            Color32::from_rgb(203, 214, 229)
        };
        painter.rect_filled(rect, CornerRadius::same(6), fill);
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, stroke), egui::StrokeKind::Inside);
        let underline = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 8.0, rect.bottom() - 2.6),
            egui::pos2(rect.right() - 8.0, rect.bottom() - 0.4),
        );
        painter.rect_filled(underline, CornerRadius::same(2), accent);
    } else if resp.hovered() {
        let hover = if dark {
            Color32::from_rgb(34, 42, 57)
        } else {
            Color32::from_rgb(226, 233, 243)
        };
        painter.rect_filled(rect, CornerRadius::same(6), hover);
    }
    painter.galley(
        egui::pos2(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5 - 0.5),
        galley,
        fg,
    );
    resp
}

/// 二级工具条清爽操作按钮（支持常规灰底与强调蓝底两种风格）
pub fn toolbar_action_button(
    ui: &mut egui::Ui,
    label: &str,
    emphasized: bool,
    dark: bool,
) -> egui::Response {
    let (fill, stroke, fg) = if emphasized {
        if dark {
            (
                Color32::from_rgb(30, 58, 108),
                Color32::from_rgb(59, 130, 246),
                Color32::from_rgb(191, 219, 254),
            )
        } else {
            (
                Color32::from_rgb(239, 246, 255),
                Color32::from_rgb(147, 197, 253),
                Color32::from_rgb(29, 78, 216),
            )
        }
    } else if dark {
        (
            Color32::from_rgb(33, 41, 56),
            Color32::from_rgb(54, 66, 88),
            Color32::from_rgb(216, 225, 238),
        )
    } else {
        (
            Color32::from_rgb(245, 248, 252),
            Color32::from_rgb(206, 216, 229),
            Color32::from_rgb(30, 41, 59),
        )
    };
    let btn = egui::Button::new(RichText::new(label).size(12.0).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(CornerRadius::same(5));
    ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// 统一卡片容器（白底精密卡片 + 左侧主题色条 + 细分割线标题栏）
pub fn section_box_raw(
    ui: &mut egui::Ui,
    dark: bool,
    accent: Color32,
    fill: Color32,
    stroke: Stroke,
    title: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    let title_col = if dark {
        Color32::from_rgb(236, 242, 250)
    } else {
        Color32::from_rgb(15, 23, 42)
    };
    let div_col = if dark {
        Color32::from_rgb(44, 54, 72)
    } else {
        Color32::from_rgb(228, 235, 244)
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(3.5, 14.0), egui::Sense::hover());
                ui.painter().rect_filled(bar_rect, CornerRadius::same(2), accent);
                ui.label(RichText::new(title).strong().size(13.5).color(title_col));
            });
            ui.add_space(4.0);
            let (line_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().line_segment(
                [line_rect.left_center(), line_rect.right_center()],
                Stroke::new(1.0_f32, div_col),
            );
            ui.add_space(6.0);
            body(ui);
        });
    ui.add_space(8.0);
}

/// 统一卡片容器（Palette 便捷重载）
pub fn section_box(ui: &mut egui::Ui, p: Palette, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    section_box_raw(ui, p.dark, p.accent, p.card_fill, p.card_stroke, title, body);
}

/// 自适应等宽 KPI 卡片网格（顶部精密主题色条 + 等宽数值排版）
pub fn kpi_row(ui: &mut egui::Ui, p: Palette, cards: &[(&str, String, String)]) {
    if cards.is_empty() {
        return;
    }
    let gap = 8.0_f32;
    let avail = ui.available_width().max(240.0);
    let min_card_w = 152.0_f32;
    let max_cols = ((avail + gap) / (min_card_w + gap)).floor() as usize;
    let cols = max_cols.max(1).min(cards.len());
    let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(124.0);
    let inner_w = (card_w - 22.0).max(96.0);

    for chunk in cards.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (title, value, sub) in chunk {
                let resp = egui::Frame::new()
                    .fill(p.card_fill)
                    .stroke(p.card_stroke)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin {
                        left: 11,
                        right: 11,
                        top: 10,
                        bottom: 9,
                    })
                    .show(ui, |ui| {
                        ui.set_width(inner_w);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.label(RichText::new(*title).size(11.0).color(p.muted));
                            ui.label(RichText::new(value).size(18.0).strong().color(p.accent));
                            ui.label(RichText::new(sub).size(11.0).color(p.muted));
                        });
                    });
                // 卡片顶部精密主题色细条
                let r = resp.response.rect;
                let top_bar = egui::Rect::from_min_max(
                    egui::pos2(r.left() + 8.0, r.top() + 0.5),
                    egui::pos2(r.right() - 8.0, r.top() + 3.0),
                );
                ui.painter().rect_filled(top_bar, CornerRadius::same(2), p.accent);
            }
        });
        ui.add_space(gap);
    }
}

/// 状态徽章
pub fn status_badge(ui: &mut egui::Ui, label: &str, ok: bool, ok_text: &str, bad_text: &str) {
    let (bg, stroke, fg, status) = if ok {
        (
            Color32::from_rgb(228, 248, 238),
            Color32::from_rgb(134, 218, 178),
            Color32::from_rgb(15, 118, 72),
            ok_text,
        )
    } else {
        (
            Color32::from_rgb(254, 232, 232),
            Color32::from_rgb(245, 168, 168),
            Color32::from_rgb(185, 28, 28),
            bad_text,
        )
    };
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(format!("{label}: {status}")).size(12.0).strong().color(fg));
        });
}

/// 必填/必核对输入控件的精密钴蓝高亮配色（白底清晰蓝框，与灰底默认项自然区分，告别刺眼淡黄）
fn required_palette(dark: bool) -> (Color32, Color32, Color32, Stroke, Stroke, Stroke, Color32) {
    if dark {
        (
            Color32::from_rgb(22, 34, 54),
            Color32::from_rgb(28, 44, 70),
            Color32::from_rgb(33, 54, 88),
            Stroke::new(1.25_f32, Color32::from_rgb(74, 144, 245)),
            Stroke::new(1.5_f32, Color32::from_rgb(112, 173, 255)),
            Stroke::new(1.6_f32, Color32::from_rgb(147, 197, 253)),
            Color32::from_rgb(96, 165, 250),
        )
    } else {
        (
            Color32::WHITE,
            Color32::from_rgb(240, 247, 255),
            Color32::from_rgb(227, 240, 255),
            Stroke::new(1.25_f32, Color32::from_rgb(47, 116, 218)),
            Stroke::new(1.5_f32, Color32::from_rgb(29, 78, 216)),
            Stroke::new(1.6_f32, Color32::from_rgb(30, 64, 175)),
            Color32::from_rgb(37, 99, 235),
        )
    }
}

/// 必填项输入控件高亮作用域（纯白输入底 + 精密钴蓝边框，滑块轨道使用柔和蓝灰而非黄色）
pub fn required_scope<R>(
    ui: &mut egui::Ui,
    dark: bool,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let (idle_fill, hover_fill, active_fill, idle_stroke, hover_stroke, active_stroke, _) =
        required_palette(dark);
    let rail_fill = if dark {
        Color32::from_rgb(29, 46, 74)
    } else {
        Color32::from_rgb(224, 236, 252)
    };
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.extreme_bg_color = rail_fill;
        v.widgets.inactive.bg_fill = idle_fill;
        v.widgets.inactive.weak_bg_fill = idle_fill;
        v.widgets.inactive.bg_stroke = idle_stroke;
        v.widgets.hovered.bg_fill = hover_fill;
        v.widgets.hovered.weak_bg_fill = hover_fill;
        v.widgets.hovered.bg_stroke = hover_stroke;
        v.widgets.active.bg_fill = active_fill;
        v.widgets.active.weak_bg_fill = active_fill;
        v.widgets.active.bg_stroke = active_stroke;
        v.widgets.open.bg_fill = hover_fill;
        v.widgets.open.weak_bg_fill = hover_fill;
        v.widgets.open.bg_stroke = hover_stroke;
        add_contents(ui)
    })
    .inner
}

/// 必填项字段标签（前置原生绘制精密小蓝点 + 高对比墨色文字，不依赖特殊符号字形）
pub fn req_label(ui: &mut egui::Ui, text: &str, dark: bool) {
    let (_, _, _, _, _, _, accent_col) = required_palette(dark);
    let text_col = if dark {
        Color32::from_rgb(238, 244, 252)
    } else {
        Color32::from_rgb(15, 23, 42)
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (dot_rect, _) = ui.allocate_exact_size(egui::vec2(6.0, 14.0), egui::Sense::hover());
        ui.painter().circle_filled(dot_rect.center(), 2.5, accent_col);
        ui.label(RichText::new(text).color(text_col));
    });
}

/// 左侧输入区顶部的“必填 vs 默认”微型实物色块图例（清爽无冗余外框）
pub fn required_legend(ui: &mut egui::Ui, dark: bool) {
    let (req_fill, _, _, req_stroke, _, _, _) = required_palette(dark);
    let (def_fill, def_stroke) = if dark {
        (Color32::from_rgb(34, 42, 57), Stroke::new(1.0_f32, Color32::from_rgb(56, 68, 90)))
    } else {
        (Color32::from_rgb(243, 246, 250), Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
    };
    let muted = if dark {
        Color32::from_rgb(148, 163, 184)
    } else {
        Color32::from_rgb(100, 114, 134)
    };
    let ink = if dark {
        Color32::from_rgb(226, 234, 245)
    } else {
        Color32::from_rgb(30, 41, 59)
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (r1, _) = ui.allocate_exact_size(egui::vec2(15.0, 11.0), egui::Sense::hover());
        ui.painter().rect_filled(r1, CornerRadius::same(3), req_fill);
        ui.painter().rect_stroke(r1, CornerRadius::same(3), req_stroke, egui::StrokeKind::Inside);
        ui.label(RichText::new("必填/必核对").size(11.0).color(ink));

        ui.add_space(6.0);
        let (r2, _) = ui.allocate_exact_size(egui::vec2(15.0, 11.0), egui::Sense::hover());
        ui.painter().rect_filled(r2, CornerRadius::same(3), def_fill);
        ui.painter().rect_stroke(r2, CornerRadius::same(3), def_stroke, egui::StrokeKind::Inside);
        ui.label(RichText::new("默认可不改").size(11.0).color(muted));
    });
    ui.add_space(5.0);
}

/// 系统另存为对话框
pub fn pick_save_path(default_name: &str, ext: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_file_name(default_name)
        .add_filter(ext.to_uppercase(), &[ext])
        .save_file()
}

// ==================== 内外花键公差带与配合间隙矢量分析图 ====================

/// 花键内外配对公差带与配合间隙绘图数据（GB/T 3478 与 DIN 5480 共享）
#[derive(Debug, Clone)]
pub struct SplineFitDiagramData {
    pub nominal: f64,
    pub e_vmin: f64,
    pub e_min: f64,
    pub e_max: f64,
    pub s_min: f64,
    pub s_max: f64,
    pub s_vmax: f64,
    pub int_label: String,
    pub ext_label: String,
    pub act_name: String,
    pub eff_name: String,
}

fn nice_axis_step(span_div: f64) -> f64 {
    if !span_div.is_finite() || span_div <= 1e-9 {
        return 0.01;
    }
    let p = 10.0_f64.powf(span_div.log10().floor());
    let n = span_div / p;
    for c in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if c >= n - 1e-9 {
            return c * p;
        }
    }
    10.0 * p
}

fn fit_chip(ui: &mut egui::Ui, label: &str, value: &str, unit: &str, fill: Color32, stroke: Color32, val_col: Color32, label_col: Color32) {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new(label).size(12.0).color(label_col));
                ui.label(RichText::new(value).size(13.5).strong().monospace().color(val_col));
                if !unit.is_empty() {
                    ui.label(RichText::new(unit).size(11.5).color(label_col));
                }
            });
        });
}

/// 绘制「内外花键公差带与理论配合间隙」完整分析面板（徽章行 + 矢量公差带图 + 图例）
pub fn draw_spline_fit_analysis(ui: &mut egui::Ui, p: Palette, d: &SplineFitDiagramData) {
    let dark = p.dark;
    let gap_min = d.e_vmin - d.s_vmax;
    let gap_max = d.e_max - d.s_min;
    let gap_avg = 0.5 * (gap_min + gap_max);

    let (ok_fill, ok_stroke, ok_col) = if dark {
        (Color32::from_rgb(13, 46, 37), Color32::from_rgb(35, 110, 88), Color32::from_rgb(52, 211, 153))
    } else {
        (Color32::from_rgb(226, 247, 239), Color32::from_rgb(122, 212, 180), Color32::from_rgb(13, 148, 102))
    };
    let (warn_fill, warn_stroke, warn_col) = if dark {
        (Color32::from_rgb(48, 34, 13), Color32::from_rgb(107, 74, 28), Color32::from_rgb(251, 191, 36))
    } else {
        (Color32::from_rgb(255, 244, 224), Color32::from_rgb(245, 201, 138), Color32::from_rgb(194, 113, 10))
    };
    let (bad_fill, bad_stroke, bad_col) = if dark {
        (Color32::from_rgb(49, 20, 20), Color32::from_rgb(111, 42, 42), Color32::from_rgb(248, 113, 113))
    } else {
        (Color32::from_rgb(253, 234, 234), Color32::from_rgb(240, 180, 180), Color32::from_rgb(210, 60, 60))
    };
    let (neu_fill, neu_stroke, neu_col) = if dark {
        (Color32::from_rgb(34, 41, 52), Color32::from_rgb(66, 76, 92), Color32::from_rgb(226, 232, 240))
    } else {
        (Color32::from_rgb(244, 247, 252), Color32::from_rgb(214, 222, 234), Color32::from_rgb(15, 23, 42))
    };

    let (nat_text, nat_fill, nat_stroke, nat_col) = if gap_min >= -1e-7 && gap_max > 0.0 {
        ("间隙配合", ok_fill, ok_stroke, ok_col)
    } else if gap_max > 1e-7 {
        ("过渡配合", warn_fill, warn_stroke, warn_col)
    } else {
        ("过盈配合", bad_fill, bad_stroke, bad_col)
    };

    // 1. 顶部四个配合结论徽章
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
        let (f1, s1, c1) = if gap_min >= -1e-7 { (ok_fill, ok_stroke, ok_col) } else { (bad_fill, bad_stroke, bad_col) };
        let (f2, s2, c2) = if gap_max >= -1e-7 { (ok_fill, ok_stroke, ok_col) } else { (bad_fill, bad_stroke, bad_col) };
        fit_chip(ui, "最小理论间隙", &format!("{gap_min:+.3}"), "mm", f1, s1, c1, p.muted);
        fit_chip(ui, "最大理论间隙", &format!("{gap_max:+.3}"), "mm", f2, s2, c2, p.muted);
        fit_chip(ui, "配合性质", nat_text, "", nat_fill, nat_stroke, nat_col, p.muted);
        fit_chip(ui, "配合间隙均值", &format!("{gap_avg:+.3}"), "mm", neu_fill, neu_stroke, neu_col, p.muted);
    });
    ui.add_space(8.0);

    // 2. 矢量公差带对照图
    let avail_w = ui.available_width().max(420.0);
    let desired = egui::vec2(avail_w, 238.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let painter = ui.painter();

    let bg = if dark { Color32::from_rgb(20, 26, 36) } else { Color32::from_rgb(252, 253, 255) };
    painter.rect_filled(rect, CornerRadius::same(7), bg);
    painter.rect_stroke(rect, CornerRadius::same(7), p.card_stroke, egui::StrokeKind::Inside);

    let vals = [d.nominal, d.e_vmin, d.e_min, d.e_max, d.s_min, d.s_max, d.s_vmax];
    let mut lo = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let mut hi = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (hi - lo).max(0.01);
    let pad = span * 0.14 + 0.002;
    lo -= pad;
    hi += pad;

    let ml = 106.0_f32;
    let mr = 24.0_f32;
    let plot_l = rect.left() + ml;
    let plot_r = (rect.right() - mr).max(plot_l + 120.0);
    let plot_w = plot_r - plot_l;
    let map_x = |v: f64| -> f32 { plot_l + (((v - lo) / (hi - lo)) as f32) * plot_w };

    let axis_y = rect.bottom() - 28.0;
    let top_y = rect.top() + 24.0;
    let hub_y = rect.top() + 64.0;
    let bar_h = 26.0_f32;
    let shaft_y = hub_y + bar_h + 40.0;

    let grid_col = if dark { Color32::from_rgba_unmultiplied(100, 116, 139, 55) } else { Color32::from_rgb(226, 232, 240) };
    let axis_col = if dark { Color32::from_rgb(130, 145, 165) } else { Color32::from_rgb(148, 163, 184) };
    let hub_col = if dark { Color32::from_rgb(255, 171, 94) } else { Color32::from_rgb(207, 91, 10) };
    let hub_soft = if dark { Color32::from_rgb(66, 40, 18) } else { Color32::from_rgb(255, 241, 223) };
    let shaft_col = if dark { Color32::from_rgb(99, 161, 255) } else { Color32::from_rgb(31, 99, 214) };
    let shaft_soft = if dark { Color32::from_rgb(18, 42, 74) } else { Color32::from_rgb(231, 240, 255) };

    // 坐标刻度与网格
    let step = nice_axis_step((hi - lo) / 4.8);
    let mut tick = (lo / step).ceil() * step;
    while tick <= hi + 1e-9 {
        let x = map_x(tick);
        if x >= plot_l - 1.0 && x <= plot_r + 1.0 {
            painter.line_segment([egui::pos2(x, top_y), egui::pos2(x, axis_y)], Stroke::new(1.0_f32, grid_col));
            painter.line_segment([egui::pos2(x, axis_y), egui::pos2(x, axis_y + 4.0)], Stroke::new(1.1_f32, axis_col));
            painter.text(
                egui::pos2(x, axis_y + 6.0),
                egui::Align2::CENTER_TOP,
                format!("{tick:.3}"),
                egui::FontId::monospace(10.5),
                p.muted,
            );
        }
        tick += step;
    }
    painter.line_segment([egui::pos2(plot_l, axis_y), egui::pos2(plot_r, axis_y)], Stroke::new(1.2_f32, axis_col));

    // 公称基准虚线
    let x_nom = map_x(d.nominal);
    let mut dy = top_y;
    while dy < axis_y {
        let y2 = (dy + 5.0).min(axis_y);
        painter.line_segment([egui::pos2(x_nom, dy), egui::pos2(x_nom, y2)], Stroke::new(1.1_f32, axis_col));
        dy += 9.0;
    }
    painter.text(
        egui::pos2(x_nom, rect.top() + 5.0),
        egui::Align2::CENTER_TOP,
        format!("公称 e = s = {:.3}", d.nominal),
        egui::FontId::proportional(10.5),
        p.muted,
    );

    // 左侧标签
    painter.text(
        egui::pos2(plot_l - 10.0, hub_y + bar_h * 0.35),
        egui::Align2::RIGHT_CENTER,
        &d.int_label,
        egui::FontId::proportional(11.5),
        hub_col,
    );
    painter.text(
        egui::pos2(plot_l - 10.0, hub_y + bar_h * 0.85),
        egui::Align2::RIGHT_CENTER,
        "齿槽宽 e",
        egui::FontId::proportional(10.0),
        p.muted,
    );
    painter.text(
        egui::pos2(plot_l - 10.0, shaft_y + bar_h * 0.35),
        egui::Align2::RIGHT_CENTER,
        &d.ext_label,
        egui::FontId::proportional(11.5),
        shaft_col,
    );
    painter.text(
        egui::pos2(plot_l - 10.0, shaft_y + bar_h * 0.85),
        egui::Align2::RIGHT_CENTER,
        "齿厚 s",
        egui::FontId::proportional(10.0),
        p.muted,
    );

    // 辅助函数：绘制矩形内部斜纹阴影（表示实际公差带 Tact / T）
    let draw_hatch = |r: egui::Rect, col: Color32, dir: f32| {
        if r.width() < 2.0 {
            return;
        }
        let h_col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 110);
        let spacing = 7.0_f32;
        let h = r.height();
        let mut x0 = r.left() - h;
        while x0 < r.right() + h {
            let (p1, p2) = if dir > 0.0 {
                (egui::pos2(x0, r.bottom()), egui::pos2(x0 + h, r.top()))
            } else {
                (egui::pos2(x0, r.top()), egui::pos2(x0 + h, r.bottom()))
            };
            // 裁剪到矩形 r 内
            let dx = p2.x - p1.x;
            let dy_l = p2.y - p1.y;
            let mut t0 = 0.0_f32;
            let mut t1 = 1.0_f32;
            for &(p_val, q_val) in &[
                (-dx, p1.x - r.left()),
                (dx, r.right() - p1.x),
                (-dy_l, p1.y - r.top()),
                (dy_l, r.bottom() - p1.y),
            ] {
                if p_val.abs() < 1e-6 {
                    if q_val < 0.0 {
                        t0 = 2.0;
                    }
                } else {
                    let t = q_val / p_val;
                    if p_val < 0.0 {
                        t0 = t0.max(t);
                    } else {
                        t1 = t1.min(t);
                    }
                }
            }
            if t0 < t1 {
                let a = egui::pos2(p1.x + dx * t0, p1.y + dy_l * t0);
                let b = egui::pos2(p1.x + dx * t1, p1.y + dy_l * t1);
                painter.line_segment([a, b], Stroke::new(1.0_f32, h_col));
            }
            x0 += spacing;
        }
    };

    // 内花键公差带 [e_vmin, e_max]（浅色段 e_vmin..e_min = 作用公差；斜纹段 e_min..e_max = 实际公差）
    let hx0 = map_x(d.e_vmin);
    let hx1 = map_x(d.e_min);
    let hx2 = map_x(d.e_max);
    let hub_rect = egui::Rect::from_min_max(egui::pos2(hx0, hub_y), egui::pos2(hx2.max(hx0 + 2.0), hub_y + bar_h));
    let hub_act = egui::Rect::from_min_max(egui::pos2(hx1, hub_y), egui::pos2(hx2.max(hx1 + 1.0), hub_y + bar_h));
    painter.rect_filled(hub_rect, CornerRadius::same(4), hub_soft);
    draw_hatch(hub_act, hub_col, -1.0);
    painter.rect_stroke(hub_rect, CornerRadius::same(4), Stroke::new(1.3_f32, hub_col), egui::StrokeKind::Inside);
    painter.line_segment([egui::pos2(hx0, hub_y - 5.0), egui::pos2(hx0, hub_y + bar_h + 5.0)], Stroke::new(3.2_f32, hub_col));

    // 外花键公差带 [s_min, s_vmax]（斜纹段 s_min..s_max = 实际公差；浅色段 s_max..s_vmax = 作用公差）
    let sx0 = map_x(d.s_min);
    let sx1 = map_x(d.s_max);
    let sx2 = map_x(d.s_vmax);
    let shaft_rect = egui::Rect::from_min_max(egui::pos2(sx0, shaft_y), egui::pos2(sx2.max(sx0 + 2.0), shaft_y + bar_h));
    let shaft_act = egui::Rect::from_min_max(egui::pos2(sx0, shaft_y), egui::pos2(sx1.max(sx0 + 1.0), shaft_y + bar_h));
    painter.rect_filled(shaft_rect, CornerRadius::same(4), shaft_soft);
    draw_hatch(shaft_act, shaft_col, 1.0);
    painter.rect_stroke(shaft_rect, CornerRadius::same(4), Stroke::new(1.3_f32, shaft_col), egui::StrokeKind::Inside);
    painter.line_segment([egui::pos2(sx2, shaft_y - 5.0), egui::pos2(sx2, shaft_y + bar_h + 5.0)], Stroke::new(3.2_f32, shaft_col));

    // 数值标注（拉大名称与数值的纵向间距至 16px，避免下划线贴字）
    let draw_top_val = |x: f32, name: &str, v: f64, col: Color32, align: egui::Align2| {
        painter.text(egui::pos2(x, hub_y - 34.0), align, name, egui::FontId::proportional(10.0), p.muted);
        painter.text(egui::pos2(x, hub_y - 18.0), align, format!("{v:.3}"), egui::FontId::monospace(11.0), col);
    };
    let draw_bot_val = |x: f32, name: &str, v: f64, col: Color32, align: egui::Align2| {
        painter.text(egui::pos2(x, shaft_y + bar_h + 7.0), align, name, egui::FontId::proportional(10.0), p.muted);
        painter.text(egui::pos2(x, shaft_y + bar_h + 23.0), align, format!("{v:.3}"), egui::FontId::monospace(11.0), col);
    };
    draw_top_val(hx0 + 3.0, "e_vmin", d.e_vmin, hub_col, egui::Align2::LEFT_TOP);
    if (hx1 - hx0).abs() > 46.0 && (hx2 - hx1).abs() > 46.0 {
        draw_top_val(hx1, "e_min", d.e_min, hub_col, egui::Align2::CENTER_TOP);
    }
    draw_top_val(hx2 - 2.0, "e_max", d.e_max, hub_col, egui::Align2::RIGHT_TOP);

    draw_bot_val(sx0 + 2.0, "s_min", d.s_min, shaft_col, egui::Align2::LEFT_TOP);
    if (sx1 - sx0).abs() > 46.0 && (sx2 - sx1).abs() > 46.0 {
        draw_bot_val(sx1, "s_max", d.s_max, shaft_col, egui::Align2::CENTER_TOP);
    }
    draw_bot_val(sx2 - 3.0, "s_vmax", d.s_vmax, shaft_col, egui::Align2::RIGHT_TOP);

    // 最小间隙/过盈指示括号（位于两根公差带之间）
    let gy1 = hub_y + bar_h + 6.0;
    let gy2 = shaft_y - 6.0;
    let gmid = 0.5 * (gy1 + gy2);
    let gap_col = if gap_min >= -1e-7 { ok_col } else { bad_col };
    painter.line_segment([egui::pos2(sx2, gy1), egui::pos2(sx2, gy2)], Stroke::new(1.5_f32, gap_col));
    painter.line_segment([egui::pos2(hx0, gy1), egui::pos2(hx0, gy2)], Stroke::new(1.5_f32, gap_col));
    painter.line_segment([egui::pos2(sx2, gmid), egui::pos2(hx0, gmid)], Stroke::new(1.5_f32, gap_col));
    let gap_lbl = if gap_min >= -1e-7 {
        format!("最小间隙 {gap_min:+.3} mm")
    } else {
        format!("最小过盈 {gap_min:+.3} mm")
    };
    let galley = painter.layout_no_wrap(gap_lbl, egui::FontId::proportional(11.0), gap_col);
    let gw = galley.size().x;
    let gh = galley.size().y;
    let gap_span = (hx0 - sx2).abs();
    let x_left = sx2.min(hx0);
    let x_right = sx2.max(hx0);
    if gap_span >= gw + 18.0 {
        let cx = 0.5 * (x_left + x_right);
        let pill = egui::Rect::from_center_size(egui::pos2(cx, gmid), egui::vec2(gw + 10.0, gh + 4.0));
        painter.rect_filled(pill, CornerRadius::same(4), bg);
        painter.galley(egui::pos2(cx - gw * 0.5, gmid - gh * 0.5), galley, gap_col);
    } else if x_right + 10.0 + gw <= plot_r - 2.0 {
        painter.galley(egui::pos2(x_right + 10.0, gmid - gh * 0.5), galley, gap_col);
    } else {
        let lx = (x_left - 10.0 - gw).max(plot_l + 2.0);
        painter.galley(egui::pos2(lx, gmid - gh * 0.5), galley, gap_col);
    }

    // 3. 底部图例
    ui.add_space(5.0);
    ui.label(
        RichText::new(format!(
            "图例：斜纹段 = 实际公差带 {}（量棒/公法线实测范围）  |  浅色段 = 作用公差 {}  |  橙粗线 = 内花键作用极限 e_vmin  |  蓝粗线 = 外花键作用极限 s_vmax",
            d.act_name, d.eff_name
        ))
        .size(11.0)
        .color(p.muted),
    );
}

// ==================== 文本报告中英文等宽对齐工具 ====================

/// 计算字符在等宽字体（如 Consolas/记事本/VS Code）下的显示列宽：
/// 组合附加符号宽 0，中日韩汉字及全角标点宽 2，ASCII 与常用希腊/工程符号宽 1。
pub fn char_display_width(c: char) -> usize {
    let u = c as u32;
    // 组合附加符号（如上横线 U+0304）及变体选择符
    if (0x0300..=0x036F).contains(&u)
        || (0x1AB0..=0x1AFF).contains(&u)
        || (0x1DC0..=0x1DFF).contains(&u)
        || (0x20D0..=0x20FF).contains(&u)
        || (0xFE00..=0xFE0F).contains(&u)
        || (0xFE20..=0xFE2F).contains(&u)
    {
        return 0;
    }
    // 常见宽字符（CJK、全角标点、全角字母数字）
    if (0x1100..=0x115F).contains(&u)
        || (0x2E80..=0x303E).contains(&u)
        || (0x3041..=0x33FF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x4E00..=0x9FFF).contains(&u)
        || (0xA000..=0xA4CF).contains(&u)
        || (0xAC00..=0xD7A3).contains(&u)
        || (0xF900..=0xFAFF).contains(&u)
        || (0xFE10..=0xFE19).contains(&u)
        || (0xFE30..=0xFE6F).contains(&u)
        || (0xFF01..=0xFF60).contains(&u)
        || (0xFFE0..=0xFFE6).contains(&u)
        || u == 0x2014 // 中文破折号 —
    {
        2
    } else {
        1
    }
}

/// 计算字符串在等宽文本报告中的显示列宽
pub fn display_width(s: &str) -> usize {
    s.chars().map(char_display_width).sum()
}

/// 左对齐填充至指定显示列宽（右侧补空格）
pub fn pad_right_w(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_owned()
    } else {
        let mut out = String::with_capacity(s.len() + (width - w));
        out.push_str(s);
        for _ in 0..(width - w) {
            out.push(' ');
        }
        out
    }
}

/// 右对齐填充至指定显示列宽（左侧补空格）
pub fn pad_left_w(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_owned()
    } else {
        let mut out = String::with_capacity(s.len() + (width - w));
        for _ in 0..(width - w) {
            out.push(' ');
        }
        out.push_str(s);
        out
    }
}

/// 居中标题横幅
pub fn fmt_banner(title: &str, total_w: usize) -> String {
    let rule = "=".repeat(total_w);
    let tw = display_width(title);
    let left_pad = total_w.saturating_sub(tw) / 2;
    format!("{rule}\n{}{title}\n{rule}\n\n", " ".repeat(left_pad))
}

/// 表格横线分隔符（前导 2 空格）
pub fn fmt_divider(inner_w: usize) -> String {
    format!("  {}\n", "-".repeat(inner_w))
}

/// 对齐键值行："  {label:<label_w}  {value}\n"
pub fn fmt_kv(label: &str, label_w: usize, value: &str) -> String {
    format!("  {}  {value}\n", pad_right_w(label, label_w))
}

/// 对齐三列表格行（第 1 列左对齐，第 2/3 列右对齐）
pub fn fmt_row3(c1: &str, w1: usize, c2: &str, w2: usize, c3: &str, w3: usize) -> String {
    format!(
        "  {}  {}  {}\n",
        pad_right_w(c1, w1),
        pad_left_w(c2, w2),
        pad_left_w(c3, w3)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_width_and_padding_cjk_mixed() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("齿数 z"), 6); // 2*2 + 2
        assert_eq!(display_width("最小不根切变位 xmin"), 19); // 7*2 + 5
        assert_eq!(display_width("s\u{0304}c"), 2); // combining macron = 0

        let r1 = fmt_row3("齿数 z", 28, "20", 14, "47", 14);
        let r2 = fmt_row3("最小不根切变位 xmin", 28, "+0.0000", 14, "+0.0000", 14);
        let r3 = fmt_row3("分度圆法面齿厚 sn (mm)", 28, "4.7124", 14, "4.7124", 14);
        assert_eq!(display_width(r1.trim_end_matches('\n')), 2 + 28 + 2 + 14 + 2 + 14);
        assert_eq!(display_width(r2.trim_end_matches('\n')), 2 + 28 + 2 + 14 + 2 + 14);
        assert_eq!(display_width(r3.trim_end_matches('\n')), 2 + 28 + 2 + 14 + 2 + 14);

        let k1 = fmt_kv("法面模数 mn:", 24, "3.0000 mm");
        let k2 = fmt_kv("齿顶高变动系数 Δy:", 24, "+0.0000");
        // 两者 value 起始列宽完全相同（2 + 24 + 2 = 28）
        let p1 = k1.find("3.0000").unwrap();
        let p2 = k2.find("+0.0000").unwrap();
        assert_eq!(display_width(&k1[..p1]), 28);
        assert_eq!(display_width(&k2[..p2]), 28);
    }
}
