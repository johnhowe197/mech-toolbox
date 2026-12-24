//! DIN 5480-1:2006-03 渐开线花键桌面 UI 模块。

use std::f32::consts::TAU;

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Rect, RichText, ScrollArea, Stroke, Vec2,
};

use crate::din5480::calc::{
    self, Din5480Input, Din5480Result, DinExtZone, DinIntZone, DinPartType, DinShiftMode,
    DIN_MODULES,
};
use crate::din5480::report;
use crate::din5480::tables::DinProcess;
use crate::span_pin::calc::STANDARD_PIN_DIAMETERS;
use crate::ui_common::{kpi_row, pick_save_path, section_box, Palette};

pub struct Din5480App {
    pub input: Din5480Input,
    custom_k_on: bool,
    custom_k_val: u32,
    custom_pin_on: bool,
    custom_pin_val: f64,
    status_msg: Option<(String, bool)>,
    pub last_result: Result<Din5480Result, String>,
}

impl Din5480App {
    pub fn new() -> Self {
        let mut app = Self {
            input: Din5480Input::default(),
            custom_k_on: false,
            custom_k_val: 6,
            custom_pin_on: true,
            custom_pin_val: 6.0,
            status_msg: None,
            last_result: Err("初始化中...".into()),
        };
        app.recalculate();
        app
    }

    pub fn recalculate(&mut self) {
        self.input.custom_k = if self.custom_k_on {
            Some(self.custom_k_val)
        } else {
            None
        };
        self.input.custom_pin_d = if self.custom_pin_on {
            Some(self.custom_pin_val)
        } else {
            None
        };
        self.last_result = calc::calculate(&self.input);
    }

    pub fn load_state(&mut self, input: Din5480Input) {
        self.custom_k_on = input.custom_k.is_some();
        if let Some(v) = input.custom_k {
            self.custom_k_val = v;
        }
        self.custom_pin_on = input.custom_pin_d.is_some();
        if let Some(v) = input.custom_pin_d {
            self.custom_pin_val = v;
        }
        self.input = input;
        self.recalculate();
    }

    pub fn summary_text(&self) -> String {
        match &self.last_result {
            Ok(res) => format!(
                "{} | da={:.2} df={:.2} | M={:.3}~{:.3}",
                res.designation, res.da, res.df, res.m_min, res.m_max
            ),
            Err(_) => format!(
                "{} m={:.2} z={}",
                self.input.part_type.prefix(),
                self.input.m,
                self.input.z
            ),
        }
    }

    pub fn status_text(&self) -> (String, bool) {
        if let Some(s) = &self.status_msg {
            return s.clone();
        }
        match &self.last_result {
            Ok(res) => (
                format!(
                    "{} | d={:.2} da={:.2} df={:.2} | TG={:.0} Tact={:.0} Teff={:.0} µm",
                    res.designation, res.d, res.da, res.df, res.tg_um, res.t_act_um, res.t_eff_um
                ),
                false,
            ),
            Err(e) => (format!("参数错误：{e}"), true),
        }
    }

    pub fn show_presets(&mut self, ui: &mut egui::Ui) {
        if ui.button("官方例: W 120×3×38×8f").clicked() {
            self.input = Din5480Input::default();
            self.custom_k_on = false;
            self.custom_pin_on = true;
            self.custom_pin_val = 6.0;
            self.recalculate();
        }
        if ui.button("官方例: N 120×3×38×9H").clicked() {
            self.input = Din5480Input {
                part_type: DinPartType::Internal,
                process: DinProcess::Broach,
                m: 3.0,
                z: 38,
                shift_mode: DinShiftMode::ByRefDiameter,
                d_ref: 120.0,
                tol_grade: 9,
                int_zone: DinIntZone::H,
                custom_pin_d: Some(5.25),
                ..Din5480Input::default()
            };
            self.custom_k_on = false;
            self.custom_pin_on = true;
            self.custom_pin_val = 5.25;
            self.recalculate();
        }
        if ui.button("原报告对照: W 27×1.25×20").clicked() {
            self.input = Din5480Input {
                part_type: DinPartType::External,
                process: DinProcess::Broach,
                m: 1.25,
                z: 20,
                shift_mode: DinShiftMode::ByShiftCoeff,
                x_input: 0.15008,
                tol_grade: 9,
                ext_zone: DinExtZone::F,
                custom_k: Some(4),
                custom_pin_d: Some(3.0),
                ..Din5480Input::default()
            };
            self.custom_k_on = true;
            self.custom_k_val = 4;
            self.custom_pin_on = true;
            self.custom_pin_val = 3.0;
            self.recalculate();
        }
    }

    pub fn show_body(&mut self, ctx: &egui::Context, dark: bool) {
        let accent = if dark {
            Color32::from_rgb(251, 146, 60)
        } else {
            Color32::from_rgb(194, 65, 12)
        };
        let p = Palette::new(dark, accent);
        let mut changed = false;

        egui::SidePanel::left("din5480_inputs")
            .resizable(true)
            .default_width(345.0)
            .width_range(295.0..=440.0)
            .show(ctx, |ui| {
                ui.push_id("din_left_scroll", |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        changed |= self.draw_inputs(ui, p);
                    });
                });
            });

        if changed {
            self.recalculate();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.push_id("din_center_scroll", |ui| {
                ScrollArea::vertical().show(ui, |ui| match &self.last_result {
                    Ok(res) => {
                        let res = res.clone();
                        self.draw_results(ui, p, dark, &res);
                    }
                    Err(err) => {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(254, 242, 242))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(248, 113, 113)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(16.0)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("无法完成 DIN 5480 计算")
                                        .strong()
                                        .color(Color32::from_rgb(153, 27, 27)),
                                );
                                ui.label(RichText::new(err).color(Color32::from_rgb(127, 29, 29)));
                            });
                    }
                });
            });
        });
    }

    fn draw_inputs(&mut self, ui: &mut egui::Ui, p: Palette) -> bool {
        let mut changed = false;
        ui.add_space(4.0);

        section_box(ui, p, "DIN 5480-1:2006 基本参数", |ui| {
            ui.horizontal(|ui| {
                changed |= ui
                    .radio_value(&mut self.input.part_type, DinPartType::External, "外花键 (W)")
                    .changed();
                changed |= ui
                    .radio_value(&mut self.input.part_type, DinPartType::Internal, "内花键 (N)")
                    .changed();
            });
            ui.add_space(4.0);
            egui::Grid::new("din_basic")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("加工工艺 (表 3)");
                    egui::ComboBox::from_id_salt("din_proc")
                        .width(142.0)
                        .selected_text(self.input.process.label())
                        .show_ui(ui, |ui| {
                            for &pr in DinProcess::ALL {
                                if ui.selectable_value(&mut self.input.process, pr, pr.label()).changed() {
                                    changed = true;
                                }
                            }
                        });
                    ui.end_row();
                    ui.label("模数 m (mm)");
                    ui.horizontal(|ui| {
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.m).range(0.5..=25.0).speed(0.05).fixed_decimals(3))
                            .changed();
                        egui::ComboBox::from_id_salt("din_mod")
                            .width(66.0)
                            .selected_text("标准")
                            .show_ui(ui, |ui| {
                                for &m in DIN_MODULES {
                                    if ui.selectable_value(&mut self.input.m, m, format!("{m}")).changed() {
                                        changed = true;
                                    }
                                }
                            });
                    });
                    ui.end_row();
                    ui.label("齿数 z");
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.z).range(6..=200))
                        .changed();
                    ui.end_row();
                    ui.label("压力角 α (°)");
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.alpha_deg).range(15.0..=45.0).speed(0.5).fixed_decimals(1))
                        .changed();
                    ui.end_row();
                    ui.label("螺旋角 β (°)");
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.beta_deg).range(0.0..=45.0).speed(0.2).fixed_decimals(2))
                        .changed();
                    ui.end_row();
                    ui.label("齿顶高系数 ha*");
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.ha_star).range(0.25..=1.2).speed(0.01).fixed_decimals(2))
                        .changed();
                    ui.end_row();
                    ui.label("配合长度 L (mm)");
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.fit_length).range(1.0..=1000.0).speed(1.0).fixed_decimals(1))
                        .changed();
                    ui.end_row();
                });
        });

        section_box(ui, p, "基准直径 dB 与变位系数", |ui| {
            ui.horizontal(|ui| {
                changed |= ui
                    .radio_value(&mut self.input.shift_mode, DinShiftMode::ByRefDiameter, "按 dB 反求")
                    .changed();
                changed |= ui
                    .radio_value(&mut self.input.shift_mode, DinShiftMode::ByShiftCoeff, "直输 x")
                    .changed();
            });
            ui.add_space(4.0);
            egui::Grid::new("din_shift")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| match self.input.shift_mode {
                    DinShiftMode::ByRefDiameter => {
                        ui.label("基准直径 dB (mm)");
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.d_ref).range(1.0..=2000.0).speed(0.5).fixed_decimals(2))
                            .changed();
                        ui.end_row();
                    }
                    DinShiftMode::ByShiftCoeff => {
                        ui.label("变位系数 x");
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.x_input).range(-0.5..=1.0).speed(0.01).fixed_decimals(5))
                            .changed();
                        ui.end_row();
                    }
                });
        });

        section_box(ui, p, "官方公差带与等级 (表 7)", |ui| {
            egui::Grid::new("din_tol")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("公差等级 (5~12)");
                    changed |= ui.add(egui::Slider::new(&mut self.input.tol_grade, 5..=12)).changed();
                    ui.end_row();
                    match self.input.part_type {
                        DinPartType::External => {
                            ui.label("外花键偏差 (a~v)");
                            egui::ComboBox::from_id_salt("din_ext_z")
                                .width(142.0)
                                .selected_text(self.input.ext_zone.label())
                                .show_ui(ui, |ui| {
                                    for &z in DinExtZone::ALL {
                                        if ui.selectable_value(&mut self.input.ext_zone, z, z.label()).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                            ui.end_row();
                        }
                        DinPartType::Internal => {
                            ui.label("内花键偏差 (F~M)");
                            egui::ComboBox::from_id_salt("din_int_z")
                                .width(142.0)
                                .selected_text(self.input.int_zone.label())
                                .show_ui(ui, |ui| {
                                    for &z in DinIntZone::ALL {
                                        if ui.selectable_value(&mut self.input.int_zone, z, z.label()).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                            ui.end_row();
                        }
                    }
                });
            ui.add_space(4.0);
            changed |= ui.checkbox(&mut self.input.manual_tol, "手动覆盖基本偏差与 TG (µm)").changed();
            if self.input.manual_tol {
                ui.horizontal(|ui| {
                    ui.label(if self.input.part_type == DinPartType::Internal { "Ae:" } else { "As:" });
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.manual_es_um).speed(2.0).fixed_decimals(1))
                        .changed();
                    ui.label("TG:");
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.manual_total_tol_um).range(0.0..=1000.0).speed(2.0).fixed_decimals(1))
                        .changed();
                });
            }
        });

        section_box(ui, p, "测量参数 (公法线 / 量棒 DM)", |ui| {
            changed |= ui.checkbox(&mut self.custom_k_on, "自定义跨测齿数 k").changed();
            if self.custom_k_on {
                changed |= ui
                    .add(egui::DragValue::new(&mut self.custom_k_val).range(1..=self.input.z.saturating_sub(1).max(1)))
                    .changed();
            }
            ui.add_space(4.0);
            changed |= ui.checkbox(&mut self.custom_pin_on, "自定义量棒直径 DM (mm)").changed();
            if self.custom_pin_on {
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.custom_pin_val).range(0.3..=80.0).speed(0.05).fixed_decimals(3))
                        .changed();
                    egui::ComboBox::from_id_salt("din_pin_std")
                        .width(66.0)
                        .selected_text("常用")
                        .show_ui(ui, |ui| {
                            for &d in STANDARD_PIN_DIAMETERS {
                                if ui.selectable_value(&mut self.custom_pin_val, d, format!("{d}")).changed() {
                                    changed = true;
                                }
                            }
                        });
                });
            }
        });

        changed
    }

    fn draw_results(&mut self, ui: &mut egui::Ui, p: Palette, dark: bool, res: &Din5480Result) {
        let is_int = res.part_type == DinPartType::Internal;
        kpi_row(
            ui,
            p,
            &[
                (
                    "分度圆 d / 基准圆 dB",
                    format!("{:.2} / {:.0}", res.d, res.d_ref),
                    format!("x = {:+.4}", res.x),
                ),
                (
                    "齿顶 da / 齿根 df",
                    format!("{:.2} / {:.2}", res.da, res.df),
                    format!("dFf = {:.2} mm", res.dff),
                ),
                (
                    "TG / Tact / Teff (µm)",
                    format!("{:.0}/{:.0}/{:.0}", res.tg_um, res.t_act_um, res.t_eff_um),
                    format!("{} = {:+.0} µm", if is_int { "Ae" } else { "As" }, res.es_basic_um),
                ),
                (
                    if is_int { "棒间距 M2 (mm)" } else { "跨棒距 M1 (mm)" },
                    format!("{:.3} ~ {:.3}", res.m_min, res.m_max),
                    format!("DM = {:.3} mm", res.pin_d),
                ),
                (
                    "公法线 Wk (mm)",
                    format!("{:.3} ~ {:.3}", res.wk_min, res.wk_max),
                    format!("k = {} 齿", res.k),
                ),
            ],
        );
        ui.add_space(4.0);

        section_box(ui, p, "DIN 5480-1:2006-03 官方标准标记", |ui| {
            ui.label(RichText::new(&res.designation).size(15.0).strong().monospace().color(p.accent));
            ui.label(
                RichText::new("公差与偏差已按《DIN 5480-1:2006-03》表 3 / 表 4 / 表 6 / 表 7 / 表 8 官方原表精确实现（经第 19/24 页算例 W/N 120×3×38 验证）。")
                    .size(11.5)
                    .color(p.muted),
            );
        });

        for w in &res.warnings {
            egui::Frame::new()
                .fill(Color32::from_rgb(255, 251, 235))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(format!("[注意] {w}")).size(12.5).color(Color32::from_rgb(146, 64, 14)));
                });
            ui.add_space(4.0);
        }

        section_box(ui, p, "主要几何、官方公差极限与测量数据", |ui| {
            egui::Grid::new("din_table")
                .num_columns(4)
                .striped(true)
                .spacing([26.0, 5.5])
                .show(ui, |ui| {
                    ui.label(RichText::new("项目名称").strong());
                    ui.label(RichText::new("计算值").strong());
                    ui.label(RichText::new("单位").strong());
                    ui.label(RichText::new("标准来源 / 说明").strong());
                    ui.end_row();

                    let rows: Vec<(&str, String, &str, &str)> = vec![
                        ("变位系数 x / 变位量 x·m", format!("{:+.5} / {:+.4}", res.x, res.xm), "mm", "表 3"),
                        ("分度圆 d / 基圆 db", format!("{:.4} / {:.4}", res.d, res.db), "mm", "表 3"),
                        ("齿顶圆 da / 齿根圆 df", format!("{:.4} / {:.4}", res.da, res.df), "mm", "含变位及工艺 hfP"),
                        ("渐开线终止圆 dFf / cFmin", format!("{:.3} / {:.0} µm", res.dff, res.cf_min_um), "mm", "表 3 & 表 4"),
                        ("齿顶高 ha / 齿根高 hf / 全齿高 h", format!("{:.3} / {:.3} / {:.3}", res.ha, res.hf, res.h), "mm", "ha+hf=h"),
                        ("齿形裕度 cFP / 推荐跳动 Fr", format!("{:.3} mm / {:.0} µm", res.c_fp_mm, res.fr_rec_um), "-", "表 3 & 表 8"),
                        ("基本齿厚/槽宽 (s1 = e2)", format!("{:.4}", res.s_or_e_basic), "mm", "表 3"),
                        (
                            if is_int { "基本偏差 Ae / 公差带" } else { "基本偏差 As / 公差带" },
                            format!("{:+.1} µm ({})", res.es_basic_um, res.tol_zone_str),
                            "µm",
                            if self.input.manual_tol { "手动覆盖" } else { "表 7 官方原表" },
                        ),
                        ("TG / Tact / Teff", format!("{:.1} / {:.1} / {:.1}", res.tg_um, res.t_act_um, res.t_eff_um), "µm", "表 7 官方原表"),
                        (
                            if is_int { "作用最小 evmin" } else { "作用最大 svmax" },
                            format!("{:.4}", res.v_limit),
                            "mm",
                            "表 6（通端量规）",
                        ),
                        (
                            if is_int { "实际基准 emin" } else { "实际基准 smax" },
                            format!("{:.4}", res.act_ref),
                            "mm",
                            "表 6（基准极限）",
                        ),
                        (
                            if is_int { "实际最大 emax" } else { "实际最小 smin" },
                            format!("{:.4}", res.act_extreme),
                            "mm",
                            "表 6（止端/极限）",
                        ),
                        ("单项推荐 fP / FP / Fα / Fβ(L)", format!("{:.1} / {:.1} / {:.1} / {:.1}", res.fp_single_um, res.fp_cum_um, res.f_alpha_um, res.f_beta_um), "µm", "表 7 追溯参考"),
                        ("跨测齿数 k / 公法线基本 Wk", format!("{} / {:.4}", res.k, res.wk_basic), "mm", ""),
                        ("公法线极限 (偏差)", format!("{:.4} ~ {:.4} ({:+.4} / {:+.4})", res.wk_min, res.wk_max, res.ewi_mm, res.ews_mm), "mm", "两端精确重算"),
                        ("量棒直径 DM (推荐值)", format!("{:.3} ({:.3})", res.pin_d, res.pin_d_rec), "mm", ""),
                        (
                            if is_int { "棒间距 M2minRef ~ M2max" } else { "跨棒距 M1min ~ M1maxRef" },
                            format!("{:.4} ~ {:.4}", res.m_min, res.m_max),
                            "mm",
                            "两端精确反渐开线重算",
                        ),
                        ("中心圆 dM / 切点圆 dc", format!("{:.4} / {:.4}", res.pin_center_d, res.contact_d), "mm", if res.contact_ok { "切点有效" } else { "注意干涉" }),
                    ];
                    for (n, v, u, note) in rows {
                        ui.label(n);
                        ui.label(RichText::new(v).monospace());
                        ui.label(u);
                        ui.label(RichText::new(note).small().color(p.muted));
                        ui.end_row();
                    }
                });
        });

        section_box(ui, p, "DIN 5480 单件齿廓截面简图", |ui| {
            let desired = Vec2::new(ui.available_width().max(420.0), 290.0);
            let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
            draw_din_diagram(ui.painter(), rect, p, dark, res);
        });

        section_box(ui, p, "报告导出", |ui| {
            let txt = report::generate_text_report(res);
            ui.horizontal(|ui| {
                if ui.button("复制报告文本").clicked() {
                    ui.ctx().copy_text(txt.clone());
                    self.status_msg = Some(("已复制 DIN 5480-1:2006 报告到剪贴板".into(), false));
                }
                if ui.button("导出 TXT").clicked() {
                    if let Some(path) = pick_save_path("DIN5480花键计算报告.txt", "txt") {
                        match std::fs::write(&path, &txt) {
                            Ok(_) => self.status_msg = Some((format!("已保存：{}", path.display()), false)),
                            Err(e) => self.status_msg = Some((format!("保存失败：{e}"), true)),
                        }
                    }
                }
                if ui.button("导出 CSV").clicked() {
                    if let Some(path) = pick_save_path("DIN5480花键计算结果.csv", "csv") {
                        let csv = report::generate_csv_report(res);
                        match std::fs::write(&path, csv) {
                            Ok(_) => self.status_msg = Some((format!("已保存：{}", path.display()), false)),
                            Err(e) => self.status_msg = Some((format!("保存失败：{e}"), true)),
                        }
                    }
                }
            });
        });
    }
}

fn draw_din_diagram(painter: &egui::Painter, rect: Rect, p: Palette, dark: bool, res: &Din5480Result) {
    let bg = if dark { Color32::from_rgb(28, 32, 40) } else { Color32::WHITE };
    painter.rect_filled(rect, CornerRadius::same(6), bg);
    painter.rect_stroke(rect, CornerRadius::same(6), p.card_stroke, egui::StrokeKind::Inside);

    let c = rect.center();
    let is_int = res.part_type == DinPartType::Internal;
    let r_out = (if is_int { res.df } else { res.da } * 0.5) as f32;
    let r_in = (if is_int { res.da } else { res.df } * 0.5) as f32;
    let r_d = (res.d * 0.5) as f32;
    let r_db = (res.db * 0.5) as f32;
    let scale = (rect.width().min(rect.height()) * 0.42) / r_out.max(1.0);

    let step = TAU / res.z as f32;
    let mut pts = Vec::with_capacity(res.z as usize * 5 + 1);
    for i in 0..res.z {
        let a0 = i as f32 * step;
        for (ang, rad) in [
            (a0, r_in),
            (a0 + step * 0.17, r_in),
            (a0 + step * 0.30, r_out),
            (a0 + step * 0.62, r_out),
            (a0 + step * 0.75, r_in),
        ] {
            pts.push(Pos2::new(c.x + ang.cos() * rad * scale, c.y + ang.sin() * rad * scale));
        }
    }
    if let Some(&first) = pts.first() {
        pts.push(first);
    }
    painter.add(egui::Shape::line(pts, Stroke::new(1.4_f32, p.accent)));
    painter.circle_stroke(c, r_d * scale, Stroke::new(1.0_f32, Color32::from_rgb(217, 119, 6)));
    painter.circle_stroke(c, r_db * scale, Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(120, 130, 145, 135)));
    painter.circle_filled(c, 3.0, p.accent);
    painter.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 10.0),
        egui::Align2::LEFT_TOP,
        format!("{} | d={:.2}  da={:.2}  df={:.2} mm", res.designation, res.d, res.da, res.df),
        FontId::proportional(11.5),
        if dark { Color32::WHITE } else { Color32::from_rgb(30, 41, 59) },
    );
}
