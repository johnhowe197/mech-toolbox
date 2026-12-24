//! 渐开线花键计算器原生桌面 GUI（eframe / egui）。

use std::f32::consts::TAU;

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Rect, RichText, ScrollArea, Stroke, Vec2,
};

use crate::spline::calc::{
    self, ExtFitClass, JasoFitClass, LoadInputMode, RootForm, SplineInput, SplineResult,
    SplineStandard,
};
use crate::spline::gb3478_2008::FrGrade;
use crate::spline::report;
use crate::ui_common::{pick_save_path, status_badge};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Geometry,
    Measurement,
    Strength,
    Diagram,
    Report,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Geometry => "几何与齿隙",
            Tab::Measurement => "量棒与公法线",
            Tab::Strength => "强度校核",
            Tab::Diagram => "花键截面图",
            Tab::Report => "报告与导出",
        }
    }
}

pub struct SplineApp {
    pub input: SplineInput,
    active_tab: Tab,
    dark_mode: bool,
    custom_pin_int_on: bool,
    custom_pin_int_val: f64,
    custom_pin_ext_on: bool,
    custom_pin_ext_val: f64,
    custom_k_on: bool,
    custom_k_val: u32,
    status_msg: Option<(String, bool)>,
    pub last_result: Result<SplineResult, String>,
}

impl SplineApp {
    pub fn new() -> Self {
        let mut app = Self {
            input: SplineInput::default(),
            active_tab: Tab::Geometry,
            dark_mode: false,
            custom_pin_int_on: false,
            custom_pin_int_val: 2.16,
            custom_pin_ext_on: false,
            custom_pin_ext_val: 2.88,
            custom_k_on: false,
            custom_k_val: 4,
            status_msg: None,
            last_result: Err("初始化中...".into()),
        };
        app.recalculate();
        app
    }

    pub fn load_state(&mut self, input: SplineInput) {
        self.custom_pin_int_on = input.custom_pin_int.is_some();
        if let Some(v) = input.custom_pin_int {
            self.custom_pin_int_val = v;
        }
        self.custom_pin_ext_on = input.custom_pin_ext.is_some();
        if let Some(v) = input.custom_pin_ext {
            self.custom_pin_ext_val = v;
        }
        self.custom_k_on = input.custom_k.is_some();
        if let Some(v) = input.custom_k {
            self.custom_k_val = v;
        }
        self.input = input;
        self.recalculate();
    }

    pub fn summary_text(&self) -> String {
        match &self.last_result {
            Ok(res) => format!(
                "{} | m={:.2} z={} α={:.1}° | D={:.2}",
                res.standard.label(),
                res.m,
                res.z,
                res.alpha_deg,
                res.d
            ),
            Err(_) => format!(
                "{} | m={:.2} z={} α={:.1}°",
                self.input.standard.label(),
                self.input.m,
                self.input.z,
                self.input.alpha_deg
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
                    "渐开线花键 | {} | D={:.2} mm | z={} | α={:.1}° | 告警 {} 条",
                    res.standard.label(),
                    res.d,
                    res.z,
                    res.alpha_deg,
                    res.warnings.len()
                ),
                false,
            ),
            Err(err) => (format!("参数错误：{err}"), true),
        }
    }

    pub fn show_presets(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        if ui.button("预设: JASO").clicked() {
            self.input = SplineInput {
                standard: SplineStandard::Jaso,
                m: 1.5,
                z: 22,
                alpha_deg: 30.0,
                root_form: RootForm::Fillet,
                jaso_fit: JasoFitClass::B,
                fit_length: 25.0,
                ..SplineInput::default()
            };
            self.custom_pin_int_on = false;
            self.custom_pin_ext_on = false;
            self.custom_k_on = false;
            changed = true;
        }
        if ui.button("预设: 45°圆齿根").clicked() {
            self.input = SplineInput {
                standard: SplineStandard::Gb3478_2008,
                m: 1.0,
                z: 24,
                alpha_deg: 45.0,
                root_form: RootForm::Fillet,
                tol_grade: 5,
                ext_fit: ExtFitClass::F,
                fit_length: 20.0,
                ..SplineInput::default()
            };
            self.custom_pin_int_on = false;
            self.custom_pin_ext_on = false;
            self.custom_k_on = false;
            changed = true;
        }
        if ui.button("预设: 30°平齿根").clicked() {
            self.input = SplineInput::default();
            self.custom_pin_int_on = false;
            self.custom_pin_ext_on = false;
            self.custom_k_on = false;
            changed = true;
        }
        if ui.button("预设: 2008附录C.1").clicked() {
            self.input = SplineInput {
                standard: SplineStandard::Gb3478_2008,
                m: 1.0,
                z: 25,
                alpha_deg: 30.0,
                root_form: RootForm::Flat,
                tol_grade: 5,
                ext_fit: ExtFitClass::H,
                fit_length: 12.5,
                use_std_lambda_len: true,
                ..SplineInput::default()
            };
            self.custom_pin_int_on = false;
            self.custom_pin_ext_on = false;
            self.custom_k_on = false;
            changed = true;
        }
        if changed {
            self.recalculate();
        }
    }

    pub fn show_body(&mut self, ctx: &egui::Context, dark: bool) {
        self.dark_mode = dark;
        let mut changed = false;

        egui::SidePanel::left("spline_inputs")
            .resizable(true)
            .default_width(335.0)
            .width_range(290.0..=440.0)
            .show(ctx, |ui| {
                ui.push_id("spline_left_scroll", |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        changed |= self.draw_input_panel(ui);
                    });
                });
            });

        if changed {
            self.recalculate();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.push_id("spline_center_panel", |ui| {
                ui.horizontal(|ui| {
                    for tab in [
                        Tab::Geometry,
                        Tab::Measurement,
                        Tab::Strength,
                        Tab::Diagram,
                        Tab::Report,
                    ] {
                        let selected = self.active_tab == tab;
                        if ui
                            .selectable_label(selected, RichText::new(tab.label()).size(13.5).strong())
                            .clicked()
                        {
                            self.active_tab = tab;
                        }
                    }
                });
                ui.separator();

                match &self.last_result {
                    Ok(res) => {
                        let res = res.clone();
                        ScrollArea::vertical()
                            .id_salt("spline_main_scroll")
                            .show(ui, |ui| match self.active_tab {
                                Tab::Geometry => self.draw_tab_geometry(ui, &res),
                                Tab::Measurement => {
                                    if self.draw_tab_measurement(ui, &res) {
                                        self.recalculate();
                                    }
                                }
                                Tab::Strength => self.draw_tab_strength(ui, &res),
                                Tab::Diagram => self.draw_tab_diagram(ui, &res),
                                Tab::Report => self.draw_tab_report(ui, &res),
                            });
                    }
                    Err(err) => {
                        ui.add_space(28.0);
                        egui::Frame::new()
                            .fill(Color32::from_rgb(254, 242, 242))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(248, 113, 113)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(16.0)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("当前输入无法完成花键计算")
                                        .strong()
                                        .size(15.0)
                                        .color(Color32::from_rgb(153, 27, 27)),
                                );
                                ui.add_space(4.0);
                                ui.label(RichText::new(err).color(Color32::from_rgb(127, 29, 29)));
                            });
                    }
                }
            });
        });
    }

    fn recalculate(&mut self) {
        self.input.custom_pin_int = if self.custom_pin_int_on {
            Some(self.custom_pin_int_val)
        } else {
            None
        };
        self.input.custom_pin_ext = if self.custom_pin_ext_on {
            Some(self.custom_pin_ext_val)
        } else {
            None
        };
        self.input.custom_k = if self.custom_k_on {
            Some(self.custom_k_val)
        } else {
            None
        };
        self.last_result = calc::calculate(&self.input);
    }

    fn accent(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(96, 165, 250)
        } else {
            Color32::from_rgb(20, 108, 120)
        }
    }

    fn card_fill(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(38, 43, 52)
        } else {
            Color32::from_rgb(248, 250, 252)
        }
    }

    fn card_stroke(&self) -> Stroke {
        let c = if self.dark_mode {
            Color32::from_rgb(66, 74, 88)
        } else {
            Color32::from_rgb(212, 222, 228)
        };
        Stroke::new(1.0_f32, c)
    }

    fn muted_text(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(165, 175, 190)
        } else {
            Color32::from_rgb(92, 106, 118)
        }
    }
}

impl SplineApp {
    fn draw_input_panel(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let accent = self.accent();
        let fill = self.card_fill();
        let stroke = self.card_stroke();

        ui.add_space(4.0);
        section_box_styled(ui, accent, fill, stroke, "标准与基本参数", |ui| {
            ui.horizontal_wrapped(|ui| {
                changed |= ui
                    .radio_value(
                        &mut self.input.standard,
                        SplineStandard::Gb3478_2008,
                        "GB/T 3478-2008",
                    )
                    .changed();
                changed |= ui
                    .radio_value(
                        &mut self.input.standard,
                        SplineStandard::Gb3478_1995,
                        "1995旧版",
                    )
                    .changed();
                changed |= ui
                    .radio_value(
                        &mut self.input.standard,
                        SplineStandard::Jaso,
                        "JASO",
                    )
                    .changed();
            });
            ui.add_space(4.0);

            egui::Grid::new("grid_basic")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("模数 m (mm)");
                    ui.horizontal(|ui| {
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.m)
                                    .range(0.25..=25.0)
                                    .speed(0.05)
                                    .fixed_decimals(3),
                            )
                            .changed();
                        let list = self.input.standard.modules();
                        egui::ComboBox::from_id_salt("mod_combo")
                            .width(66.0)
                            .selected_text("标准")
                            .show_ui(ui, |ui| {
                                for &m in list {
                                    if ui
                                        .selectable_value(&mut self.input.m, m, format!("{m}"))
                                        .changed()
                                    {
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
                    ui.horizontal(|ui| {
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.alpha_deg)
                                    .range(15.0..=50.0)
                                    .speed(0.5)
                                    .fixed_decimals(1),
                            )
                            .changed();
                        for &a in &[30.0, 37.5, 45.0] {
                            if ui.small_button(format!("{a}°")).clicked() {
                                self.input.alpha_deg = a;
                                changed = true;
                            }
                        }
                    });
                    ui.end_row();

                    ui.label("齿根形式");
                    ui.horizontal(|ui| {
                        changed |= ui
                            .radio_value(&mut self.input.root_form, RootForm::Flat, "平齿根")
                            .changed();
                        changed |= ui
                            .radio_value(&mut self.input.root_form, RootForm::Fillet, "圆齿根")
                            .changed();
                    });
                    ui.end_row();

                    ui.label("变位系数 x");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.x)
                                .range(-1.0..=1.0)
                                .speed(0.01)
                                .fixed_decimals(4),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("附加齿隙系数");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.backlash_factor)
                                .range(-0.2..=0.5)
                                .speed(0.005)
                                .fixed_decimals(4),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("配合长度 L (mm)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.fit_length)
                                .range(1.0..=1000.0)
                                .speed(1.0)
                                .fixed_decimals(1),
                        )
                        .changed();
                    ui.end_row();
                });
        });

        section_box_styled(ui, accent, fill, stroke, "公差等级与配合类别", |ui| {
            egui::Grid::new("grid_fit")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("公差等级 (4~7)");
                    changed |= ui
                        .add(egui::Slider::new(&mut self.input.tol_grade, 4..=7))
                        .changed();
                    ui.end_row();

                    if self.input.standard != SplineStandard::Jaso {
                        ui.label("外花键配合类别");
                        egui::ComboBox::from_id_salt("ext_fit")
                            .width(150.0)
                            .selected_text(self.input.ext_fit.label())
                            .show_ui(ui, |ui| {
                                for &f in ExtFitClass::ALL {
                                    if ui
                                        .selectable_value(&mut self.input.ext_fit, f, f.label())
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                        ui.end_row();
                        if self.input.standard == SplineStandard::Gb3478_2008 {
                            ui.label("Fr 跳动等级 (B.1)");
                            egui::ComboBox::from_id_salt("fr_grade_b1")
                                .width(100.0)
                                .selected_text(self.input.fr_grade.label())
                                .show_ui(ui, |ui| {
                                    for &fg in FrGrade::ALL {
                                        if ui
                                            .selectable_value(&mut self.input.fr_grade, fg, fg.label())
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                            ui.end_row();
                        }
                    } else {
                        ui.label("JASO 配合类别");
                        egui::ComboBox::from_id_salt("jaso_fit")
                            .width(136.0)
                            .selected_text(self.input.jaso_fit.label())
                            .show_ui(ui, |ui| {
                                for &f in JasoFitClass::ALL {
                                    if ui
                                        .selectable_value(&mut self.input.jaso_fit, f, f.label())
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                        ui.end_row();
                    }
                });
            ui.add_space(4.0);
            if self.input.standard == SplineStandard::Gb3478_2008 {
                changed |= ui
                    .checkbox(
                        &mut self.input.use_std_lambda_len,
                        "按表 7~21 基准长度 (g = D/2) 计算 λ",
                    )
                    .changed();
            }
            changed |= ui
                .checkbox(&mut self.input.manual_spline_dev, "手动输入 Fp / Fα(ff) / Fβ 与 T (mm)")
                .changed();
            if self.input.manual_spline_dev {
                egui::Grid::new("grid_spline_manual_dev")
                    .num_columns(2)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("齿距累积 Fp");
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.manual_fp_mm).range(0.0..=2.0).speed(0.005).fixed_decimals(3))
                            .changed();
                        ui.end_row();
                        ui.label("齿廓偏差 ff");
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.manual_ff_mm).range(0.0..=2.0).speed(0.005).fixed_decimals(3))
                            .changed();
                        ui.end_row();
                        ui.label("齿向偏差 Fβ");
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.manual_fbeta_mm).range(0.0..=2.0).speed(0.002).fixed_decimals(3))
                            .changed();
                        ui.end_row();
                        ui.label("加工公差 T");
                        changed |= ui
                            .add(egui::DragValue::new(&mut self.input.manual_t_mm).range(0.0..=2.0).speed(0.005).fixed_decimals(3))
                            .changed();
                        ui.end_row();
                    });
            }
        });

        section_box_styled(ui, accent, fill, stroke, "承载能力与材料参数", |ui| {
            ui.horizontal(|ui| {
                changed |= ui
                    .radio_value(&mut self.input.load_mode, LoadInputMode::Torque, "扭矩")
                    .changed();
                changed |= ui
                    .radio_value(
                        &mut self.input.load_mode,
                        LoadInputMode::PowerSpeed,
                        "功率/转速",
                    )
                    .changed();
            });
            egui::Grid::new("grid_load")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    if self.input.load_mode == LoadInputMode::Torque {
                        ui.label("传递扭矩 T (N·m)");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.torque_nm)
                                    .range(0.0..=1_000_000.0)
                                    .speed(5.0)
                                    .fixed_decimals(1),
                            )
                            .changed();
                        ui.end_row();
                    } else {
                        ui.label("传递功率 P (kW)");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.power_kw)
                                    .range(0.0..=10000.0)
                                    .speed(0.5)
                                    .fixed_decimals(2),
                            )
                            .changed();
                        ui.end_row();
                    }
                    ui.label("转速 n (r/min)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.speed_rpm)
                                .range(1.0..=30000.0)
                                .speed(10.0)
                                .fixed_decimals(1),
                        )
                        .changed();
                    ui.end_row();
                    ui.label("使用系数 KA");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.ka)
                                .range(0.8..=4.0)
                                .speed(0.05)
                                .fixed_decimals(2),
                        )
                        .changed();
                    ui.end_row();
                    ui.label("分布不均系数 Km");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.km)
                                .range(0.8..=3.0)
                                .speed(0.05)
                                .fixed_decimals(2),
                        )
                        .changed();
                    ui.end_row();
                    ui.label("齿间分配系数 Kα");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.k_alpha)
                                .range(0.8..=2.5)
                                .speed(0.05)
                                .fixed_decimals(2),
                        )
                        .changed();
                    ui.end_row();
                    ui.label("抗拉强度 σb (MPa)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.sigma_b_mpa)
                                .range(100.0..=2500.0)
                                .speed(10.0)
                                .fixed_decimals(0),
                        )
                        .changed();
                    ui.end_row();
                    ui.label("屈服强度 σs (MPa)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.sigma_s_mpa)
                                .range(100.0..=2200.0)
                                .speed(10.0)
                                .fixed_decimals(0),
                        )
                        .changed();
                    ui.end_row();
                });
            changed |= ui
                .checkbox(&mut self.input.is_sliding_under_load, "载荷下滑动配合")
                .changed();
        });

        changed
    }

    fn kpi_row(&self, ui: &mut egui::Ui, cards: &[(&str, String, String)]) {
        if cards.is_empty() {
            return;
        }
        let gap = 8.0_f32;
        let avail = ui.available_width().max(240.0);
        let min_card_w = 148.0_f32;
        let max_cols = ((avail + gap) / (min_card_w + gap)).floor() as usize;
        let cols = max_cols.max(1).min(cards.len());
        let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(120.0);

        for chunk in cards.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (title, value, sub) in chunk {
                    self.kpi_card(ui, card_w, title, value, sub);
                }
            });
            ui.add_space(gap);
        }
    }

    fn kpi_card(&self, ui: &mut egui::Ui, width: f32, title: &str, value: &str, sub: &str) {
        let inner_w = (width - 20.0).max(96.0);
        egui::Frame::new()
            .fill(self.card_fill())
            .stroke(self.card_stroke())
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(title).size(11.5).color(self.muted_text()));
                    ui.label(RichText::new(value).size(17.5).strong().color(self.accent()));
                    ui.label(RichText::new(sub).size(11.0).color(self.muted_text()));
                });
            });
    }

    fn draw_tab_geometry(&self, ui: &mut egui::Ui, res: &SplineResult) {
        let accent = self.accent();
        let fill = self.card_fill();
        let stroke = self.card_stroke();

        self.kpi_row(
            ui,
            &[
                (
                    "分度圆直径 D",
                    format!("{:.3} mm", res.d),
                    format!("基圆 Db = {:.3} mm", res.db),
                ),
                (
                    "内 / 外大径",
                    format!("{:.2} / {:.2}", res.dei, res.dee),
                    "Dei / Dee (mm)".into(),
                ),
                (
                    "最小作用齿隙",
                    format!("{:+.1} µm", res.cv_min_um),
                    format!("最大实际 {:+.1} µm", res.cv_max_um),
                ),
                (
                    "总公差 T+λ",
                    format!("{:.3} mm", res.total_tol_mm),
                    format!("esv = {:+.0} µm", res.esv_um),
                ),
                (
                    "强度校核",
                    if res.strength.crush_ok && res.strength.shear_ok {
                        "合格"
                    } else {
                        "需复核"
                    }
                    .into(),
                    format!("挤压 SF={:.2}", res.strength.crush_sf),
                ),
            ],
        );
        ui.add_space(4.0);

        // 标记代号栏
        section_box_styled(ui, accent, fill, stroke, "花键标准标记", |ui| {
            ui.label(RichText::new(format!("花键副：{}", res.designation_pair)).monospace());
            ui.label(RichText::new(format!("内花键：{}", res.designation_int)).monospace());
            ui.label(RichText::new(format!("外花键：{}", res.designation_ext)).monospace());
        });

        // 告警提示
        for w in &res.warnings {
            egui::Frame::new()
                .fill(Color32::from_rgb(255, 251, 235))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!("[注意] {w}"))
                            .size(12.5)
                            .color(Color32::from_rgb(146, 64, 14)),
                    );
                });
            ui.add_space(4.0);
        }

        // 内/外花键对照表
        section_box_styled(ui, accent, fill, stroke, "内 / 外花键几何尺寸与极限偏差", |ui| {
            egui::Grid::new("tbl_spline_geom")
                .num_columns(4)
                .striped(true)
                .spacing([28.0, 5.5])
                .show(ui, |ui| {
                    ui.label(RichText::new("项目名称").strong());
                    ui.label(RichText::new("内花键 (INT)").strong());
                    ui.label(RichText::new("外花键 (EXT)").strong());
                    ui.label(RichText::new("单位 / 说明").strong());
                    ui.end_row();

                    let is_2008 = res.standard == SplineStandard::Gb3478_2008;
                    let rows: Vec<(&str, String, String, String)> = vec![
                        ("分度圆直径 D", format!("{:.4}", res.d), format!("{:.4}", res.d), "mm".into()),
                        ("基圆直径 Db", format!("{:.4}", res.db), format!("{:.4}", res.db), "mm".into()),
                        ("分度圆齿距 p / 裕度 CF", format!("{:.4} / {:.3}", res.p, res.cf_mm), format!("{:.4} / {:.3}", res.p, res.cf_mm), "mm (CF = 0.1m)".into()),
                        (
                            "大径 Dei / Dee",
                            if is_2008 { format!("{:.3} ~ {:.3}", res.dei, res.dei_max) } else { format!("{:.4}", res.dei) },
                            if is_2008 { format!("{:.3} ~ {:.3}", res.dee_min, res.dee) } else { format!("{:.4}", res.dee) },
                            if is_2008 { format!("内 IT12 / 外 IT{}", res.dii_it_grade) } else { "mm".into() },
                        ),
                        (
                            "小径 Dii / Die",
                            if is_2008 { format!("{:.3} ~ {:.3}", res.dii, res.dii_max) } else { format!("{:.4}", res.dii) },
                            if is_2008 { format!("{:.3} ~ {:.3}", res.die_min, res.die) } else { format!("{:.4}", res.die) },
                            if is_2008 { format!("内 H{} / 外 IT12", res.dii_it_grade) } else { "mm".into() },
                        ),
                        ("渐开线边界圆", format!("{:.3}", res.dfei_max), format!("{:.3}", res.dfee_min), "DFi min / DFe max (表 3)".into()),
                        ("齿根最小圆弧半径", format!("{:.3}", res.ri_min_mm), format!("{:.3}", res.re_min_mm), "Ri min / Re min (图 2/表 26)".into()),
                        ("基本齿槽宽 E / 齿厚 S", format!("{:.4}", res.e_basic), format!("{:.4}", res.s_basic), "mm".into()),
                        ("作用极限 Ev min / Sv max", format!("{:.4}", res.ev_min), format!("{:.4}", res.sv_max), "通端综合量规".into()),
                        ("作用极限 Ev max / Sv min", format!("{:.4}", res.ev_max), format!("{:.4}", res.sv_min), "止端综合量规".into()),
                        ("实际最小 E min / 最大 S max", format!("{:.4}", res.e_min), format!("{:.4}", res.s_max), "含 λ（对应 Mi_min / Me_max）".into()),
                        ("实际最大 E max / 最小 S min", format!("{:.4}", res.e_max), format!("{:.4}", res.s_min), "含 T+λ（对应 Mi_max / Me_min）".into()),
                        (
                            "综合偏差 λ (0.6√Σ²)",
                            format!("{:.4}", res.lambda_mm),
                            format!("{:.4}", res.lambda_mm),
                            if self.input.manual_spline_dev {
                                "按手动 Fp/Fα/Fβ 计算".into()
                            } else if is_2008 {
                                if self.input.use_std_lambda_len { "GB/T 3478.1-2008 (g=D/2)".into() } else { "GB/T 3478.1-2008 (g=L)".into() }
                            } else {
                                "GB/T 3478.1-1995 近似".into()
                            },
                        ),
                        ("单项 Fp / Fα / Fβ(λ)", format!("{:.3}/{:.3}/{:.3}", res.fp_mm, res.ff_mm, res.fbeta_mm), format!("{:.3}/{:.3}/{:.3}", res.fp_mm, res.ff_mm, res.fbeta_mm), "mm".into()),
                        ("实际长度 Fβ(L) / 表 22", format!("{:.3} / {:.3}", res.fbeta_actual_mm, res.fbeta_table22_um / 1000.0), format!("{:.3} / {:.3}", res.fbeta_actual_mm, res.fbeta_table22_um / 1000.0), "mm (按配合长度 L)".into()),
                        ("加工公差 T / 总公差 T+λ", format!("{:.4} / {:.4}", res.mach_tol_mm, res.total_tol_mm), format!("{:.4} / {:.4}", res.mach_tol_mm, res.total_tol_mm), "mm".into()),
                        (
                            if is_2008 { "表 B.1 Fr 跳动公差" } else { "原库 Fr 查表值" },
                            if is_2008 { format!("{:.3}", res.fr_b1_um as f64 / 1000.0) } else { format!("{:.3}", res.fr_table_val_mm) },
                            if is_2008 { format!("{:.3}", res.fr_b1_um as f64 / 1000.0) } else { format!("{:.3}", res.fr_table_val_mm) },
                            if is_2008 { format!("{} ({} µm)", self.input.fr_grade.label(), res.fr_b1_um) } else { "来自 datahj.xdb".into() },
                        ),
                        (
                            if is_2008 { "表 23 esv [d/e/f/h/js/k]" } else { "原库 esv [d/e/f]" },
                            "-".into(),
                            if is_2008 {
                                format!("{}/{}/{}/{}/±{}/+{}", res.esv_2008_row[0], res.esv_2008_row[1], res.esv_2008_row[2], res.esv_2008_row[3], res.esv_2008_row[4], res.esv_2008_row[5])
                            } else {
                                format!("{}/{}/{}", res.esv_table_ref[0], res.esv_table_ref[1], res.esv_table_ref[2])
                            },
                            if is_2008 { "µm (js 实际按 ±(T+λ)/2)".into() } else { "µm (datahj.xdb)".into() },
                        ),
                    ];
                    for (n, v1, v2, note) in rows {
                        ui.label(n);
                        ui.label(RichText::new(v1).monospace());
                        ui.label(RichText::new(v2).monospace());
                        ui.label(RichText::new(note).small().color(self.muted_text()));
                        ui.end_row();
                    }
                });
        });
    }

    fn draw_tab_measurement(&mut self, ui: &mut egui::Ui, res: &SplineResult) -> bool {
        let mut changed = false;
        let accent = self.accent();
        let fill = self.card_fill();
        let stroke = self.card_stroke();

        section_box_styled(ui, accent, fill, stroke, "自定义量棒直径与跨测齿数", |ui| {
            ui.horizontal_wrapped(|ui| {
                changed |= ui
                    .checkbox(&mut self.custom_pin_int_on, "自定义内量棒 d_re:")
                    .changed();
                if self.custom_pin_int_on {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.custom_pin_int_val)
                                .range(0.3..=50.0)
                                .speed(0.05)
                                .fixed_decimals(3),
                        )
                        .changed();
                } else {
                    self.custom_pin_int_val = res.pin_int_rec;
                }
                ui.add_space(16.0);
                changed |= ui
                    .checkbox(&mut self.custom_pin_ext_on, "自定义外量棒 d_re:")
                    .changed();
                if self.custom_pin_ext_on {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.custom_pin_ext_val)
                                .range(0.3..=50.0)
                                .speed(0.05)
                                .fixed_decimals(3),
                        )
                        .changed();
                } else {
                    self.custom_pin_ext_val = res.pin_ext_rec;
                }
                ui.add_space(16.0);
                changed |= ui.checkbox(&mut self.custom_k_on, "自定义 k:").changed();
                if self.custom_k_on {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.custom_k_val)
                                .range(1..=res.z.saturating_sub(1).max(1)),
                        )
                        .changed();
                } else {
                    self.custom_k_val = res.k_span;
                }
            });
        });

        section_box_styled(ui, accent, fill, stroke, "量棒距 (Mi / Me) 与公法线长度 (Wk)", |ui| {
            egui::Grid::new("tbl_meas")
                .num_columns(5)
                .striped(true)
                .spacing([24.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("测量项目").strong());
                    ui.label(RichText::new("量棒 / k").strong());
                    ui.label(RichText::new("基本值").strong());
                    ui.label(RichText::new("最小极限").strong());
                    ui.label(RichText::new("最大极限").strong());
                    ui.end_row();

                    ui.label("内花键棒间距 Mi (mm)");
                    ui.label(RichText::new(format!("d={:.3}", res.pin_int)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.mi_basic)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.mi_min)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.mi_max)).monospace());
                    ui.end_row();

                    ui.label("外花键跨棒距 Me (mm)");
                    ui.label(RichText::new(format!("d={:.3}", res.pin_ext)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.me_basic)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.me_min)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.me_max)).monospace());
                    ui.end_row();

                    ui.label("外花键公法线 Wk (mm)");
                    ui.label(RichText::new(format!("k={}", res.k_span)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.wk_basic)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.wk_min)).monospace());
                    ui.label(RichText::new(format!("{:.4}", res.wk_max)).monospace());
                    ui.end_row();
                });
            ui.add_space(6.0);
            if let (Some(di), Some(de)) = (res.pin_int_formula_mm, res.pin_ext_formula_mm) {
                ui.label(
                    RichText::new(format!(
                        "2008 附录 C 公式理论量棒：D'Ri = {di:.3} mm（推荐 {:.2} mm） | D'Re = {de:.3} mm（推荐 {:.2} mm）",
                        res.pin_int_rec, res.pin_ext_rec
                    ))
                    .size(12.0)
                    .color(accent),
                );
            }
            ui.label(
                RichText::new(format!(
                    "灵敏度系数：内花键 dMi/dE ≈ {:.3} | 外花键 dMe/dS ≈ {:.3} | 邻档公法线 W(k-1)={} / W(k+1)={:.4} mm",
                    res.mi_coeff_k,
                    res.me_coeff_k,
                    res.wk_prev.map_or("-".into(), |v| format!("{v:.4}")),
                    res.wk_next
                ))
                .size(12.0)
                .color(self.muted_text()),
            );
        });

        // JASO 原始查表数据
        if let Some(row) = res.jaso_row {
            section_box_styled(
                ui,
                accent,
                fill,
                stroke,
                "JASO 日本汽车花键原始偏差表 (datahj.xdb)",
                |ui| {
                    ui.label(format!(
                        "当前查询：m={:.2} mm, z={} | 内花键棒间距偏差 Emm = {}",
                        res.m, res.z, row.emm
                    ));
                    ui.add_space(4.0);
                    egui::Grid::new("tbl_jaso")
                        .num_columns(5)
                        .striped(true)
                        .spacing([22.0, 5.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("配合类别").strong());
                            ui.label(RichText::new("a").strong());
                            ui.label(RichText::new("b").strong());
                            ui.label(RichText::new("c").strong());
                            ui.label(RichText::new("d").strong());
                            ui.end_row();

                            ui.label("外花键跨棒距 Em");
                            ui.label(RichText::new(row.ema).monospace());
                            ui.label(RichText::new(row.emb).monospace());
                            ui.label(RichText::new(row.emc).monospace());
                            ui.label(RichText::new(row.emd).monospace());
                            ui.end_row();

                            ui.label("外花键公法线 Ew");
                            ui.label(RichText::new(row.ewa).monospace());
                            ui.label(RichText::new(row.ewb).monospace());
                            ui.label(RichText::new(row.ewc).monospace());
                            ui.label(RichText::new(row.ewd).monospace());
                            ui.end_row();
                        });
                    if let (Some(em), Some(ew)) = (&res.jaso_em_selected, &res.jaso_ew_selected) {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("当前所选档位：Em = {em}    Ew = {ew}"))
                                .strong()
                                .color(accent),
                        );
                    }
                },
            );
        }

        changed
    }

    fn draw_tab_strength(&self, ui: &mut egui::Ui, res: &SplineResult) {
        let accent = self.accent();
        let fill = self.card_fill();
        let stroke = self.card_stroke();
        let st = &res.strength;

        self.kpi_row(
            ui,
            &[
                (
                    "挤压应力 σp",
                    format!("{:.1} MPa", st.crush_stress_mpa),
                    format!("许用 {:.1} MPa", st.allow_crush_mpa),
                ),
                (
                    "剪切应力 τ",
                    format!("{:.1} MPa", st.shear_stress_mpa),
                    format!("许用 {:.1} MPa", st.allow_shear_mpa),
                ),
                (
                    "扭转切应力 τt",
                    format!("{:.1} MPa", st.torsion_stress_mpa),
                    "按外花键小径 Die".into(),
                ),
                (
                    "有效接触齿高 hw",
                    format!("{:.3} mm", st.contact_height_mm),
                    format!("扭矩 {:.1} N·m", st.torque_nm),
                ),
            ],
        );
        ui.add_space(4.0);

        section_box_styled(ui, accent, fill, stroke, "强度校核结论", |ui| {
            ui.horizontal(|ui| {
                badge(ui, "齿面挤压", st.crush_ok);
                badge(ui, "齿根剪切", st.shear_ok);
            });
            ui.add_space(6.0);
            ui.label(format!("• 挤压安全系数 SF_p = {:.2}（σp = 2000·T·K / (D·z·L·hw)）", st.crush_sf));
            ui.label(format!("• 剪切安全系数 SF_s = {:.2}（τ = 2000·T·K / (D·z·L·S)）", st.shear_sf));
            ui.label(format!("• 传递功率 P = {:.2} kW，转速 n = {:.1} r/min", st.power_kw, st.speed_rpm));
            ui.label(
                RichText::new("注：许用值按材料屈服强度 σs 与是否载荷下滑动估算，重载或高频疲劳工况建议进一步做有限元与磨损校核。")
                    .size(12.0)
                    .color(self.muted_text()),
            );
        });
    }

    fn draw_tab_diagram(&self, ui: &mut egui::Ui, res: &SplineResult) {
        let accent = self.accent();
        let fill = self.card_fill();
        let stroke = self.card_stroke();

        section_box_styled(ui, accent, fill, stroke, "内外花键啮合截面简图（按真实比例）", |ui| {
            let desired = Vec2::new(ui.available_width().max(460.0), 430.0);
            let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
            self.draw_spline_diagram(ui.painter(), rect, res);
            ui.add_space(4.0);
            ui.label(
                RichText::new("图例：蓝实线=外花键齿廓  绿实线=内花键齿廓  橙圆=分度圆 D  灰细圆=基圆 Db")
                    .size(11.5)
                    .color(self.muted_text()),
            );
        });
    }

    fn draw_spline_diagram(&self, painter: &egui::Painter, rect: Rect, res: &SplineResult) {
        let bg = if self.dark_mode {
            Color32::from_rgb(28, 32, 40)
        } else {
            Color32::WHITE
        };
        painter.rect_filled(rect, CornerRadius::same(6), bg);
        painter.rect_stroke(
            rect,
            CornerRadius::same(6),
            self.card_stroke(),
            egui::StrokeKind::Inside,
        );

        let inner = rect.shrink(34.0);
        let r_dei = (res.dei * 0.5) as f32;
        let r_dii = (res.dii * 0.5) as f32;
        let r_dee = (res.dee * 0.5) as f32;
        let r_die = (res.die * 0.5) as f32;
        let r_d = (res.d * 0.5) as f32;
        let r_db = (res.db * 0.5) as f32;

        let scale = (inner.width().min(inner.height()) * 0.48) / r_dei.max(1.0);
        let c = inner.center();

        let c_ext = Color32::from_rgb(37, 99, 235);
        let c_int = Color32::from_rgb(22, 163, 74);
        let c_pitch = Color32::from_rgb(217, 119, 6);
        let c_base = Color32::from_rgba_unmultiplied(120, 130, 145, 135);

        let draw_teeth = |r_out: f32, r_in: f32, phase: f32, col: Color32| {
            let step = TAU / res.z as f32;
            let mut pts = Vec::with_capacity(res.z as usize * 5 + 1);
            for i in 0..res.z {
                let a0 = phase + i as f32 * step;
                for (ang, rad) in [
                    (a0, r_in),
                    (a0 + step * 0.17, r_in),
                    (a0 + step * 0.30, r_out),
                    (a0 + step * 0.62, r_out),
                    (a0 + step * 0.75, r_in),
                ] {
                    pts.push(Pos2::new(
                        c.x + ang.cos() * rad * scale,
                        c.y + ang.sin() * rad * scale,
                    ));
                }
            }
            if let Some(&first) = pts.first() {
                pts.push(first);
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.3_f32, col)));
        };

        // 外花键（内圈）
        draw_teeth(r_dee, r_die, 0.0, c_ext);
        // 内花键（外圈，齿槽对齿尖）
        draw_teeth(r_dei, r_dii, 0.0, c_int);

        painter.circle_stroke(c, r_d * scale, Stroke::new(1.0_f32, c_pitch));
        painter.circle_stroke(c, r_db * scale, Stroke::new(0.9_f32, c_base));
        painter.circle_filled(c, 3.0, self.accent());

        // 十字中心线
        let axis_c = Color32::from_rgba_unmultiplied(140, 150, 165, 110);
        let len = r_dei * scale + 16.0;
        painter.line_segment([c - Vec2::new(len, 0.0), c + Vec2::new(len, 0.0)], Stroke::new(1.0_f32, axis_c));
        painter.line_segment([c - Vec2::new(0.0, len), c + Vec2::new(0.0, len)], Stroke::new(1.0_f32, axis_c));

        let text_col = if self.dark_mode { Color32::WHITE } else { Color32::from_rgb(30, 41, 59) };
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.top() + 12.0),
            egui::Align2::LEFT_TOP,
            format!("D={:.2}  Dei={:.2}  Dee={:.2}  Dii={:.2}  Die={:.2} mm", res.d, res.dei, res.dee, res.dii, res.die),
            FontId::proportional(11.5),
            text_col,
        );
    }

    fn draw_tab_report(&mut self, ui: &mut egui::Ui, res: &SplineResult) {
        ui.horizontal(|ui| {
            ui.label("内花键图号:");
            ui.add(egui::TextEdit::singleline(&mut self.input.int_drawing_no).desired_width(140.0));
            ui.label("外花键图号:");
            ui.add(egui::TextEdit::singleline(&mut self.input.ext_drawing_no).desired_width(140.0));
        });
        ui.add_space(6.0);

        let mut text = report::generate_text_report(&self.input, res);
        ui.horizontal(|ui| {
            if ui.button("复制报告文本").clicked() {
                ui.ctx().copy_text(text.clone());
                self.status_msg = Some(("已复制花键计算报告到剪贴板".into(), false));
            }
            if ui.button("导出 TXT 报告").clicked() {
                if let Some(path) = pick_save_path("渐开线花键计算报告.txt", "txt") {
                    match std::fs::write(&path, &text) {
                        Ok(_) => self.status_msg = Some((format!("已保存：{}", path.display()), false)),
                        Err(e) => self.status_msg = Some((format!("保存失败：{e}"), true)),
                    }
                }
            }
            if ui.button("导出 CSV 表格").clicked() {
                if let Some(path) = pick_save_path("渐开线花键计算结果.csv", "csv") {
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
            egui::TextEdit::multiline(&mut text)
                .font(egui::TextStyle::Monospace)
                .desired_width(f32::INFINITY)
                .desired_rows(30)
                .interactive(true),
        );
    }
}

fn section_box_styled(
    ui: &mut egui::Ui,
    accent: Color32,
    fill: Color32,
    stroke: Stroke,
    title: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).strong().size(13.5).color(accent));
            ui.add_space(4.0);
            body(ui);
        });
    ui.add_space(8.0);
}

fn badge(ui: &mut egui::Ui, label: &str, ok: bool) {
    status_badge(ui, label, ok, "合格", "超限");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_tabs_and_presets_render_without_panic() {
        let ctx = egui::Context::default();
        crate::ui_common::install_chinese_fonts(&ctx);
        crate::ui_common::apply_theme(&ctx, false);

        let mut app = SplineApp::new();
        for p in [
            SplineInput::default(),
            SplineInput {
                standard: SplineStandard::Jaso,
                m: 1.5,
                z: 22,
                alpha_deg: 30.0,
                root_form: RootForm::Fillet,
                jaso_fit: JasoFitClass::B,
                ..SplineInput::default()
            },
            SplineInput {
                standard: SplineStandard::Gb3478_1995,
                m: 1.0,
                z: 24,
                alpha_deg: 45.0,
                root_form: RootForm::Fillet,
                ..SplineInput::default()
            },
        ] {
            app.input = p;
            app.recalculate();
            let res = app.last_result.clone().unwrap();
            for tab in [Tab::Geometry, Tab::Measurement, Tab::Strength, Tab::Diagram, Tab::Report] {
                app.active_tab = tab;
                let mut raw = egui::RawInput::default();
                raw.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 840.0)));
                let out = ctx.run(raw, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| match app.active_tab {
                        Tab::Geometry => app.draw_tab_geometry(ui, &res),
                        Tab::Measurement => { let _ = app.draw_tab_measurement(ui, &res); }
                        Tab::Strength => app.draw_tab_strength(ui, &res),
                        Tab::Diagram => app.draw_tab_diagram(ui, &res),
                        Tab::Report => app.draw_tab_report(ui, &res),
                    });
                });
                assert!(!out.shapes.is_empty());
            }
        }
    }
}
