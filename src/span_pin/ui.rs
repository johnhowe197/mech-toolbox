//! 公法线、量棒距及上下偏差 UI 模块（支持从齿轮/花键模块一键带入参数）。

use eframe::egui::{self, CornerRadius, RichText, ScrollArea, Stroke};

use crate::gear::gb10095::{ToothThicknessCode, ToothToleranceCode};
use crate::span_pin::calc::{
    self, DeviationMode, GearKind, SpanPinInput, SpanPinResult, STANDARD_PIN_DIAMETERS,
};
use crate::span_pin::report;
use crate::ui_common::{
    kpi_row, pick_save_path, req_label, required_legend, required_scope, section_box,
    sidebar_frame, status_badge, sub_tab_button, Palette,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    AllScroll,
    Measurement,
    Reverse,
    Report,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::AllScroll => "全部总览",
            Tab::Measurement => "公法线与量棒距",
            Tab::Reverse => "实测反算",
            Tab::Report => "计算报告与导出",
        }
    }
}

pub struct SpanPinApp {
    pub input: SpanPinInput,
    active_tab: Tab,
    split_g2_grade: bool,
    custom_k_on: bool,
    custom_k_val: u32,
    custom_pin_on: bool,
    custom_pin_val: f64,
    custom_fr_on: bool,
    custom_fr_val: f64,
    custom_fw_on: bool,
    custom_fw_val: f64,
    rev_wk_on: bool,
    rev_wk_val: f64,
    rev_m_on: bool,
    rev_m_val: f64,
    status_msg: Option<(String, bool)>,
    pub last_result: Result<SpanPinResult, String>,
}

impl SpanPinApp {
    pub fn new() -> Self {
        let mut app = Self {
            input: SpanPinInput::default(),
            active_tab: Tab::AllScroll,
            split_g2_grade: false,
            custom_k_on: false,
            custom_k_val: 3,
            custom_pin_on: false,
            custom_pin_val: 6.91,
            custom_fr_on: false,
            custom_fr_val: 50.0,
            custom_fw_on: false,
            custom_fw_val: 30.0,
            rev_wk_on: false,
            rev_wk_val: 30.0,
            rev_m_on: false,
            rev_m_val: 90.0,
            status_msg: None,
            last_result: Err("初始化中...".into()),
        };
        app.recalculate();
        app
    }

    pub fn recalculate(&mut self) {
        if !self.split_g2_grade {
            self.input.ei_grade = self.input.tol_grade;
        }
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
        self.input.custom_fr_um = if self.custom_fr_on {
            Some(self.custom_fr_val)
        } else {
            None
        };
        self.input.custom_fw_um = if self.custom_fw_on {
            Some(self.custom_fw_val)
        } else {
            None
        };
        self.input.measured_wk = if self.rev_wk_on {
            Some(self.rev_wk_val)
        } else {
            None
        };
        self.input.measured_m = if self.rev_m_on {
            Some(self.rev_m_val)
        } else {
            None
        };
        self.last_result = calc::calculate(&self.input);
    }

    /// 供顶层壳程序调用：从当前齿轮或花键参数一键导入
    /// 当 `code_info` 为 `Some((es, ei, grade_g1, grade_g2))` 时同步双代号并保持 `ByCode` 模式，否则使用 `DirectMm`
    #[allow(clippy::too_many_arguments)]
    pub fn apply_external_params(
        &mut self,
        kind: GearKind,
        mn: f64,
        z: u32,
        alpha_n_deg: f64,
        beta_deg: f64,
        x: f64,
        ha_star: f64,
        c_star: f64,
        b: f64,
        ess_mm: f64,
        esi_mm: f64,
        pin_d: Option<f64>,
        code_info: Option<(ToothThicknessCode, ToothToleranceCode, u8, u8)>,
        fr_um: Option<f64>,
        fw_um: Option<f64>,
        include_fr_in_wk: bool,
        ref_center_dist: Option<f64>,
        source_label: &str,
    ) -> String {
        self.input.kind = kind;
        self.input.mn = mn;
        self.input.z = z;
        self.input.alpha_n_deg = alpha_n_deg;
        self.input.beta_deg = beta_deg;
        self.input.x = x;
        self.input.ha_star = ha_star;
        self.input.c_star = c_star;
        self.input.b = b.max(10.0);
        self.input.ref_center_dist = ref_center_dist;
        self.input.include_fr_in_wk = include_fr_in_wk;
        self.input.direct_ess_mm = ess_mm;
        self.input.direct_esi_mm = esi_mm;
        self.input.direct_ess_um = ess_mm * 1000.0;
        self.input.direct_esi_um = esi_mm * 1000.0;
        if let Some((es_c, ei_c, g1, g2)) = code_info {
            self.input.es_code = es_c;
            self.input.ei_code = ei_c;
            self.input.tol_grade = g1;
            self.input.ei_grade = g2;
            self.split_g2_grade = g1 != g2;
            self.input.dev_mode = DeviationMode::ByCode;
        } else {
            self.split_g2_grade = false;
            self.input.dev_mode = DeviationMode::DirectMm;
        }
        if let Some(fr) = fr_um {
            self.custom_fr_on = true;
            self.custom_fr_val = fr;
        } else {
            self.custom_fr_on = false;
        }
        if let Some(fw) = fw_um {
            self.custom_fw_on = true;
            self.custom_fw_val = fw;
        } else {
            self.custom_fw_on = false;
        }
        if let Some(pd) = pin_d {
            self.custom_pin_on = true;
            self.custom_pin_val = pd;
        } else {
            self.custom_pin_on = false;
        }
        self.custom_k_on = false;
        self.recalculate();
        let msg = if let Some((es_c, ei_c, g1, g2)) = code_info {
            let g_str = if g1 == g2 {
                format!("{g1}")
            } else {
                format!("{g1}-{g2}")
            };
            format!(
                "已带入「{source_label}」：{g_str}{}{} | Ess={ess_mm:+.4} / Esi={esi_mm:+.4} mm",
                es_c.short(),
                ei_c.short()
            )
        } else {
            format!("已带入「{source_label}」：Ess={ess_mm:+.4} / Esi={esi_mm:+.4} mm")
        };
        self.status_msg = Some((msg.clone(), false));
        msg
    }

    pub fn load_state(&mut self, input: SpanPinInput) {
        self.split_g2_grade = input.ei_grade != input.tol_grade;
        self.custom_k_on = input.custom_k.is_some();
        if let Some(v) = input.custom_k {
            self.custom_k_val = v;
        }
        self.custom_pin_on = input.custom_pin_d.is_some();
        if let Some(v) = input.custom_pin_d {
            self.custom_pin_val = v;
        }
        self.custom_fr_on = input.custom_fr_um.is_some();
        if let Some(v) = input.custom_fr_um {
            self.custom_fr_val = v;
        }
        self.custom_fw_on = input.custom_fw_um.is_some();
        if let Some(v) = input.custom_fw_um {
            self.custom_fw_val = v;
        }
        self.rev_wk_on = input.measured_wk.is_some();
        if let Some(v) = input.measured_wk {
            self.rev_wk_val = v;
        }
        self.rev_m_on = input.measured_m.is_some();
        if let Some(v) = input.measured_m {
            self.rev_m_val = v;
        }
        self.input = input;
        self.recalculate();
    }

    pub fn summary_text(&self) -> String {
        match &self.last_result {
            Ok(res) => format!(
                "{} | mn={:.2} z={} | Wk={:.3} M={:.3}",
                res.kind.label(),
                res.mn,
                res.z,
                res.wk_basic,
                res.m_basic
            ),
            Err(_) => format!(
                "{} | mn={:.2} z={}",
                self.input.kind.label(),
                self.input.mn,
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
                    "公法线与量棒距 | {} | mn={:.2} z={} | Wk={:.4} mm | M={:.4} mm",
                    res.kind.label(),
                    res.mn,
                    res.z,
                    res.wk_basic,
                    res.m_basic
                ),
                false,
            ),
            Err(e) => (format!("参数错误：{e}"), true),
        }
    }

    pub fn show_body(&mut self, ctx: &egui::Context, dark: bool) {
        let accent = if dark {
            egui::Color32::from_rgb(167, 139, 250)
        } else {
            egui::Color32::from_rgb(109, 40, 217)
        };
        let p = Palette::new(dark, accent);
        let mut changed = false;

        egui::SidePanel::left("span_inputs")
            .frame(sidebar_frame(dark))
            .resizable(true)
            .default_width(345.0)
            .width_range(295.0..=440.0)
            .show(ctx, |ui| {
                ui.push_id("span_left_scroll", |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        changed |= self.draw_inputs(ui, p);
                    });
                });
            });

        if changed {
            self.recalculate();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.push_id("span_center_panel", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    for tab in [Tab::AllScroll, Tab::Measurement, Tab::Reverse, Tab::Report] {
                        let selected = self.active_tab == tab;
                        if sub_tab_button(ui, selected, tab.label(), accent, dark).clicked() {
                            self.active_tab = tab;
                        }
                    }
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                ScrollArea::vertical()
                    .id_salt("span_center_scroll")
                    .show(ui, |ui| match &self.last_result {
                        Ok(res) => {
                            let res = res.clone();
                            match self.active_tab {
                                Tab::AllScroll => {
                                    self.draw_tab_measurement(ui, p, &res);
                                    if res.rev_wk.is_some() || res.rev_m.is_some() {
                                        ui.add_space(6.0);
                                        ui.separator();
                                        ui.add_space(6.0);
                                        self.draw_tab_reverse(ui, p, &res);
                                    }
                                }
                                Tab::Measurement => self.draw_tab_measurement(ui, p, &res),
                                Tab::Reverse => self.draw_tab_reverse(ui, p, &res),
                                Tab::Report => self.draw_tab_report(ui, &res),
                            }
                        }
                        Err(err) => {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgb(254, 242, 242))
                                .stroke(Stroke::new(1.0_f32, egui::Color32::from_rgb(248, 113, 113)))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(16.0)
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("无法计算公法线/量棒距")
                                            .strong()
                                            .color(egui::Color32::from_rgb(153, 27, 27)),
                                    );
                                    ui.label(RichText::new(err).color(egui::Color32::from_rgb(127, 29, 29)));
                                });
                        }
                    });
            });
        });
    }

    fn draw_inputs(&mut self, ui: &mut egui::Ui, p: Palette) -> bool {
        let mut changed = false;
        let dark = p.dark;
        ui.add_space(4.0);
        required_legend(ui, dark);

        section_box(ui, p, "基本齿轮参数", |ui| {
            required_scope(ui, dark, |ui| {
                ui.horizontal(|ui| {
                    changed |= ui
                        .radio_value(&mut self.input.kind, GearKind::External, "外齿轮")
                        .changed();
                    changed |= ui
                        .radio_value(&mut self.input.kind, GearKind::Internal, "内齿轮")
                        .changed();
                });
            });
            ui.add_space(4.0);
            egui::Grid::new("sp_basic")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    req_label(ui, "法面模数 mn (mm)", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(egui::DragValue::new(&mut self.input.mn).range(0.25..=60.0).speed(0.1).fixed_decimals(3))
                            .changed()
                    });
                    ui.end_row();
                    req_label(ui, "齿数 z", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(egui::DragValue::new(&mut self.input.z).range(5..=600))
                            .changed()
                    });
                    ui.end_row();
                    ui.label("法面压力角 αn (°)");
                    ui.horizontal(|ui| {
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.alpha_n_deg).range(10.0..=40.0).speed(0.5).fixed_decimals(2))
                            .changed();
                        if ui.small_button("20°").clicked() {
                            self.input.alpha_n_deg = 20.0;
                            changed = true;
                        }
                        if ui.small_button("30°").clicked() {
                            self.input.alpha_n_deg = 30.0;
                            changed = true;
                        }
                    });
                    ui.end_row();
                    req_label(ui, "螺旋角 β (°)", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(egui::DragValue::new(&mut self.input.beta_deg).range(0.0..=45.0).speed(0.2).fixed_decimals(2))
                            .changed()
                    });
                    ui.end_row();
                    req_label(ui, "变位系数 x", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(egui::DragValue::new(&mut self.input.x).range(-1.5..=2.0).speed(0.01).fixed_decimals(4))
                            .changed()
                    });
                    ui.end_row();
                    ui.label("齿宽 b (mm)");
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.input.b).range(1.0..=1000.0).speed(1.0).fixed_decimals(1))
                        .changed();
                    ui.end_row();
                });
        });

        section_box(ui, p, "齿厚上下偏差输入", |ui| {
            let prev_mode = self.input.dev_mode;
            required_scope(ui, dark, |ui| {
                egui::ComboBox::from_id_salt("sp_dev_mode")
                    .width(240.0)
                    .selected_text(self.input.dev_mode.label())
                    .show_ui(ui, |ui| {
                        for mode in [DeviationMode::ByCode, DeviationMode::DirectMm, DeviationMode::DirectUm] {
                            if ui.selectable_value(&mut self.input.dev_mode, mode, mode.label()).changed() {
                                changed = true;
                            }
                        }
                    });
            });
            // 切换模式时同步当前 Ess/Esi 并按标准特性切换默认跳动修正开关
            if self.input.dev_mode != prev_mode {
                if let Ok(cur) = &self.last_result {
                    self.input.direct_ess_mm = cur.ess_mm;
                    self.input.direct_esi_mm = cur.esi_mm;
                    self.input.direct_ess_um = cur.ess_mm * 1000.0;
                    self.input.direct_esi_um = cur.esi_mm * 1000.0;
                }
                self.input.include_fr_in_wk = self.input.dev_mode == DeviationMode::ByCode;
            }
            ui.add_space(4.0);
            egui::Grid::new("sp_dev_grid")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| match self.input.dev_mode {
                    DeviationMode::ByCode => {
                        req_label(ui, "上偏差代号 (C~S)", dark);
                        required_scope(ui, dark, |ui| {
                            egui::ComboBox::from_id_salt("sp_es_code")
                                .width(128.0)
                                .selected_text(self.input.es_code.label())
                                .show_ui(ui, |ui| {
                                    for &c in ToothThicknessCode::ALL {
                                        if ui.selectable_value(&mut self.input.es_code, c, c.label()).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                        ui.end_row();
                        req_label(ui, "下偏差代号 (C~S)", dark);
                        required_scope(ui, dark, |ui| {
                            egui::ComboBox::from_id_salt("sp_ei_code")
                                .width(128.0)
                                .selected_text(self.input.ei_code.label())
                                .show_ui(ui, |ui| {
                                    for &c in ToothToleranceCode::ALL {
                                        if ui.selectable_value(&mut self.input.ei_code, c, c.label()).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                        ui.end_row();
                        req_label(ui, if self.split_g2_grade { "第 I 组等级 (Fr/Fw)" } else { "精度等级 (3~12)" }, dark);
                        if required_scope(ui, dark, |ui| {
                            ui.add(egui::Slider::new(&mut self.input.tol_grade, 3..=12)).changed()
                        }) {
                            if !self.split_g2_grade {
                                self.input.ei_grade = self.input.tol_grade;
                            }
                            changed = true;
                        }
                        ui.end_row();
                        if self.split_g2_grade {
                            req_label(ui, "第 II 组等级 (fpt/齿厚)", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(egui::Slider::new(&mut self.input.ei_grade, 3..=12)).changed()
                            });
                            ui.end_row();
                        }
                        ui.label("GB 10095-88 代号");
                        let g_str = if self.input.tol_grade == self.input.ei_grade {
                            format!("{}", self.input.tol_grade)
                        } else {
                            format!("{}-{}", self.input.tol_grade, self.input.ei_grade)
                        };
                        ui.label(
                            RichText::new(format!(
                                "{g_str}{}{}",
                                self.input.es_code.short(),
                                self.input.ei_code.short()
                            ))
                            .strong()
                            .color(p.accent),
                        );
                        ui.end_row();
                    }
                    DeviationMode::DirectMm => {
                        req_label(ui, "上偏差 Ess (mm)", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(egui::DragValue::new(&mut self.input.direct_ess_mm).speed(0.005).fixed_decimals(4))
                                .changed()
                        });
                        ui.end_row();
                        req_label(ui, "下偏差 Esi (mm)", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(egui::DragValue::new(&mut self.input.direct_esi_mm).speed(0.005).fixed_decimals(4))
                                .changed()
                        });
                        ui.end_row();
                    }
                    DeviationMode::DirectUm => {
                        req_label(ui, "上偏差 Ess (µm)", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(egui::DragValue::new(&mut self.input.direct_ess_um).speed(2.0).fixed_decimals(1))
                                .changed()
                        });
                        ui.end_row();
                        req_label(ui, "下偏差 Esi (µm)", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(egui::DragValue::new(&mut self.input.direct_esi_um).speed(2.0).fixed_decimals(1))
                                .changed()
                        });
                        ui.end_row();
                    }
                });

            ui.add_space(4.0);
            if self.input.dev_mode == DeviationMode::ByCode {
                if ui.checkbox(&mut self.split_g2_grade, "分设第 II 组等级（如 8-7-7 JL）").changed() {
                    if !self.split_g2_grade {
                        self.input.ei_grade = self.input.tol_grade;
                    }
                    changed = true;
                }
            }
            changed |= ui
                .checkbox(
                    &mut self.input.include_fr_in_wk,
                    "计入径跳修正 ±0.72·Fr·sin αn（公法线平均长度）",
                )
                .changed();
            if self.input.include_fr_in_wk {
                changed |= ui.checkbox(&mut self.custom_fr_on, "手动指定齿圈径跳 Fr (µm)").changed();
                if self.custom_fr_on {
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.custom_fr_val).range(0.0..=1000.0).speed(1.0).fixed_decimals(1))
                        .changed();
                }
            }
            changed |= ui.checkbox(&mut self.custom_fw_on, "手动指定公法线变动 Fw (µm)").changed();
            if self.custom_fw_on {
                changed |= ui
                    .add(egui::DragValue::new(&mut self.custom_fw_val).range(0.0..=1000.0).speed(1.0).fixed_decimals(1))
                    .changed();
            }
        });

        section_box(ui, p, "自定义量棒直径 / 跨测齿数", |ui| {
            changed |= ui.checkbox(&mut self.custom_k_on, "自定义跨测齿数 k").changed();
            if self.custom_k_on {
                changed |= ui
                    .add(egui::DragValue::new(&mut self.custom_k_val).range(1..=self.input.z.saturating_sub(1).max(1)))
                    .changed();
            }
            ui.add_space(4.0);
            changed |= ui.checkbox(&mut self.custom_pin_on, "自定义量棒直径 dp (mm)").changed();
            if self.custom_pin_on {
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::DragValue::new(&mut self.custom_pin_val).range(0.2..=100.0).speed(0.05).fixed_decimals(3))
                        .changed();
                    egui::ComboBox::from_id_salt("sp_pin_std")
                        .width(68.0)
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

        section_box(ui, p, "实测值反算与合格判定", |ui| {
            changed |= ui.checkbox(&mut self.rev_wk_on, "输入实测公法线 Wk (mm)").changed();
            if self.rev_wk_on {
                changed |= ui
                    .add(egui::DragValue::new(&mut self.rev_wk_val).speed(0.01).fixed_decimals(4))
                    .changed();
            }
            ui.add_space(4.0);
            changed |= ui.checkbox(&mut self.rev_m_on, "输入实测量棒距 M (mm)").changed();
            if self.rev_m_on {
                changed |= ui
                    .add(egui::DragValue::new(&mut self.rev_m_val).speed(0.01).fixed_decimals(4))
                    .changed();
            }
        });

        changed
    }

    fn draw_tab_measurement(&self, ui: &mut egui::Ui, p: Palette, res: &SpanPinResult) {
        kpi_row(
            ui,
            p,
            &[
                (
                    "理论公法线 Wk",
                    format!("{:.4} mm", res.wk_basic),
                    format!("k = {} 齿", res.k),
                ),
                (
                    "公法线极限 (mm)",
                    format!("{:.3} ~ {:.3}", res.wk_min, res.wk_max),
                    format!("{:+.3} / {:+.3}", res.ews_mm, res.ewi_mm),
                ),
                (
                    "理论量棒距 M",
                    format!("{:.4} mm", res.m_basic),
                    format!("量棒 dp = {:.3} mm", res.pin_d),
                ),
                (
                    "量棒距极限 (mm)",
                    format!("{:.3} ~ {:.3}", res.m_min, res.m_max),
                    format!("{:+.3} / {:+.3}", res.ems_mm, res.emi_mm),
                ),
                (
                    "切点校验",
                    if res.contact_ok { "有效" } else { "干涉风险" }.into(),
                    format!("dc = {:.2} mm", res.contact_d),
                ),
            ],
        );
        ui.add_space(4.0);

        for w in &res.warnings {
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(255, 251, 235))
                .stroke(Stroke::new(1.0_f32, egui::Color32::from_rgb(245, 158, 11)))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!("[注意] {w}"))
                            .size(12.5)
                            .color(egui::Color32::from_rgb(146, 64, 14)),
                    );
                });
            ui.add_space(4.0);
        }

        section_box(ui, p, "公法线与量棒距精密对照表", |ui| {
            egui::Grid::new("sp_res_table")
                .num_columns(4)
                .striped(true)
                .spacing([28.0, 5.5])
                .show(ui, |ui| {
                    ui.label(RichText::new("项目").strong());
                    ui.label(RichText::new("数值").strong());
                    ui.label(RichText::new("单位").strong());
                    ui.label(RichText::new("说明").strong());
                    ui.end_row();

                    let wk_dev_note = if res.include_fr_in_wk {
                        format!(
                            "GB 10095-88 含±0.72·Fr·sin αn（纯齿厚换算 {:+.4}/{:+.4}）",
                            res.ews_geom_mm, res.ewi_geom_mm
                        )
                    } else {
                        "纯几何齿厚两端精确重算".into()
                    };
                    let rows: Vec<(&str, String, &str, String)> = vec![
                        ("分度圆 d / 基圆 db", format!("{:.4} / {:.4}", res.d, res.db), "mm", "".into()),
                        ("齿顶 da / 齿根 df", format!("{:.4} / {:.4}", res.da, res.df), "mm", "按齿高系数计算".into()),
                        ("基本齿厚/槽宽 sn", format!("{:.4}", res.sn_basic), "mm", "法面值".into()),
                        ("齿厚偏差 Ess / Esi", format!("{:+.4} / {:+.4}", res.ess_mm, res.esi_mm), "mm", format!("公差 Ts={:.1} µm（±fpt={:.1} µm）", res.ts_um, res.fpt_um)),
                        ("径跳 Fr / 公法线变动 Fw", format!("{:.1} / {:.1}", res.fr_um, res.fw_um), "µm", "GB 10095-88 表 2 / 表 C1".into()),
                        ("公法线基本 Wk", format!("{:.4}", res.wk_basic), "mm", format!("理论无偏差（k = {}）", res.k)),
                        (
                            if res.include_fr_in_wk { "公法线平均偏差 Ewms/Ewmi" } else { "公法线偏差 Ews/Ewi" },
                            format!("{:+.4} / {:+.4}", res.ews_mm, res.ewi_mm),
                            "mm",
                            wk_dev_note,
                        ),
                        ("公法线极限 Wk_min ~ Wk_max", format!("{:.4} ~ {:.4}", res.wk_min, res.wk_max), "mm", "验收控制范围".into()),
                        (
                            "公法线切点圆 dcw",
                            format!("{:.4}", res.wk_contact_d),
                            "mm",
                            if res.wk_contact_ok { "处于有效渐开线区间" } else { "注意跨齿数 k 越界" }.into(),
                        ),
                        (
                            "邻档公法线 W(k-1) / W(k+1)",
                            format!("{} / {:.4}", res.wk_prev.map_or("-".into(), |v| format!("{v:.4}")), res.wk_next),
                            "mm",
                            "对比参考".into(),
                        ),
                        ("量棒直径 dp (推荐值)", format!("{:.3} ({:.3})", res.pin_d, res.pin_d_rec), "mm", "".into()),
                        ("量棒距基本 M", format!("{:.4}", res.m_basic), "mm", "已自动区分奇偶齿".into()),
                        ("量棒距上/下偏差 EMs/EMi", format!("{:+.4} / {:+.4}", res.ems_mm, res.emi_mm), "mm", "精确重算（无截断误差）".into()),
                        ("量棒距极限 M_min ~ M_max", format!("{:.4} ~ {:.4}", res.m_min, res.m_max), "mm", "验收控制范围".into()),
                        ("量棒中心圆 dM / 压力角 αM", format!("{:.4} / {:.3}°", res.pin_center_d, res.alpha_m_deg), "mm", "".into()),
                        ("量棒接触切点圆 dc", format!("{:.4}", res.contact_d), "mm", if res.contact_ok { "处于有效渐开线区间" } else { "注意干涉" }.into()),
                        ("敏感系数 dM / dsn", format!("{:.4}", res.sens_k), "-", "齿厚变动放大倍数".into()),
                    ];
                    for (name, val, unit, note) in rows {
                        ui.label(name);
                        ui.label(RichText::new(val).monospace());
                        ui.label(unit);
                        ui.label(RichText::new(note).small().color(p.muted));
                        ui.end_row();
                    }
                });
        });
    }

    fn draw_tab_reverse(&self, ui: &mut egui::Ui, p: Palette, res: &SpanPinResult) {
        section_box(ui, p, "实测反算与合格判定", |ui| {
            if res.rev_wk.is_none() && res.rev_m.is_none() {
                ui.label(
                    RichText::new("请在左侧勾选「输入实测公法线 Wk」或「输入实测量棒距 M」并填入千分尺实测值，系统将自动推算齿厚偏差 Δsn 并判定合格/超差。")
                        .color(p.muted),
                );
            }
            if let Some(rw) = &res.rev_wk {
                ui.horizontal(|ui| {
                    status_badge(ui, "公法线 Wk", rw.in_tolerance, "合格", "超差");
                    ui.label(format!("实测 {:.4} mm → 推算 Δsn = {:+.4} mm ({})", rw.measured, rw.delta_sn_mm, rw.status_text));
                });
            }
            if let Some(rm) = &res.rev_m {
                ui.horizontal(|ui| {
                    status_badge(ui, "量棒距 M", rm.in_tolerance, "合格", "超差");
                    ui.label(format!("实测 {:.4} mm → 推算 Δsn = {:+.4} mm ({})", rm.measured, rm.delta_sn_mm, rm.status_text));
                });
            }
        });
    }

    fn draw_tab_report(&mut self, ui: &mut egui::Ui, res: &SpanPinResult) {
        let mut txt = report::generate_text_report(res);
        ui.horizontal(|ui| {
            if ui.button("复制报告文本").clicked() {
                ui.ctx().copy_text(txt.clone());
                self.status_msg = Some(("已复制公法线/量棒距报告到剪贴板".into(), false));
            }
            if ui.button("导出 TXT 报告").clicked() {
                if let Some(path) = pick_save_path("公法线与量棒距偏差报告.txt", "txt") {
                    match std::fs::write(&path, &txt) {
                        Ok(_) => self.status_msg = Some((format!("已保存：{}", path.display()), false)),
                        Err(e) => self.status_msg = Some((format!("保存失败：{e}"), true)),
                    }
                }
            }
            if ui.button("导出 CSV 表格").clicked() {
                if let Some(path) = pick_save_path("公法线与量棒距偏差结果.csv", "csv") {
                    let csv = report::generate_csv_report(res);
                    match std::fs::write(&path, csv) {
                        Ok(_) => self.status_msg = Some((format!("已保存：{}", path.display()), false)),
                        Err(e) => self.status_msg = Some((format!("保存失败：{e}"), true)),
                    }
                }
            }
        });
        ui.add_space(6.0);

        ui.add(
            egui::TextEdit::multiline(&mut txt)
                .font(egui::TextStyle::Monospace)
                .desired_width(f32::INFINITY)
                .desired_rows(30)
                .interactive(true),
        );
    }
}
