//! 原生桌面 GUI（eframe / egui）：参数输入面板、5 大结果分页签、实时矢量啮合简图与导出功能。

use std::f32::consts::TAU;

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Rect, RichText, ScrollArea, Stroke, Vec2,
};

use crate::gear::calc::{
    self, ForceInputMode, GearInput, GearResult, HelixHand, MeshType, RotationDir, ShiftMode,
    WarningLevel, STANDARD_MODULES, STANDARD_MODULES_S2,
};
use crate::gear::gb10095::{
    self, AccuracyInput, AccuracyResult, AccuracyStandard, ToothThicknessCode, ToothToleranceCode,
};
use crate::gear::report;
use crate::ui_common::{
    pick_save_path, req_label, required_legend, required_scope, section_box_raw, sidebar_frame,
    status_badge, sub_tab_button, Palette,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    AllScroll,
    Geometry,
    Measurement,
    Accuracy,
    ForceAndPlot,
    Report,
}

impl Tab {
    fn label(self, std: AccuracyStandard) -> &'static str {
        match self {
            Tab::AllScroll => "全部总览",
            Tab::Geometry => "几何总览",
            Tab::Measurement => "测量与修形",
            Tab::Accuracy => match std {
                AccuracyStandard::Gb10095_1988 => "精度公差 (GB 10095-88)",
                AccuracyStandard::Gb10095_2022 => "精度公差 (GB/T 10095.1-2022)",
            },
            Tab::ForceAndPlot => "作用力与啮合图",
            Tab::Report => "计算报告与导出",
        }
    }
}

pub struct GearApp {
    pub input: GearInput,
    pub acc_input: AccuracyInput,
    active_tab: Tab,
    dark_mode: bool,
    custom_k1_enabled: bool,
    custom_k1_val: u32,
    custom_k2_enabled: bool,
    custom_k2_val: u32,
    custom_pin1_enabled: bool,
    custom_pin1_val: f64,
    custom_pin2_enabled: bool,
    custom_pin2_val: f64,
    status_msg: Option<(String, bool)>,
    pub last_result: Result<GearResult, String>,
    pub last_acc: Option<AccuracyResult>,
}

impl GearApp {
    pub fn new() -> Self {
        let mut app = Self {
            input: GearInput::default(),
            acc_input: AccuracyInput::default(),
            active_tab: Tab::AllScroll,
            dark_mode: false,
            custom_k1_enabled: false,
            custom_k1_val: 3,
            custom_k2_enabled: false,
            custom_k2_val: 6,
            custom_pin1_enabled: false,
            custom_pin1_val: 6.91,
            custom_pin2_enabled: false,
            custom_pin2_val: 6.91,
            status_msg: None,
            last_result: Err("正在初始化...".into()),
            last_acc: None,
        };
        app.recalculate();
        app
    }

    pub fn load_state(&mut self, input: GearInput, acc: AccuracyInput) {
        self.custom_k1_enabled = input.custom_k1.is_some();
        if let Some(k) = input.custom_k1 {
            self.custom_k1_val = k;
        }
        self.custom_k2_enabled = input.custom_k2.is_some();
        if let Some(k) = input.custom_k2 {
            self.custom_k2_val = k;
        }
        self.custom_pin1_enabled = input.pin_d1.is_some();
        if let Some(p) = input.pin_d1 {
            self.custom_pin1_val = p;
        }
        self.custom_pin2_enabled = input.pin_d2.is_some();
        if let Some(p) = input.pin_d2 {
            self.custom_pin2_val = p;
        }
        self.input = input;
        self.acc_input = acc;
        self.recalculate();
    }

    pub fn summary_text(&self) -> String {
        match &self.last_result {
            Ok(res) => format!(
                "{} | mn={:.2} z={}/{} β={:.1}° | a'={:.3}",
                res.mesh_type.label(),
                res.mn,
                res.g1.z,
                res.g2.z,
                res.beta_deg,
                res.a_prime
            ),
            Err(_) => format!(
                "{} | mn={:.2} z={}/{}",
                self.input.mesh_type.label(),
                self.input.mn,
                self.input.z1,
                self.input.z2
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
                    "渐开线圆柱齿轮 | {} | a' = {:.3} mm | u = {:.3} | εy = {:.3} | 告警 {} 条",
                    res.mesh_type.label(),
                    res.a_prime,
                    res.ratio_u,
                    res.eps_gamma,
                    res.warnings.len()
                ),
                false,
            ),
            Err(err) => (format!("参数错误：{err}"), true),
        }
    }

    pub fn show_body(&mut self, ctx: &egui::Context, dark: bool) {
        self.dark_mode = dark;
        let mut changed = false;

        egui::SidePanel::left("gear_inputs")
            .frame(sidebar_frame(dark))
            .resizable(true)
            .default_width(340.0)
            .width_range(295.0..=440.0)
            .show(ctx, |ui| {
                ui.push_id("gear_left_scroll", |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        changed |= self.draw_input_panel(ui);
                    });
                });
            });

        if changed {
            self.recalculate();
        }

        let tab_accent = self.accent();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.push_id("gear_center_panel", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    for tab in [
                        Tab::AllScroll,
                        Tab::Geometry,
                        Tab::Measurement,
                        Tab::Accuracy,
                        Tab::ForceAndPlot,
                        Tab::Report,
                    ] {
                        let selected = self.active_tab == tab;
                        if sub_tab_button(
                            ui,
                            selected,
                            tab.label(self.acc_input.standard),
                            tab_accent,
                            dark,
                        )
                        .clicked()
                        {
                            self.active_tab = tab;
                        }
                    }
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                match (&self.last_result, &self.last_acc) {
                    (Ok(res), Some(acc)) => {
                        let res = res.clone();
                        let acc = acc.clone();
                        ScrollArea::vertical()
                            .id_salt("gear_main_result_scroll")
                            .show(ui, |ui| match self.active_tab {
                                Tab::AllScroll => {
                                    self.draw_tab_geometry(ui, &res, &acc);
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    if self.draw_tab_measurement(ui, &res) {
                                        self.recalculate();
                                    }
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    self.draw_tab_accuracy(ui, &acc);
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    self.draw_tab_force_and_plot(ui, &res);
                                }
                                Tab::Geometry => self.draw_tab_geometry(ui, &res, &acc),
                                Tab::Measurement => {
                                    if self.draw_tab_measurement(ui, &res) {
                                        self.recalculate();
                                    }
                                }
                                Tab::Accuracy => self.draw_tab_accuracy(ui, &acc),
                                Tab::ForceAndPlot => self.draw_tab_force_and_plot(ui, &res),
                                Tab::Report => self.draw_tab_report(ui, &res, &acc),
                            });
                    }
                    (Err(err), _) => {
                        ui.add_space(32.0);
                        egui::Frame::new()
                            .fill(Color32::from_rgb(254, 242, 242))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(248, 113, 113)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(16.0)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("当前输入无法形成有效齿轮副")
                                        .strong()
                                        .size(15.0)
                                        .color(Color32::from_rgb(153, 27, 27)),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(err)
                                        .size(13.5)
                                        .color(Color32::from_rgb(127, 29, 29)),
                                );
                            });
                    }
                    _ => {}
                }
            });
        });
    }

    fn recalculate(&mut self) {
        self.input.custom_k1 = if self.custom_k1_enabled {
            Some(self.custom_k1_val)
        } else {
            None
        };
        self.input.custom_k2 = if self.custom_k2_enabled {
            Some(self.custom_k2_val)
        } else {
            None
        };
        self.input.pin_d1 = if self.custom_pin1_enabled {
            Some(self.custom_pin1_val)
        } else {
            None
        };
        self.input.pin_d2 = if self.custom_pin2_enabled {
            Some(self.custom_pin2_val)
        } else {
            None
        };

        self.last_result = calc::calculate(&self.input);
        self.last_acc = self.last_result.as_ref().ok().map(|res| {
            gb10095::calculate_accuracy(
                res.mn,
                res.alpha_n_deg,
                res.a_prime,
                res.g1.d,
                res.g1.b,
                res.g2.d,
                res.g2.b,
                &self.acc_input,
            )
        });
    }

    fn accent(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(96, 165, 250)
        } else {
            Color32::from_rgb(28, 92, 166)
        }
    }

    fn card_fill(&self) -> Color32 {
        Palette::new(self.dark_mode, self.accent()).card_fill
    }

    fn card_stroke(&self) -> Stroke {
        Palette::new(self.dark_mode, self.accent()).card_stroke
    }

    fn muted_text(&self) -> Color32 {
        Palette::new(self.dark_mode, self.accent()).muted
    }
}

impl GearApp {
    fn draw_input_panel(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let accent = self.accent();
        let card_fill = self.card_fill();
        let card_stroke = self.card_stroke();

        let dark = self.dark_mode;
        ui.add_space(4.0);
        required_legend(ui, dark);
        // 1. 基本几何参数
        section_box_styled(ui, accent, card_fill, card_stroke, "基本几何参数", |ui| {
            ui.horizontal(|ui| {
                ui.label("啮合类型:");
                changed |= ui
                    .radio_value(&mut self.input.mesh_type, MeshType::External, "外啮合")
                    .changed();
                changed |= ui
                    .radio_value(&mut self.input.mesh_type, MeshType::Internal, "内啮合")
                    .changed();
            });
            ui.add_space(4.0);

            egui::Grid::new("grid_basic")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    req_label(ui, "法面模数 mn (mm)", dark);
                    ui.horizontal(|ui| {
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.input.mn)
                                    .range(0.5..=60.0)
                                    .speed(0.1)
                                    .fixed_decimals(3),
                            )
                            .changed()
                        });
                        egui::ComboBox::from_id_salt("mn_combo")
                            .width(68.0)
                            .selected_text("标准")
                            .show_ui(ui, |ui| {
                                ui.label(RichText::new("第一系列").small().weak());
                                for &m in STANDARD_MODULES {
                                    if ui
                                        .selectable_value(&mut self.input.mn, m, format!("{m}"))
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                                ui.separator();
                                ui.label(RichText::new("第二系列").small().weak());
                                for &m in STANDARD_MODULES_S2 {
                                    if ui
                                        .selectable_value(&mut self.input.mn, m, format!("{m}"))
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                    });
                    ui.end_row();

                    req_label(ui, "小齿轮齿数 z1", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(egui::DragValue::new(&mut self.input.z1).range(5..=500))
                            .changed()
                    });
                    ui.end_row();

                    req_label(ui, "大齿轮齿数 z2", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(egui::DragValue::new(&mut self.input.z2).range(5..=1000))
                            .changed()
                    });
                    ui.end_row();

                    ui.label("法面压力角 αn (°)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.alpha_n_deg)
                                .range(10.0..=35.0)
                                .speed(0.1)
                                .fixed_decimals(2),
                        )
                        .changed();
                    ui.end_row();

                    req_label(ui, "螺旋角 β (°)", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(
                            egui::DragValue::new(&mut self.input.beta_deg)
                                .range(0.0..=45.0)
                                .speed(0.2)
                                .fixed_decimals(2),
                        )
                        .changed()
                    });
                    ui.end_row();

                    ui.label("齿顶高系数 ha*");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.ha_star)
                                .range(0.5..=1.5)
                                .speed(0.05)
                                .fixed_decimals(2),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("顶隙系数 c*");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.c_star)
                                .range(0.0..=0.5)
                                .speed(0.05)
                                .fixed_decimals(2),
                        )
                        .changed();
                    ui.end_row();

                    req_label(ui, "小齿轮齿宽 b1 (mm)", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(
                            egui::DragValue::new(&mut self.input.b1)
                                .range(1.0..=1000.0)
                                .speed(1.0)
                                .fixed_decimals(1),
                        )
                        .changed()
                    });
                    ui.end_row();

                    req_label(ui, "大齿轮齿宽 b2 (mm)", dark);
                    changed |= required_scope(ui, dark, |ui| {
                        ui.add(
                            egui::DragValue::new(&mut self.input.b2)
                                .range(1.0..=1000.0)
                                .speed(1.0)
                                .fixed_decimals(1),
                        )
                        .changed()
                    });
                    ui.end_row();
                });

            if self.input.mesh_type == MeshType::Internal {
                ui.add_space(4.0);
                changed |= ui
                    .checkbox(&mut self.input.internal_reduce_ha, "内齿轮齿顶高系数减小 (防干涉)")
                    .changed();
            }
        });

        // 2. 变位与中心距
        section_box_styled(ui, accent, card_fill, card_stroke, "变位与中心距模式", |ui| {
            egui::ComboBox::from_id_salt("shift_mode")
                .width(240.0)
                .selected_text(self.input.shift_mode.label())
                .show_ui(ui, |ui| {
                    for mode in [
                        ShiftMode::ByCoefficients,
                        ShiftMode::ByCenterDistance,
                        ShiftMode::BySumAndX1,
                    ] {
                        if ui
                            .selectable_value(&mut self.input.shift_mode, mode, mode.label())
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
            ui.add_space(4.0);

            egui::Grid::new("grid_shift")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| match self.input.shift_mode {
                    ShiftMode::ByCoefficients => {
                        ui.label("小齿轮变位 x1");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.x1)
                                    .range(-1.5..=2.0)
                                    .speed(0.01)
                                    .fixed_decimals(4),
                            )
                            .changed();
                        ui.end_row();
                        ui.label("大齿轮变位 x2");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.x2)
                                    .range(-1.5..=2.0)
                                    .speed(0.01)
                                    .fixed_decimals(4),
                            )
                            .changed();
                        ui.end_row();
                    }
                    ShiftMode::ByCenterDistance => {
                        req_label(ui, "实际中心距 a' (mm)", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.input.a_prime_target)
                                    .range(1.0..=5000.0)
                                    .speed(0.2)
                                    .fixed_decimals(3),
                            )
                            .changed()
                        });
                        ui.end_row();
                        ui.label("自动分配 x1/x2");
                        changed |= ui.checkbox(&mut self.input.auto_split_x, "开启").changed();
                        ui.end_row();
                        if !self.input.auto_split_x {
                            req_label(ui, "指定小齿轮 x1", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(
                                    egui::DragValue::new(&mut self.input.x1)
                                        .range(-1.5..=2.0)
                                        .speed(0.01)
                                        .fixed_decimals(4),
                                )
                                .changed()
                            });
                            ui.end_row();
                        }
                    }
                    ShiftMode::BySumAndX1 => {
                        req_label(ui, "总变位系数 xΣ", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.input.x_sum_target)
                                    .range(-2.0..=3.0)
                                    .speed(0.01)
                                    .fixed_decimals(4),
                            )
                            .changed()
                        });
                        ui.end_row();
                        req_label(ui, "小齿轮变位 x1", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.input.x1)
                                    .range(-1.5..=2.0)
                                    .speed(0.01)
                                    .fixed_decimals(4),
                            )
                            .changed()
                        });
                        ui.end_row();
                    }
                });
        });

        // 3. 内齿轮插齿刀（仅内啮合）
        if self.input.mesh_type == MeshType::Internal {
            section_box_styled(ui, accent, card_fill, card_stroke, "内齿轮插齿刀校核", |ui| {
                changed |= ui
                    .checkbox(&mut self.input.shaper.enabled, "启用插齿刀干涉校核")
                    .changed();
                if self.input.shaper.enabled {
                    egui::Grid::new("grid_shaper")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("插齿刀齿数 z0");
                            changed |= ui
                                .add(egui::DragValue::new(&mut self.input.shaper.z0).range(6..=200))
                                .changed();
                            ui.end_row();
                            ui.label("插齿刀变位 x0");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut self.input.shaper.x0)
                                        .range(-1.0..=1.5)
                                        .speed(0.01)
                                        .fixed_decimals(3),
                                )
                                .changed();
                            ui.end_row();
                            ui.label("刀齿顶高系数 ha0*");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut self.input.shaper.ha0_star)
                                        .range(0.8..=1.5)
                                        .speed(0.05)
                                        .fixed_decimals(2),
                                )
                                .changed();
                            ui.end_row();
                        });
                }
            });
        }

        // 4. 修形与工况作用力
        section_box_styled(ui, accent, card_fill, card_stroke, "工况与轮齿作用力", |ui| {
            ui.horizontal(|ui| {
                changed |= ui
                    .radio_value(
                        &mut self.input.force_mode,
                        ForceInputMode::PowerAndSpeed,
                        "功率/转速",
                    )
                    .changed();
                changed |= ui
                    .radio_value(&mut self.input.force_mode, ForceInputMode::Torque, "扭矩")
                    .changed();
            });
            egui::Grid::new("grid_force")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    if self.input.force_mode == ForceInputMode::PowerAndSpeed {
                        ui.label("功率 P (kW)");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.power_kw)
                                    .range(0.0..=10000.0)
                                    .speed(0.5)
                                    .fixed_decimals(2),
                            )
                            .changed();
                        ui.end_row();
                    } else {
                        ui.label("小齿轮扭矩 T1 (N·m)");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.input.torque_t1_nm)
                                    .range(0.0..=1_000_000.0)
                                    .speed(1.0)
                                    .fixed_decimals(2),
                            )
                            .changed();
                        ui.end_row();
                    }
                    ui.label("小齿轮转速 n1 (r/min)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.input.speed_n1_rpm)
                                .range(1.0..=30000.0)
                                .speed(10.0)
                                .fixed_decimals(1),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("小齿轮旋向");
                    ui.horizontal(|ui| {
                        changed |= ui
                            .radio_value(&mut self.input.pinion_hand, HelixHand::Right, "右旋")
                            .changed();
                        changed |= ui
                            .radio_value(&mut self.input.pinion_hand, HelixHand::Left, "左旋")
                            .changed();
                    });
                    ui.end_row();

                    ui.label("小齿轮转向");
                    ui.horizontal(|ui| {
                        changed |= ui
                            .radio_value(&mut self.input.pinion_rot, RotationDir::CW, "顺")
                            .changed();
                        changed |= ui
                            .radio_value(&mut self.input.pinion_rot, RotationDir::CCW, "逆")
                            .changed();
                    });
                    ui.end_row();
                });
            changed |= ui
                .checkbox(&mut self.input.is_pinion_driver, "小齿轮为主动轮")
                .changed();
        });

        // 5. 精度等级 (GB 10095-88 旧标 / GB/T 10095.1—2022 新标严格分流)
        section_box_styled(ui, accent, card_fill, card_stroke, "精度标准与等级", |ui| {
            let prev_std = self.acc_input.standard;
            required_scope(ui, dark, |ui| {
                ui.horizontal_wrapped(|ui| {
                    changed |= ui
                        .radio_value(
                            &mut self.acc_input.standard,
                            AccuracyStandard::Gb10095_1988,
                            "GB 10095-88 (旧标查表)",
                        )
                        .changed();
                    changed |= ui
                        .radio_value(
                            &mut self.acc_input.standard,
                            AccuracyStandard::Gb10095_2022,
                            "GB/T 10095.1-2022 (新标)",
                        )
                        .changed();
                });
            });
            if self.acc_input.standard != prev_std
                && self.acc_input.standard == AccuracyStandard::Gb10095_2022
            {
                self.acc_input.grade_g1 = self.acc_input.grade_g1.min(11);
                self.acc_input.grade_g2 = self.acc_input.grade_g2.min(11);
                self.acc_input.grade_g3 = self.acc_input.grade_g3.min(11);
            }
            ui.add_space(3.0);

            match self.acc_input.standard {
                AccuracyStandard::Gb10095_1988 => {
                    egui::Grid::new("grid_acc_88")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            req_label(ui, "第 I 组 (运动准确性)", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(egui::Slider::new(&mut self.acc_input.grade_g1, 3..=12))
                                    .changed()
                            });
                            ui.end_row();
                            req_label(ui, "第 II 组 (传动平稳性)", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(egui::Slider::new(&mut self.acc_input.grade_g2, 3..=12))
                                    .changed()
                            });
                            ui.end_row();
                            req_label(ui, "第 III 组 (载荷均匀性)", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(egui::Slider::new(&mut self.acc_input.grade_g3, 3..=12))
                                    .changed()
                            });
                            ui.end_row();
                            ui.label("中心距偏差 ±fa 等级");
                            changed |= ui
                                .add(egui::Slider::new(&mut self.acc_input.grade_fa, 3..=12))
                                .changed();
                            ui.end_row();
                            req_label(ui, "齿厚上偏差代号 (C~S)", dark);
                            required_scope(ui, dark, |ui| {
                                egui::ComboBox::from_id_salt("tt_code_es")
                                    .width(128.0)
                                    .selected_text(self.acc_input.tooth_thickness_code.label())
                                    .show_ui(ui, |ui| {
                                        for &c in ToothThicknessCode::ALL {
                                            if ui
                                                .selectable_value(
                                                    &mut self.acc_input.tooth_thickness_code,
                                                    c,
                                                    c.label(),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                            ui.end_row();
                            req_label(ui, "齿厚下偏差代号 (C~S)", dark);
                            required_scope(ui, dark, |ui| {
                                egui::ComboBox::from_id_salt("tt_code_ei")
                                    .width(128.0)
                                    .selected_text(self.acc_input.tooth_tol_code.label())
                                    .show_ui(ui, |ui| {
                                        for &c in ToothToleranceCode::ALL {
                                            if ui
                                                .selectable_value(
                                                    &mut self.acc_input.tooth_tol_code,
                                                    c,
                                                    c.label(),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                            ui.end_row();
                            ui.label("表 11 双代号组合");
                            ui.label(
                                RichText::new(format!(
                                    "{}{}  (GB 10095-88)",
                                    self.acc_input.tooth_thickness_code.short(),
                                    self.acc_input.tooth_tol_code.short()
                                ))
                                .strong()
                                .color(accent),
                            );
                            ui.end_row();
                        });

                    ui.add_space(4.0);
                    changed |= ui
                        .checkbox(&mut self.acc_input.manual_es1, "手动覆盖小齿轮齿厚偏差 (µm)")
                        .changed();
                    if self.acc_input.manual_es1 {
                        ui.horizontal(|ui| {
                            ui.label("Ess:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut self.acc_input.manual_ess1_um)
                                        .speed(2.0)
                                        .fixed_decimals(0),
                                )
                                .changed();
                            ui.label("Esi:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut self.acc_input.manual_esi1_um)
                                        .speed(2.0)
                                        .fixed_decimals(0),
                                )
                                .changed();
                        });
                    }
                    changed |= ui
                        .checkbox(&mut self.acc_input.manual_es2, "手动覆盖大齿轮齿厚偏差 (µm)")
                        .changed();
                    if self.acc_input.manual_es2 {
                        ui.horizontal(|ui| {
                            ui.label("Ess:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut self.acc_input.manual_ess2_um)
                                        .speed(2.0)
                                        .fixed_decimals(0),
                                )
                                .changed();
                            ui.label("Esi:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut self.acc_input.manual_esi2_um)
                                        .speed(2.0)
                                        .fixed_decimals(0),
                                )
                                .changed();
                        });
                    }
                }
                AccuracyStandard::Gb10095_2022 => {
                    egui::Grid::new("grid_acc_2022")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            req_label(ui, "齿距累积等级 (FpT/FrT)", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(egui::Slider::new(&mut self.acc_input.grade_g1, 1..=11))
                                    .changed()
                            });
                            ui.end_row();
                            req_label(ui, "齿距/齿廓等级 (fpT/FαT)", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(egui::Slider::new(&mut self.acc_input.grade_g2, 1..=11))
                                    .changed()
                            });
                            ui.end_row();
                            req_label(ui, "螺旋线等级 (FβT)", dark);
                            changed |= required_scope(ui, dark, |ui| {
                                ui.add(egui::Slider::new(&mut self.acc_input.grade_g3, 1..=11))
                                    .changed()
                            });
                            ui.end_row();
                        });

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("设计齿厚极限偏差 (µm) — 2022 新标不含旧标 C~S 代号，由设计独立给定：")
                            .size(11.5)
                            .color(self.muted_text()),
                    );
                    ui.horizontal(|ui| {
                        req_label(ui, "小齿轮 Ess:", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.acc_input.manual_ess1_um)
                                    .speed(2.0)
                                    .fixed_decimals(0),
                            )
                            .changed()
                        });
                        ui.label("Esi:");
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.acc_input.manual_esi1_um)
                                    .speed(2.0)
                                    .fixed_decimals(0),
                            )
                            .changed()
                        });
                    });
                    ui.horizontal(|ui| {
                        req_label(ui, "大齿轮 Ess:", dark);
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.acc_input.manual_ess2_um)
                                    .speed(2.0)
                                    .fixed_decimals(0),
                            )
                            .changed()
                        });
                        ui.label("Esi:");
                        changed |= required_scope(ui, dark, |ui| {
                            ui.add(
                                egui::DragValue::new(&mut self.acc_input.manual_esi2_um)
                                    .speed(2.0)
                                    .fixed_decimals(0),
                            )
                            .changed()
                        });
                    });
                }
            }
        });

        // 6. 修形选项
        section_box_styled(ui, accent, card_fill, card_stroke, "齿廓修形参考", |ui| {
            changed |= ui
                .checkbox(
                    &mut self.input.keep_single_contact_unmodified,
                    "保留单齿啮合区不修形",
                )
                .changed();
            ui.horizontal(|ui| {
                ui.label("修缘系数:");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut self.input.tip_relief_factor)
                            .range(0.002..=0.025)
                            .speed(0.001)
                            .fixed_decimals(3),
                    )
                    .changed();
                ui.label(RichText::new("× mn").small().weak());
            });
        });

        changed
    }

    fn section_box(&self, ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
        section_box_styled(ui, self.accent(), self.card_fill(), self.card_stroke(), title, body);
    }

    fn kpi_row(&self, ui: &mut egui::Ui, cards: &[(&str, String, String)]) {
        crate::ui_common::kpi_row(ui, Palette::new(self.dark_mode, self.accent()), cards);
    }

    fn draw_tab_geometry(&self, ui: &mut egui::Ui, res: &GearResult, acc: &AccuracyResult) {
        // KPI 卡片行（自适应等宽网格，垂直排版）
        self.kpi_row(
            ui,
            &[
                (
                    "实际中心距 a'",
                    format!("{:.3} mm", res.a_prime),
                    format!("标准 a = {:.3} mm", res.a_std),
                ),
                (
                    "传动比 u",
                    format!("{:.4}", res.ratio_u),
                    format!("{} / {} 齿", res.g1.z, res.g2.z),
                ),
                (
                    "端面啮合角 α't",
                    format!("{:.3}°", res.alpha_wt_deg),
                    format!("αt = {:.3}°", res.alpha_t_deg),
                ),
                (
                    "总重合度 εy",
                    format!("{:.3}", res.eps_gamma),
                    format!("εα={:.2}  εβ={:.2}", res.eps_alpha, res.eps_beta),
                ),
                (
                    "精度等级代号",
                    acc.designation
                        .replace(" GB 10095-88", "")
                        .replace(" GB/T 10095.1-2022", ""),
                    match acc.standard {
                        AccuracyStandard::Gb10095_1988 => format!("±fa = ±{:.0} µm", acc.fa_center_um),
                        AccuracyStandard::Gb10095_2022 => "GB/T 10095.1-2022".into(),
                    },
                ),
            ],
        );

        ui.add_space(4.0);

        // 工程告警条
        if !res.warnings.is_empty() {
            for w in &res.warnings {
                let (bg, border, fg, tag) = match w.level {
                    WarningLevel::Error => (
                        Color32::from_rgb(254, 242, 242),
                        Color32::from_rgb(239, 68, 68),
                        Color32::from_rgb(153, 27, 27),
                        "[严重]",
                    ),
                    WarningLevel::Warn => (
                        Color32::from_rgb(255, 251, 235),
                        Color32::from_rgb(245, 158, 11),
                        Color32::from_rgb(146, 64, 14),
                        "[注意]",
                    ),
                    WarningLevel::Info => (
                        Color32::from_rgb(239, 246, 255),
                        Color32::from_rgb(96, 165, 250),
                        Color32::from_rgb(30, 64, 175),
                        "[提示]",
                    ),
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0_f32, border))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(format!("{tag} {}", w.text)).size(12.5).color(fg));
                    });
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
        }

        // 齿轮副公共参数
        self.section_box(ui, "齿轮副啮合与齿距参数", |ui| {
            egui::Grid::new("tbl_pair")
                .num_columns(4)
                .striped(true)
                .spacing([26.0, 5.0])
                .show(ui, |ui| {
                    let items: [(&str, String); 12] = [
                        ("端面模数 mt", format!("{:.4} mm", res.mt)),
                        ("基圆螺旋角 βb", format!("{:.4}°", res.beta_b_deg)),
                        ("法面齿距 pn", format!("{:.4} mm", res.pn)),
                        ("端面齿距 pt", format!("{:.4} mm", res.pt)),
                        ("法面基节 pbn", format!("{:.4} mm", res.pbn)),
                        ("端面基节 pbt", format!("{:.4} mm", res.pbt)),
                        ("总变位系数 xΣ", format!("{:+.4}", res.x_sum)),
                        ("中心距变动系数 y", format!("{:+.4}", res.y)),
                        ("齿顶高变动系数 Δy", format!("{:+.4}", res.delta_y)),
                        ("有效啮合齿宽 b_eff", format!("{:.2} mm", res.b_eff)),
                        ("顶隙 c1 (小顶-大根)", format!("{:.4} mm", res.clearance_1)),
                        ("顶隙 c2 (大顶-小根)", format!("{:.4} mm", res.clearance_2)),
                    ];
                    for chunk in items.chunks(2) {
                        ui.label(RichText::new(chunk[0].0).color(self.muted_text()));
                        ui.label(RichText::new(&chunk[0].1).strong());
                        ui.label(RichText::new(chunk[1].0).color(self.muted_text()));
                        ui.label(RichText::new(&chunk[1].1).strong());
                        ui.end_row();
                    }
                });
        });

        // 小齿轮 / 大齿轮对照表
        self.section_box(ui, "小齿轮 / 大齿轮几何尺寸对照", |ui| {
            egui::Grid::new("tbl_geom_compare")
                .num_columns(4)
                .striped(true)
                .spacing([30.0, 5.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("参数名称").strong());
                    ui.label(RichText::new(format!("小齿轮 (z1={})", res.g1.z)).strong());
                    ui.label(
                        RichText::new(format!(
                            "大齿轮{} (z2={})",
                            if res.g2.is_internal { "[内]" } else { "" },
                            res.g2.z
                        ))
                        .strong(),
                    );
                    ui.label(RichText::new("单位 / 说明").strong());
                    ui.end_row();

                    let rows: Vec<(&str, String, String, &str)> = vec![
                        ("变位系数 x", format!("{:+.4}", res.g1.x), format!("{:+.4}", res.g2.x), "无量纲"),
                        ("齿宽 b", format!("{:.2}", res.g1.b), format!("{:.2}", res.g2.b), "mm"),
                        ("分度圆直径 d", format!("{:.4}", res.g1.d), format!("{:.4}", res.g2.d), "mm"),
                        ("基圆直径 db", format!("{:.4}", res.g1.db), format!("{:.4}", res.g2.db), "mm"),
                        ("节圆直径 d'", format!("{:.4}", res.g1.dw), format!("{:.4}", res.g2.dw), "mm"),
                        ("齿顶圆直径 da", format!("{:.4}", res.g1.da), format!("{:.4}", res.g2.da), "mm"),
                        ("齿根圆直径 df", format!("{:.4}", res.g1.df), format!("{:.4}", res.g2.df), "mm"),
                        ("齿顶高 ha", format!("{:.4}", res.g1.ha), format!("{:.4}", res.g2.ha), "mm"),
                        ("齿根高 hf", format!("{:.4}", res.g1.hf), format!("{:.4}", res.g2.hf), "mm"),
                        ("全齿高 h", format!("{:.4}", res.g1.h), format!("{:.4}", res.g2.h), "mm"),
                        ("当量齿数 zv", format!("{:.3}", res.g1.zv), format!("{:.3}", res.g2.zv), "齿"),
                        ("最小不根切变位 xmin", format!("{:+.4}", res.g1.x_min), format!("{:+.4}", res.g2.x_min), "ha*=1 时 z>=17"),
                        ("分度圆法面齿厚 sn", format!("{:.4}", res.g1.sn), format!("{:.4}", res.g2.sn), "mm"),
                        ("分度圆端面齿厚 st", format!("{:.4}", res.g1.st), format!("{:.4}", res.g2.st), "mm"),
                        ("齿顶圆端面压力角 αat", format!("{:.3}°", res.g1.alpha_at_deg), format!("{:.3}°", res.g2.alpha_at_deg), "度"),
                        ("齿顶圆法面齿厚 san", format!("{:.4}", res.g1.s_an), format!("{:.4}", res.g2.s_an), "建议 >= 0.25·mn"),
                        ("参考最大滑动率 η", format!("{:.3}", res.g1.max_sliding_ratio), format!("{:.3}", res.g2.max_sliding_ratio), "齿根处参考值"),
                    ];
                    for (name, v1, v2, note) in rows {
                        ui.label(name);
                        ui.label(RichText::new(v1).monospace());
                        ui.label(RichText::new(v2).monospace());
                        ui.label(RichText::new(note).small().color(self.muted_text()));
                        ui.end_row();
                    }
                });
        });

        // 内齿轮插齿刀校核结果
        if let Some(sc) = &res.shaper_check {
            self.section_box(ui, "内齿轮插齿刀校核结果", |ui| {
                ui.horizontal(|ui| {
                    badge(ui, "顶隙校核", sc.tip_clearance_ok);
                    badge(ui, "渐开线干涉", sc.involute_interference_ok);
                    badge(ui, "过渡曲线干涉", sc.trochoid_interference_ok);
                });
                ui.add_space(4.0);
                for n in &sc.notes {
                    ui.label(format!("• {n}"));
                }
            });
        }
    }

    fn draw_tab_measurement(&mut self, ui: &mut egui::Ui, res: &GearResult) -> bool {
        let mut changed = false;
        let accent = self.accent();
        let card_fill = self.card_fill();
        let card_stroke = self.card_stroke();

        section_box_styled(ui, accent, card_fill, card_stroke, "自定义测量跨测齿数 k 与量棒直径 dp", |ui| {
            ui.horizontal_wrapped(|ui| {
                changed |= ui
                    .checkbox(&mut self.custom_k1_enabled, "自定义小齿轮 k1:")
                    .changed();
                if self.custom_k1_enabled {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.custom_k1_val)
                                .range(1..=res.g1.z.saturating_sub(1).max(1)),
                        )
                        .changed();
                } else {
                    self.custom_k1_val = res.g1.k;
                }
                ui.add_space(16.0);
                changed |= ui
                    .checkbox(&mut self.custom_k2_enabled, "自定义大齿轮 k2:")
                    .changed();
                if self.custom_k2_enabled {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.custom_k2_val)
                                .range(1..=res.g2.z.saturating_sub(1).max(1)),
                        )
                        .changed();
                } else {
                    self.custom_k2_val = res.g2.k;
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                changed |= ui
                    .checkbox(&mut self.custom_pin1_enabled, "自定义小齿轮量棒 dp1:")
                    .changed();
                if self.custom_pin1_enabled {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.custom_pin1_val)
                                .range(0.5..=100.0)
                                .speed(0.05)
                                .fixed_decimals(3),
                        )
                        .changed();
                } else {
                    self.custom_pin1_val = res.g1.pin_d_rec;
                }
                ui.add_space(16.0);
                changed |= ui
                    .checkbox(&mut self.custom_pin2_enabled, "自定义大齿轮量棒 dp2:")
                    .changed();
                if self.custom_pin2_enabled {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.custom_pin2_val)
                                .range(0.5..=100.0)
                                .speed(0.05)
                                .fixed_decimals(3),
                        )
                        .changed();
                } else {
                    self.custom_pin2_val = res.g2.pin_d_rec;
                }
            });
        });

        self.section_box(ui, "公法线、弦齿厚与跨棒距测量结果", |ui| {
            egui::Grid::new("tbl_meas")
                .num_columns(4)
                .striped(true)
                .spacing([30.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("测量项目").strong());
                    ui.label(RichText::new("小齿轮 (z1)").strong());
                    ui.label(RichText::new("大齿轮 (z2)").strong());
                    ui.label(RichText::new("说明").strong());
                    ui.end_row();

                    let rows: Vec<(&str, String, String, &str)> = vec![
                        ("跨测齿数 k", format!("{}", res.g1.k), format!("{}", res.g2.k), "推荐切点落在分度圆附近"),
                        ("公法线长度 Wk (mm)", format!("{:.4}", res.g1.wk), format!("{:.4}", res.g2.wk), "理论值（不含侧隙减薄）"),
                        (
                            "跨 k-1 齿公法线 (mm)",
                            res.g1.wk_prev.map_or("-".into(), |v| format!("{v:.4}")),
                            res.g2.wk_prev.map_or("-".into(), |v| format!("{v:.4}")),
                            "邻档对比",
                        ),
                        ("跨 k+1 齿公法线 (mm)", format!("{:.4}", res.g1.wk_next), format!("{:.4}", res.g2.wk_next), "邻档对比"),
                        ("公法线最小推荐齿宽 (mm)", format!("{:.1}", res.g1.wk_min_width), format!("{:.1}", res.g2.wk_min_width), "斜齿轮须大于此值"),
                        ("推荐量棒直径 dp (mm)", format!("{:.3}", res.g1.pin_d_rec), format!("{:.3}", res.g2.pin_d_rec), "实际使用下方 dp"),
                        ("当前量棒直径 dp (mm)", format!("{:.3}", res.g1.pin_d), format!("{:.3}", res.g2.pin_d), "mm"),
                        ("跨棒距 M (mm)", format!("{:.4}", res.g1.over_pins_m), format!("{:.4}", res.g2.over_pins_m), "已自动区分奇偶齿"),
                        ("量棒中心圆 dM (mm)", format!("{:.4}", res.g1.pin_center_d), format!("{:.4}", res.g2.pin_center_d), "mm"),
                        ("分度圆弦齿厚 sc (mm)", format!("{:.4}", res.g1.sc), format!("{:.4}", res.g2.sc), "按当量齿数计算"),
                        ("分度圆弦齿高 hc (mm)", format!("{:.4}", res.g1.hc), format!("{:.4}", res.g2.hc), "mm"),
                        ("固定弦齿厚 s_bar_c (mm)", format!("{:.4}", res.g1.s_bar_c), format!("{:.4}", res.g2.s_bar_c), "mm"),
                        ("固定弦齿高 h_bar_c (mm)", format!("{:.4}", res.g1.h_bar_c), format!("{:.4}", res.g2.h_bar_c), "mm"),
                    ];
                    for (name, v1, v2, note) in rows {
                        ui.label(name);
                        ui.label(RichText::new(v1).monospace());
                        ui.label(RichText::new(v2).monospace());
                        ui.label(RichText::new(note).small().color(self.muted_text()));
                        ui.end_row();
                    }
                });
        });

        self.section_box(ui, "齿廓修形参考", |ui| {
            egui::Grid::new("tbl_relief")
                .num_columns(3)
                .striped(true)
                .spacing([36.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("修形项目").strong());
                    ui.label(RichText::new("小齿轮").strong());
                    ui.label(RichText::new("大齿轮").strong());
                    ui.end_row();

                    ui.label("建议齿顶修缘量 (µm)");
                    ui.label(RichText::new(format!("{:.1}", res.g1.tip_relief_um)).monospace());
                    ui.label(RichText::new(format!("{:.1}", res.g2.tip_relief_um)).monospace());
                    ui.end_row();

                    ui.label("建议齿顶修缘高度 (mm)");
                    ui.label(RichText::new(format!("{:.3}", res.g1.tip_relief_height)).monospace());
                    ui.label(RichText::new(format!("{:.3}", res.g2.tip_relief_height)).monospace());
                    ui.end_row();
                });
            ui.add_space(6.0);
            ui.label(
                RichText::new(&res.single_contact_note)
                    .size(12.5)
                    .color(self.muted_text()),
            );
        });

        changed
    }

    fn draw_tab_accuracy(&self, ui: &mut egui::Ui, acc: &AccuracyResult) {
        let std_label = match acc.standard {
            AccuracyStandard::Gb10095_1988 => "旧标 GB 10095-88",
            AccuracyStandard::Gb10095_2022 => "现行 GB/T 10095.1-2022",
        };
        let second_kpi = match acc.standard {
            AccuracyStandard::Gb10095_1988 => (
                "中心距极限偏差 ±fa",
                format!("±{:.1} µm", acc.fa_center_um),
                format!("表 10 等级 {} 级", acc.grade_fa),
            ),
            AccuracyStandard::Gb10095_2022 => (
                "单项公差等级 (1~11)",
                format!("{}-{}-{}", acc.grade_g1, acc.grade_g2, acc.grade_g3),
                "FpT - (fpT,FαT) - FβT".into(),
            ),
        };
        let ew_sub: String = match acc.standard {
            AccuracyStandard::Gb10095_1988 => "Ewms / Ewmi (µm)".into(),
            AccuracyStandard::Gb10095_2022 => "Ews / Ewi (Ess·cos αn, µm)".into(),
        };
        self.kpi_row(
            ui,
            &[
                ("精度标记", acc.designation.clone(), std_label.into()),
                second_kpi,
                (
                    "小齿轮公法线偏差",
                    format!("{:+.1} / {:+.1}", acc.g1.ews_um, acc.g1.ewi_um),
                    ew_sub.clone(),
                ),
                (
                    "大齿轮公法线偏差",
                    format!("{:+.1} / {:+.1}", acc.g2.ews_um, acc.g2.ewi_um),
                    ew_sub,
                ),
            ],
        );
        ui.add_space(4.0);

        self.section_box(ui, &format!("公差项目明细 ({std_label}，单位: µm)"), |ui| {
            egui::Grid::new("tbl_acc")
                .num_columns(5)
                .striped(true)
                .spacing([24.0, 5.5])
                .show(ui, |ui| {
                    ui.label(RichText::new("分类").strong());
                    ui.label(RichText::new("符号与名称").strong());
                    ui.label(RichText::new("小齿轮").strong());
                    ui.label(RichText::new("大齿轮").strong());
                    ui.label(RichText::new("依据 / 备注").strong());
                    ui.end_row();

                    let rows: Vec<(&str, &str, String, String, &str)> = match acc.standard {
                        AccuracyStandard::Gb10095_1988 => vec![
                            ("第 I 组", "Fp 齿距累积总公差", format!("{:.1}", acc.g1.fp_cum_um), format!("{:.1}", acc.g2.fp_cum_um), "表 1 (d)"),
                            ("第 I 组", "Fi' 切向综合总公差", format!("{:.1}", acc.g1.fi_prime_tot), format!("{:.1}", acc.g2.fi_prime_tot), "附录 A1 (Fp+ff)"),
                            ("第 I 组", "Fr 齿圈径向跳动公差", format!("{:.1}", acc.g1.fr_um), format!("{:.1}", acc.g2.fr_um), "表 2 (d×m)"),
                            ("第 I 组", "Fw 公法线长度变动公差", format!("{:.1}", acc.g1.fw_um), format!("{:.1}", acc.g2.fw_um), "表 C1 (d)"),
                            ("第 I 组", "Fi'' 径向综合总公差", format!("{:.1}", acc.g1.fi_dprime_tot), format!("{:.1}", acc.g2.fi_dprime_tot), "附录 A1 (1.4·Fr)"),
                            ("第 II 组", "±fpt 齿距极限偏差", format!("±{:.1}", acc.g1.fpt_um), format!("±{:.1}", acc.g2.fpt_um), "表 5 (d×m)"),
                            ("第 II 组", "±fpb 基节极限偏差", format!("±{:.1}", acc.g1.fpb_um), format!("±{:.1}", acc.g2.fpb_um), "表 6 (d×m)"),
                            ("第 II 组", "ff 齿形公差", format!("{:.1}", acc.g1.ff_um), format!("{:.1}", acc.g2.ff_um), "表 4 (d×m)"),
                            ("第 II 组", "fi' 一齿切向综合公差", format!("{:.1}", acc.g1.fi_prime_one), format!("{:.1}", acc.g2.fi_prime_one), "附录 A1 (0.6(fpt+ff))"),
                            ("第 II 组", "fi'' 一齿径向综合公差", format!("{:.1}", acc.g1.fi_dprime_one), format!("{:.1}", acc.g2.fi_dprime_one), "参考估算"),
                            ("第 III 组", "Fβ 齿向公差", format!("{:.1}", acc.g1.f_beta_um), format!("{:.1}", acc.g2.f_beta_um), "表 7 (b)"),
                            ("齿厚", "Ess 齿厚上偏差", format!("{:+.1}", acc.g1.ess_um), format!("{:+.1}", acc.g2.ess_um), if acc.g1.is_manual_es || acc.g2.is_manual_es { "含手动覆盖" } else { "表 11 (C~S·fpt)" }),
                            ("齿厚", "Esi 齿厚下偏差", format!("{:+.1}", acc.g1.esi_um), format!("{:+.1}", acc.g2.esi_um), "表 11 (同表查算)"),
                            ("齿厚", "Ts 齿厚公差 (Ess-Esi)", format!("{:.1}", acc.g1.ts_um), format!("{:.1}", acc.g2.ts_um), ""),
                            ("公法线", "Ewms 公法线平均上偏差", format!("{:+.1}", acc.g1.ews_um), format!("{:+.1}", acc.g2.ews_um), "Ess·cos αn - 0.72·Fr·sin αn"),
                            ("公法线", "Ewmi 公法线平均下偏差", format!("{:+.1}", acc.g1.ewi_um), format!("{:+.1}", acc.g2.ewi_um), "Esi·cos αn + 0.72·Fr·sin αn"),
                        ],
                        AccuracyStandard::Gb10095_2022 => vec![
                            ("齿距", "±fpT 单个齿距公差", format!("±{:.1}", acc.g1.fpt_um), format!("±{:.1}", acc.g2.fpt_um), "5.3.1 公式 (5)"),
                            ("齿距", "FpT 齿距累积总公差", format!("{:.1}", acc.g1.fp_cum_um), format!("{:.1}", acc.g2.fp_cum_um), "5.3.2 公式 (6)"),
                            ("齿距", "fuT 相邻齿距差公差", format!("{:.1}", acc.g1.fu_um), format!("{:.1}", acc.g2.fu_um), "附录 G (G.2: 2·fpT)"),
                            ("齿廓", "±fHαT 齿廓倾斜公差", format!("±{:.1}", acc.g1.fh_alpha_um), format!("±{:.1}", acc.g2.fh_alpha_um), "5.3.3.1 公式 (7)"),
                            ("齿廓", "ffαT 齿廓形状公差", format!("{:.1}", acc.g1.ff_alpha_um), format!("{:.1}", acc.g2.ff_alpha_um), "5.3.3.2 公式 (8)"),
                            ("齿廓", "FαT 齿廓总公差", format!("{:.1}", acc.g1.ff_um), format!("{:.1}", acc.g2.ff_um), "5.3.3.3 公式 (9)"),
                            ("螺旋线", "±fHβT 螺旋线倾斜公差", format!("±{:.1}", acc.g1.fh_beta_um), format!("±{:.1}", acc.g2.fh_beta_um), "5.3.4.1 公式 (10)"),
                            ("螺旋线", "ffβT 螺旋线形状公差", format!("{:.1}", acc.g1.ff_beta_um), format!("{:.1}", acc.g2.ff_beta_um), "5.3.4.2 公式 (11)"),
                            ("螺旋线", "FβT 螺旋线总公差", format!("{:.1}", acc.g1.f_beta_um), format!("{:.1}", acc.g2.f_beta_um), "5.3.4.3 公式 (12)"),
                            ("附录可选", "FrT 齿圈径向跳动公差", format!("{:.1}", acc.g1.fr_um), format!("{:.1}", acc.g2.fr_um), "附录 E (E.1: 0.9·FpT)"),
                            ("附录可选", "fisT 一齿切向综合公差", format!("{:.1}", acc.g1.fi_prime_one), format!("{:.1}", acc.g2.fi_prime_one), "附录 F (F.1)"),
                            ("附录可选", "FisT 切向综合总公差", format!("{:.1}", acc.g1.fi_prime_tot), format!("{:.1}", acc.g2.fi_prime_tot), "附录 F (F.5)"),
                            ("独立齿厚", "Ess 齿厚上偏差", format!("{:+.1}", acc.g1.ess_um), format!("{:+.1}", acc.g2.ess_um), "设计独立给定"),
                            ("独立齿厚", "Esi 齿厚下偏差", format!("{:+.1}", acc.g1.esi_um), format!("{:+.1}", acc.g2.esi_um), "设计独立给定"),
                            ("独立齿厚", "Ts 齿厚公差 (Ess-Esi)", format!("{:.1}", acc.g1.ts_um), format!("{:.1}", acc.g2.ts_um), ""),
                            ("公法线", "Ews 公法线上偏差", format!("{:+.1}", acc.g1.ews_um), format!("{:+.1}", acc.g2.ews_um), "Ess·cos αn"),
                            ("公法线", "Ewi 公法线下偏差", format!("{:+.1}", acc.g1.ewi_um), format!("{:+.1}", acc.g2.ewi_um), "Esi·cos αn"),
                        ],
                    };
                    for (grp, name, v1, v2, note) in rows {
                        ui.label(RichText::new(grp).small().color(self.muted_text()));
                        ui.label(name);
                        ui.label(RichText::new(v1).monospace());
                        ui.label(RichText::new(v2).monospace());
                        ui.label(RichText::new(note).small().color(self.muted_text()));
                        ui.end_row();
                    }
                });
        });

        ui.label(RichText::new(&acc.note).size(12.0).color(self.muted_text()));
    }

    fn draw_tab_force_and_plot(&self, ui: &mut egui::Ui, res: &GearResult) {
        let f = &res.forces;
        self.kpi_row(
            ui,
            &[
                (
                    "圆周力 Ft",
                    format!("{:.1} N", f.ft_n),
                    format!("v = {:.2} m/s", f.pitch_velocity_ms),
                ),
                ("径向力 Fr", format!("{:.1} N", f.fr_n), "指向各自轮心".into()),
                (
                    "轴向力 Fa",
                    format!("{:.1} N", f.fa_n),
                    if res.beta_deg < 1e-6 { "直齿无轴向力" } else { "斜齿分力" }.into(),
                ),
                ("法向力 Fn", format!("{:.1} N", f.fn_n), "齿面总法向载荷".into()),
            ],
        );
        ui.add_space(4.0);

        self.section_box(ui, "扭矩、转速与旋向受力说明", |ui| {
            egui::Grid::new("tbl_force")
                .num_columns(4)
                .spacing([26.0, 5.0])
                .show(ui, |ui| {
                    ui.label("传递功率 P");
                    ui.label(RichText::new(format!("{:.3} kW", f.power_kw)).strong());
                    ui.label("旋向 (小 / 大)");
                    ui.label(RichText::new(format!("{} / {}", f.hand1.label(), f.hand2.label())).strong());
                    ui.end_row();

                    ui.label("转速 n1 / n2");
                    ui.label(RichText::new(format!("{:.1} / {:.1} r/min", f.speed_n1_rpm, f.speed_n2_rpm)).strong());
                    ui.label("扭矩 T1 / T2");
                    ui.label(RichText::new(format!("{:.2} / {:.2} N·m", f.torque_t1_nm, f.torque_t2_nm)).strong());
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(format!("• 小齿轮轴向力方向：{}", f.fa1_dir));
            ui.label(format!("• 大齿轮轴向力方向：{}", f.fa2_dir));
        });

        self.section_box(ui, "齿轮副啮合简图（按真实比例矢量绘制）", |ui| {
            let desired = Vec2::new(ui.available_width().max(460.0), 360.0);
            let (rect, _resp) = ui.allocate_exact_size(desired, egui::Sense::hover());
            self.draw_gear_diagram(ui.painter(), rect, res);
            ui.add_space(4.0);
            ui.label(
                RichText::new("图例：蓝实线=小齿轮齿顶/齿廓  绿实线=大齿轮齿顶/齿廓  虚线圆=分度圆/节圆  灰细圆=基圆  红虚线=啮合线")
                    .size(11.5)
                    .color(self.muted_text()),
            );
        });
    }

    fn draw_gear_diagram(&self, painter: &egui::Painter, rect: Rect, res: &GearResult) {
        let bg = if self.dark_mode {
            Color32::from_rgb(28, 32, 40)
        } else {
            Color32::WHITE
        };
        painter.rect_filled(rect, CornerRadius::same(6), bg);
        painter.rect_stroke(rect, CornerRadius::same(6), self.card_stroke(), egui::StrokeKind::Inside);

        let pad = 34.0;
        let inner = rect.shrink(pad);

        let r1a = (res.g1.da * 0.5) as f32;
        let r1d = (res.g1.d * 0.5) as f32;
        let r1b = (res.g1.db * 0.5) as f32;
        let r1f = (res.g1.df * 0.5) as f32;
        let r1w = (res.g1.dw * 0.5) as f32;

        let r2a = (res.g2.da * 0.5) as f32;
        let r2d = (res.g2.d * 0.5) as f32;
        let r2b = (res.g2.db * 0.5) as f32;
        let r2f = (res.g2.df * 0.5) as f32;
        let r2w = (res.g2.dw * 0.5) as f32;
        let ap = res.a_prime as f32;

        let (total_w, total_h, o1_world_x, o2_world_x) = match res.mesh_type {
            MeshType::External => {
                let w = r1a + ap + r2a;
                let h = 2.0 * r1a.max(r2a);
                (-0.5 * w + r1a, -0.5 * w + r1a + ap)
                    .pipe(|(x1, x2)| (w, h, x1, x2))
            }
            MeshType::Internal => {
                // 内齿轮大圆居中
                let w = 2.0 * r2f;
                let h = 2.0 * r2f;
                (-ap, 0.0)
                    .pipe(|(x1, x2)| (w, h, x1, x2))
            }
        };

        let scale = (inner.width() / total_w.max(1.0)).min(inner.height() / total_h.max(1.0));
        let center = inner.center();
        let o1 = Pos2::new(center.x + o1_world_x * scale, center.y);
        let o2 = Pos2::new(center.x + o2_world_x * scale, center.y);

        let c1 = Color32::from_rgb(37, 99, 235);
        let c2 = Color32::from_rgb(22, 163, 74);
        let c_base = Color32::from_rgba_unmultiplied(120, 130, 145, 130);
        let c_pitch = Color32::from_rgb(217, 119, 6);
        let c_loa = Color32::from_rgb(220, 38, 38);

        // 中心线
        let axis_color = Color32::from_rgba_unmultiplied(140, 150, 165, 120);
        painter.line_segment(
            [Pos2::new(rect.left() + 12.0, center.y), Pos2::new(rect.right() - 12.0, center.y)],
            Stroke::new(1.0_f32, axis_color),
        );

        // 近似齿形轮廓绘制函数
        let draw_teeth = |center_pt: Pos2, z: u32, ra: f32, rf: f32, phase: f32, col: Color32, is_int: bool| {
            let max_pts = (z as usize * 4).min(480);
            let step = TAU / z as f32;
            let mut pts = Vec::with_capacity(max_pts + 1);
            let r_outer = if is_int { rf } else { ra };
            let r_inner = if is_int { ra } else { rf };
            for i in 0..z {
                let a0 = phase + i as f32 * step;
                let a1 = a0 + step * 0.16;
                let a2 = a0 + step * 0.34;
                let a3 = a0 + step * 0.56;
                let a4 = a0 + step * 0.74;
                for (ang, rad) in [
                    (a0, r_inner),
                    (a1, r_inner),
                    (a2, r_outer),
                    (a3, r_outer),
                    (a4, r_inner),
                ] {
                    pts.push(Pos2::new(
                        center_pt.x + ang.cos() * rad * scale,
                        center_pt.y + ang.sin() * rad * scale,
                    ));
                }
            }
            if let Some(&first) = pts.first() {
                pts.push(first);
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.3_f32, col)));
        };

        // 齿廓
        let phase1 = 0.0;
        let phase2 = if res.mesh_type == MeshType::Internal {
            0.0
        } else {
            std::f32::consts::PI + (TAU / res.g2.z as f32) * 0.45
        };
        draw_teeth(o1, res.g1.z, r1a, r1f, phase1, c1, false);
        draw_teeth(o2, res.g2.z, r2a, r2f, phase2, c2, res.mesh_type == MeshType::Internal);

        // 圆周：分度圆、节圆、基圆
        painter.circle_stroke(o1, r1d * scale, Stroke::new(1.0_f32, c1.linear_multiply(0.55)));
        painter.circle_stroke(o2, r2d * scale, Stroke::new(1.0_f32, c2.linear_multiply(0.55)));
        painter.circle_stroke(o1, r1b * scale, Stroke::new(0.9_f32, c_base));
        painter.circle_stroke(o2, r2b * scale, Stroke::new(0.9_f32, c_base));
        painter.circle_stroke(o1, r1w * scale, Stroke::new(1.0_f32, c_pitch));
        painter.circle_stroke(o2, r2w * scale, Stroke::new(1.0_f32, c_pitch));

        // 节点与啮合线
        let pitch_pt = match res.mesh_type {
            MeshType::External => Pos2::new(o1.x + r1w * scale, center.y),
            MeshType::Internal => Pos2::new(o1.x - r1w * scale, center.y),
        };
        let aw = res.alpha_wt_deg.to_radians() as f32;
        let loa_len = (r1a.min(r2a) * 0.95).max(20.0) * scale;
        let dx = aw.sin() * loa_len;
        let dy = aw.cos() * loa_len;
        painter.line_segment(
            [Pos2::new(pitch_pt.x - dx, pitch_pt.y + dy), Pos2::new(pitch_pt.x + dx, pitch_pt.y - dy)],
            Stroke::new(1.3_f32, c_loa),
        );
        painter.circle_filled(pitch_pt, 3.5, c_loa);

        // 中心点标记
        painter.circle_filled(o1, 3.0, c1);
        painter.circle_filled(o2, 3.0, c2);
        let text_col = if self.dark_mode { Color32::WHITE } else { Color32::from_rgb(30, 41, 59) };
        painter.text(
            o1 + Vec2::new(0.0, 12.0),
            egui::Align2::CENTER_TOP,
            format!("O1 (z1={})", res.g1.z),
            FontId::proportional(11.5),
            c1,
        );
        painter.text(
            o2 + Vec2::new(0.0, 12.0),
            egui::Align2::CENTER_TOP,
            format!("O2 (z2={})", res.g2.z),
            FontId::proportional(11.5),
            c2,
        );

        // 中心距标注
        let dim_y = rect.top() + 18.0;
        painter.line_segment([Pos2::new(o1.x, dim_y), Pos2::new(o2.x, dim_y)], Stroke::new(1.2_f32, text_col));
        painter.line_segment([Pos2::new(o1.x, dim_y - 4.0), Pos2::new(o1.x, dim_y + 4.0)], Stroke::new(1.2_f32, text_col));
        painter.line_segment([Pos2::new(o2.x, dim_y - 4.0), Pos2::new(o2.x, dim_y + 4.0)], Stroke::new(1.2_f32, text_col));
        painter.text(
            Pos2::new((o1.x + o2.x) * 0.5, dim_y - 2.0),
            egui::Align2::CENTER_BOTTOM,
            format!("a' = {:.3} mm", res.a_prime),
            FontId::proportional(11.5),
            text_col,
        );
    }

    fn draw_tab_report(&mut self, ui: &mut egui::Ui, res: &GearResult, acc: &AccuracyResult) {
        let mut text = report::generate_text_report(&self.input, res, acc);

        ui.horizontal(|ui| {
            if ui.button("复制报告文本").clicked() {
                ui.ctx().copy_text(text.clone());
                self.status_msg = Some(("已复制完整计算报告到剪贴板".into(), false));
            }
            if ui.button("导出 TXT 报告").clicked() {
                if let Some(path) = pick_save_path("齿轮计算报告.txt", "txt") {
                    match std::fs::write(&path, &text) {
                        Ok(_) => {
                            self.status_msg = Some((format!("已保存：{}", path.display()), false));
                        }
                        Err(e) => {
                            self.status_msg = Some((format!("保存失败：{e}"), true));
                        }
                    }
                }
            }
            if ui.button("导出 CSV 表格").clicked() {
                if let Some(path) = pick_save_path("齿轮计算结果.csv", "csv") {
                    let csv = report::generate_csv_report(res, acc);
                    match std::fs::write(&path, csv) {
                        Ok(_) => {
                            self.status_msg = Some((format!("已保存：{}", path.display()), false));
                        }
                        Err(e) => {
                            self.status_msg = Some((format!("保存失败：{e}"), true));
                        }
                    }
                }
            }
        });
        ui.add_space(6.0);

        ui.add(
            egui::TextEdit::multiline(&mut text)
                .font(egui::TextStyle::Monospace)
                .desired_width(f32::INFINITY)
                .desired_rows(32)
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
    section_box_raw(ui, fill.r() < 128, accent, fill, stroke, title, body);
}

fn badge(ui: &mut egui::Ui, label: &str, ok: bool) {
    status_badge(ui, label, ok, "通过", "需复核");
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}

impl<T> Pipe for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_tabs_and_presets_render_without_panic() {
        let ctx = egui::Context::default();
        crate::ui_common::install_chinese_fonts(&ctx);
        crate::ui_common::apply_theme(&ctx, false);

        let presets = [
            GearInput::default(),
            GearInput {
                mesh_type: MeshType::External,
                mn: 3.0,
                z1: 18,
                z2: 53,
                alpha_n_deg: 20.0,
                beta_deg: 15.0,
                b1: 45.0,
                b2: 40.0,
                shift_mode: ShiftMode::ByCenterDistance,
                a_prime_target: 112.0,
                auto_split_x: true,
                power_kw: 22.0,
                speed_n1_rpm: 1450.0,
                ..GearInput::default()
            },
            GearInput {
                mesh_type: MeshType::Internal,
                mn: 2.5,
                z1: 18,
                z2: 60,
                beta_deg: 0.0,
                b1: 32.0,
                b2: 28.0,
                shift_mode: ShiftMode::ByCoefficients,
                x1: 0.25,
                x2: 0.25,
                shaper: calc::ShaperCutterInput {
                    enabled: true,
                    z0: 24,
                    x0: 0.0,
                    ha0_star: 1.25,
                    c0_star: 0.0,
                },
                ..GearInput::default()
            },
        ];

        let mut app = GearApp::new();
        for preset in presets {
            app.input = preset;
            app.recalculate();
            let res = app.last_result.clone().unwrap();
            let acc = app.last_acc.clone().unwrap();
            for tab in [
                Tab::AllScroll,
                Tab::Geometry,
                Tab::Measurement,
                Tab::Accuracy,
                Tab::ForceAndPlot,
                Tab::Report,
            ] {
                app.active_tab = tab;
                let mut raw = egui::RawInput::default();
                raw.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 840.0)));
                let full_out = ctx.run(raw, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| match app.active_tab {
                        Tab::AllScroll => {
                            app.draw_tab_geometry(ui, &res, &acc);
                            let _ = app.draw_tab_measurement(ui, &res);
                            app.draw_tab_accuracy(ui, &acc);
                            app.draw_tab_force_and_plot(ui, &res);
                        }
                        Tab::Geometry => app.draw_tab_geometry(ui, &res, &acc),
                        Tab::Measurement => { let _ = app.draw_tab_measurement(ui, &res); }
                        Tab::Accuracy => app.draw_tab_accuracy(ui, &acc),
                        Tab::ForceAndPlot => app.draw_tab_force_and_plot(ui, &res),
                        Tab::Report => app.draw_tab_report(ui, &res, &acc),
                    });
                });
                assert!(!full_out.shapes.is_empty());
            }
        }
    }
}
