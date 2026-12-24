//! 顶层壳程序 `ToolboxApp`：统一调度四个常驻模块、跨模块参数带入，以及历史记录与退出状态自动持久化。

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Color32, CornerRadius, Layout, RichText, ScrollArea, Stroke};

use crate::din5480::calc::DinPartType;
use crate::din5480::Din5480App;
use crate::gear::{self, GearApp};
use crate::history::{HistoryPayload, ModuleId, SessionState, StoreData};
use crate::span_pin::calc::GearKind;
use crate::span_pin::SpanPinApp;
use crate::spline::SplineApp;
use crate::ui_common::{apply_theme, install_chinese_fonts};

pub struct ToolboxApp {
    active: ModuleId,
    dark_mode: bool,
    gear: GearApp,
    spline: SplineApp,
    din5480: Din5480App,
    span_pin: SpanPinApp,
    store: StoreData,
    store_path: PathBuf,
    show_history: bool,
    history_filter: Option<ModuleId>,
    toast: Option<(String, bool, Instant)>,
}

impl ToolboxApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_chinese_fonts(&cc.egui_ctx);
        let store_path = StoreData::storage_path();
        let store = StoreData::load_from_path(&store_path);

        let mut app = Self {
            active: ModuleId::Gear,
            dark_mode: false,
            gear: GearApp::new(),
            spline: SplineApp::new(),
            din5480: Din5480App::new(),
            span_pin: SpanPinApp::new(),
            store,
            store_path,
            show_history: false,
            history_filter: None,
            toast: None,
        };

        if app.store.auto_restore {
            if let Some(session) = app.store.last_session.clone() {
                app.active = session.active_module;
                app.dark_mode = session.dark_mode;
                app.gear.load_state(session.gear_input, session.gear_acc);
                app.spline.load_state(session.spline_input);
                app.din5480.load_state(session.din5480_input);
                app.span_pin.load_state(session.span_pin_input);
                app.toast = Some(("已自动恢复上次关闭前的计算参数".into(), false, Instant::now()));
            }
        }

        apply_theme(&cc.egui_ctx, app.dark_mode);
        app
    }

    fn current_session(&self) -> SessionState {
        SessionState {
            active_module: self.active,
            dark_mode: self.dark_mode,
            gear_input: self.gear.input.clone(),
            gear_acc: self.gear.acc_input.clone(),
            spline_input: self.spline.input.clone(),
            din5480_input: self.din5480.input.clone(),
            span_pin_input: self.span_pin.input.clone(),
        }
    }

    fn current_snapshot(&self, module: ModuleId) -> (String, HistoryPayload) {
        match module {
            ModuleId::Gear => (
                self.gear.summary_text(),
                HistoryPayload::Gear {
                    input: self.gear.input.clone(),
                    acc: self.gear.acc_input.clone(),
                },
            ),
            ModuleId::Spline => (
                self.spline.summary_text(),
                HistoryPayload::Spline {
                    input: self.spline.input.clone(),
                },
            ),
            ModuleId::Din5480 => (
                self.din5480.summary_text(),
                HistoryPayload::Din5480 {
                    input: self.din5480.input.clone(),
                },
            ),
            ModuleId::SpanPin => (
                self.span_pin.summary_text(),
                HistoryPayload::SpanPin {
                    input: self.span_pin.input.clone(),
                },
            ),
        }
    }

    fn save_current_to_history(&mut self, silent: bool) {
        let (summary, payload) = self.current_snapshot(self.active);
        let added = self.store.push_entry(summary.clone(), payload);
        self.store.last_session = Some(self.current_session());
        match self.store.save_to_path(&self.store_path) {
            Ok(_) => {
                if !silent {
                    let msg = if added {
                        format!("已保存历史：{summary}")
                    } else {
                        format!("已更新最近记录：{summary}")
                    };
                    self.toast = Some((msg, false, Instant::now()));
                }
            }
            Err(e) => {
                self.toast = Some((e, true, Instant::now()));
            }
        }
    }

    fn persist_session_only(&mut self) {
        self.store.last_session = Some(self.current_session());
        let _ = self.store.save_to_path(&self.store_path);
    }

    fn apply_history_payload(&mut self, payload: HistoryPayload) {
        match payload {
            HistoryPayload::Gear { input, acc } => {
                self.gear.load_state(input, acc);
                self.active = ModuleId::Gear;
            }
            HistoryPayload::Spline { input } => {
                self.spline.load_state(input);
                self.active = ModuleId::Spline;
            }
            HistoryPayload::Din5480 { input } => {
                self.din5480.load_state(input);
                self.active = ModuleId::Din5480;
            }
            HistoryPayload::SpanPin { input } => {
                self.span_pin.load_state(input);
                self.active = ModuleId::SpanPin;
            }
        }
        self.persist_session_only();
        self.toast = Some((format!("已载入历史记录到「{}」", self.active.label()), false, Instant::now()));
    }

    fn draw_history_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_history;
        let mut load_idx: Option<usize> = None;
        let mut del_idx: Option<usize> = None;
        let mut clear_all = false;
        let mut save_prefs = false;

        egui::Window::new("最近计算历史记录")
            .open(&mut open)
            .resizable(true)
            .default_size([640.0, 460.0])
            .min_size([480.0, 320.0])
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label("筛选：");
                    ui.selectable_value(&mut self.history_filter, None, "全部");
                    for m in [
                        ModuleId::Gear,
                        ModuleId::Spline,
                        ModuleId::Din5480,
                        ModuleId::SpanPin,
                    ] {
                        ui.selectable_value(&mut self.history_filter, Some(m), m.label());
                    }
                });
                ui.separator();

                let count = self.store.entries.len();
                ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    let mut shown = 0usize;
                    for (i, entry) in self.store.entries.iter().enumerate() {
                        let m = entry.payload.module_id();
                        if let Some(f) = self.history_filter {
                            if m != f {
                                continue;
                            }
                        }
                        shown += 1;
                        let fill = if self.dark_mode {
                            Color32::from_rgb(42, 47, 56)
                        } else {
                            Color32::from_rgb(248, 250, 253)
                        };
                        let stroke = if self.dark_mode {
                            Color32::from_rgb(66, 74, 88)
                        } else {
                            Color32::from_rgb(214, 222, 232)
                        };
                        egui::Frame::new()
                            .fill(fill)
                            .stroke(Stroke::new(1.0_f32, stroke))
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(egui::Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("[{}]", m.label()))
                                                    .size(11.5)
                                                    .strong()
                                                    .color(if self.dark_mode {
                                                        Color32::from_rgb(147, 197, 253)
                                                    } else {
                                                        Color32::from_rgb(28, 92, 166)
                                                    }),
                                            );
                                            ui.label(
                                                RichText::new(&entry.timestamp).size(11.0).weak(),
                                            );
                                        });
                                        ui.label(RichText::new(&entry.summary).size(12.5).monospace());
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.small_button("删除").clicked() {
                                            del_idx = Some(i);
                                        }
                                        if ui.button("载入").clicked() {
                                            load_idx = Some(i);
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                    if shown == 0 {
                        ui.add_space(20.0);
                        ui.label(
                            RichText::new(if count == 0 {
                                "暂无历史记录。点击顶栏「保存记录」或正常关闭软件时会自动记录。"
                            } else {
                                "当前筛选下没有历史记录。"
                            })
                            .weak(),
                        );
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .checkbox(&mut self.store.auto_restore, "启动时自动恢复上次关闭状态")
                        .changed()
                    {
                        save_prefs = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("清空历史").clicked() && !self.store.entries.is_empty() {
                            clear_all = true;
                        }
                    });
                });
                ui.label(
                    RichText::new(format!("存储位置：{}", self.store_path.display()))
                        .size(10.5)
                        .weak(),
                );
            });

        self.show_history = open;

        if let Some(i) = load_idx {
            if let Some(entry) = self.store.entries.get(i).cloned() {
                self.apply_history_payload(entry.payload);
                self.show_history = false;
            }
        }
        if let Some(i) = del_idx {
            if i < self.store.entries.len() {
                self.store.entries.remove(i);
                let _ = self.store.save_to_path(&self.store_path);
            }
        }
        if clear_all {
            self.store.entries.clear();
            let _ = self.store.save_to_path(&self.store_path);
            self.toast = Some(("已清空历史记录".into(), false, Instant::now()));
        }
        if save_prefs {
            let _ = self.store.save_to_path(&self.store_path);
        }
    }
}

impl eframe::App for ToolboxApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_current_to_history(true);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let prev_active = self.active;

        // 1. 顶部第一行：工具箱标题 + 4 个模块切换 + 深浅色模式
        egui::TopBottomPanel::top("toolbox_top_bar")
            .exact_height(40.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("机械传动件工具箱")
                            .size(15.5)
                            .strong()
                            .color(if self.dark_mode {
                                Color32::from_rgb(147, 197, 253)
                            } else {
                                Color32::from_rgb(28, 92, 166)
                            }),
                    );
                    ui.separator();

                    ui.selectable_value(
                        &mut self.active,
                        ModuleId::Gear,
                        RichText::new("渐开线圆柱齿轮 (GB 10095)").size(13.0).strong(),
                    );
                    ui.selectable_value(
                        &mut self.active,
                        ModuleId::Spline,
                        RichText::new("渐开线花键 (GB/T 3478)").size(13.0).strong(),
                    );
                    ui.selectable_value(
                        &mut self.active,
                        ModuleId::Din5480,
                        RichText::new("DIN 5480 花键").size(13.0).strong(),
                    );
                    ui.selectable_value(
                        &mut self.active,
                        ModuleId::SpanPin,
                        RichText::new("公法线与量棒距偏差").size(13.0).strong(),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.0);
                        if ui
                            .button(if self.dark_mode { "浅色模式" } else { "深色模式" })
                            .clicked()
                        {
                            self.dark_mode = !self.dark_mode;
                            apply_theme(ctx, self.dark_mode);
                            self.persist_session_only();
                        }
                    });
                });
            });

        if self.active != prev_active {
            self.toast = None;
            self.persist_session_only();
        }

        // 顶部第二行：当前模块预设 + 跨模块带入 + 右侧历史记录入口
        egui::TopBottomPanel::top("toolbox_preset_bar")
            .exact_height(32.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(6.0);
                    ui.label(RichText::new("快捷操作：").size(12.0).weak());
                    match self.active {
                        ModuleId::Gear => {
                            self.gear.show_presets(ui);
                            ui.separator();
                            if ui.button("→ 小齿轮带入公法线/量棒距").clicked() {
                                if let (Ok(res), Some(acc)) =
                                    (&self.gear.last_result, &self.gear.last_acc)
                                {
                                    let code_info = if acc.g1.is_manual_es {
                                        None
                                    } else {
                                        Some((
                                            self.gear.acc_input.tooth_thickness_code,
                                            self.gear.acc_input.tooth_tol_code,
                                            self.gear.acc_input.grade_g1,
                                        ))
                                    };
                                    let msg = self.span_pin.apply_external_params(
                                        GearKind::External,
                                        res.mn,
                                        res.g1.z,
                                        res.alpha_n_deg,
                                        res.beta_deg,
                                        res.g1.x,
                                        res.ha_star,
                                        res.c_star,
                                        res.g1.b,
                                        acc.g1.ess_um / 1000.0,
                                        acc.g1.esi_um / 1000.0,
                                        Some(res.g1.pin_d),
                                        code_info,
                                        Some(acc.g1.fw_um),
                                        Some(res.a_prime),
                                        "渐开线圆柱齿轮·小齿轮",
                                    );
                                    self.active = ModuleId::SpanPin;
                                    self.toast = Some((msg, false, Instant::now()));
                                    self.persist_session_only();
                                }
                            }
                            if ui.button("→ 大齿轮带入公法线/量棒距").clicked() {
                                if let (Ok(res), Some(acc)) =
                                    (&self.gear.last_result, &self.gear.last_acc)
                                {
                                    let code_info = if acc.g2.is_manual_es {
                                        None
                                    } else {
                                        Some((
                                            self.gear.acc_input.tooth_thickness_code,
                                            self.gear.acc_input.tooth_tol_code,
                                            self.gear.acc_input.grade_g1,
                                        ))
                                    };
                                    let (kind, ess_mm, esi_mm) = if res.g2.is_internal {
                                        // 内齿轮：齿厚减薄(负值)等效于齿槽宽增大(正值)
                                        (
                                            GearKind::Internal,
                                            -acc.g2.esi_um / 1000.0,
                                            -acc.g2.ess_um / 1000.0,
                                        )
                                    } else {
                                        (
                                            GearKind::External,
                                            acc.g2.ess_um / 1000.0,
                                            acc.g2.esi_um / 1000.0,
                                        )
                                    };
                                    let msg = self.span_pin.apply_external_params(
                                        kind,
                                        res.mn,
                                        res.g2.z,
                                        res.alpha_n_deg,
                                        res.beta_deg,
                                        res.g2.x,
                                        res.ha_star,
                                        res.c_star,
                                        res.g2.b,
                                        ess_mm,
                                        esi_mm,
                                        Some(res.g2.pin_d),
                                        code_info,
                                        Some(acc.g2.fw_um),
                                        Some(res.a_prime),
                                        "渐开线圆柱齿轮·大齿轮",
                                    );
                                    self.active = ModuleId::SpanPin;
                                    self.toast = Some((msg, false, Instant::now()));
                                    self.persist_session_only();
                                }
                            }
                        }
                        ModuleId::Spline => {
                            self.spline.show_presets(ui);
                            ui.separator();
                            if ui.button("→ 带入内花键量棒距").clicked() {
                                if let Ok(res) = &self.spline.last_result {
                                    let (ha_s, c_s) = if (res.alpha_deg - 45.0).abs() < 1.0 {
                                        (0.4, 0.2)
                                    } else if (res.alpha_deg - 37.5).abs() < 1.0 {
                                        (0.45, 0.25)
                                    } else {
                                        (0.5, if res.root_form == crate::spline::calc::RootForm::Fillet { 0.4 } else { 0.25 })
                                    };
                                    let msg = self.span_pin.apply_external_params(
                                        GearKind::Internal,
                                        res.m,
                                        res.z,
                                        res.alpha_deg,
                                        0.0,
                                        res.x,
                                        ha_s,
                                        c_s,
                                        self.spline.input.fit_length,
                                        res.e_max - res.e_basic,
                                        res.e_min - res.e_basic,
                                        Some(res.pin_int),
                                        None,
                                        None,
                                        None,
                                        "渐开线花键·内花键",
                                    );
                                    self.active = ModuleId::SpanPin;
                                    self.toast = Some((msg, false, Instant::now()));
                                    self.persist_session_only();
                                }
                            }
                            if ui.button("→ 带入外花键公法线/量棒距").clicked() {
                                if let Ok(res) = &self.spline.last_result {
                                    let (ha_s, c_s) = if (res.alpha_deg - 45.0).abs() < 1.0 {
                                        (0.4, 0.2)
                                    } else if (res.alpha_deg - 37.5).abs() < 1.0 {
                                        (0.45, 0.25)
                                    } else {
                                        (0.5, if res.root_form == crate::spline::calc::RootForm::Fillet { 0.4 } else { 0.25 })
                                    };
                                    let msg = self.span_pin.apply_external_params(
                                        GearKind::External,
                                        res.m,
                                        res.z,
                                        res.alpha_deg,
                                        0.0,
                                        res.x,
                                        ha_s,
                                        c_s,
                                        self.spline.input.fit_length,
                                        res.s_max - res.e_basic,
                                        res.s_min - res.e_basic,
                                        Some(res.pin_ext),
                                        None,
                                        None,
                                        None,
                                        "渐开线花键·外花键",
                                    );
                                    self.active = ModuleId::SpanPin;
                                    self.toast = Some((msg, false, Instant::now()));
                                    self.persist_session_only();
                                }
                            }
                        }
                        ModuleId::Din5480 => {
                            self.din5480.show_presets(ui);
                            ui.separator();
                            if ui.button("→ 带入公法线与量棒距").clicked() {
                                if let Ok(res) = &self.din5480.last_result {
                                    let kind = if res.part_type == DinPartType::Internal {
                                        GearKind::Internal
                                    } else {
                                        GearKind::External
                                    };
                                    let msg = self.span_pin.apply_external_params(
                                        kind,
                                        res.m,
                                        res.z,
                                        res.alpha_deg,
                                        res.beta_deg,
                                        res.x,
                                        res.ha_star,
                                        res.cn_star,
                                        self.din5480.input.fit_length,
                                        res.s_or_e_max - res.s_or_e_basic,
                                        res.s_or_e_min - res.s_or_e_basic,
                                        Some(res.pin_d),
                                        None,
                                        None,
                                        None,
                                        &res.designation,
                                    );
                                    self.active = ModuleId::SpanPin;
                                    self.toast = Some((msg, false, Instant::now()));
                                    self.persist_session_only();
                                }
                            }
                        }
                        ModuleId::SpanPin => self.span_pin.show_presets(ui),
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.0);
                        let hist_label = format!("历史记录 ({})", self.store.entries.len());
                        if ui.button(hist_label).clicked() {
                            self.show_history = !self.show_history;
                        }
                        if ui.button("保存记录").clicked() {
                            self.save_current_to_history(false);
                        }
                    });
                });
            });

        // 2. 底部统一状态栏（toast 显示 5 秒后自动消隐，避免永久遮挡模块状态）
        if let Some((_, _, ts)) = &self.toast {
            if ts.elapsed() >= Duration::from_secs(5) {
                self.toast = None;
            }
        }
        egui::TopBottomPanel::bottom("toolbox_status_bar")
            .exact_height(26.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(6.0);
                    let (msg, is_err) = if let Some((m, err, _)) = &self.toast {
                        (m.clone(), *err)
                    } else {
                        match self.active {
                            ModuleId::Gear => self.gear.status_text(),
                            ModuleId::Spline => self.spline.status_text(),
                            ModuleId::Din5480 => self.din5480.status_text(),
                            ModuleId::SpanPin => self.span_pin.status_text(),
                        }
                    };
                    let color = if is_err {
                        Color32::from_rgb(185, 28, 28)
                    } else if self.dark_mode {
                        Color32::from_rgb(165, 175, 190)
                    } else {
                        Color32::from_rgb(92, 106, 118)
                    };
                    ui.label(RichText::new(msg).size(12.0).color(color));
                });
            });

        // 3. 主工作区分发（四个模块状态同时常驻内存）
        let _ = gear::calc::MeshType::External;
        match self.active {
            ModuleId::Gear => self.gear.show_body(ctx, self.dark_mode),
            ModuleId::Spline => self.spline.show_body(ctx, self.dark_mode),
            ModuleId::Din5480 => self.din5480.show_body(ctx, self.dark_mode),
            ModuleId::SpanPin => self.span_pin.show_body(ctx, self.dark_mode),
        }

        // 4. 历史记录悬浮窗口
        if self.show_history {
            self.draw_history_window(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gear_dual_code_forwards_to_span_pin() {
        use crate::gear::gb10095::{ToothThicknessCode, ToothToleranceCode};
        use crate::span_pin::calc::DeviationMode;

        let mut gear = GearApp::new();
        gear.acc_input.grade_g1 = 8;
        gear.acc_input.tooth_thickness_code = ToothThicknessCode::J;
        gear.acc_input.tooth_tol_code = ToothToleranceCode::L;
        gear.load_state(gear.input.clone(), gear.acc_input.clone());
        let res = gear.last_result.as_ref().unwrap();
        let acc = gear.last_acc.as_ref().unwrap();

        let mut sp = SpanPinApp::new();
        sp.apply_external_params(
            GearKind::External,
            res.mn,
            res.g1.z,
            res.alpha_n_deg,
            res.beta_deg,
            res.g1.x,
            res.ha_star,
            res.c_star,
            res.g1.b,
            acc.g1.ess_um / 1000.0,
            acc.g1.esi_um / 1000.0,
            Some(res.g1.pin_d),
            Some((
                gear.acc_input.tooth_thickness_code,
                gear.acc_input.tooth_tol_code,
                gear.acc_input.grade_g1,
            )),
            Some(acc.g1.fw_um),
            Some(res.a_prime),
            "渐开线圆柱齿轮·小齿轮",
        );
        assert_eq!(sp.input.dev_mode, DeviationMode::ByCode);
        assert_eq!(sp.input.es_code, ToothThicknessCode::J);
        assert_eq!(sp.input.ei_code, ToothToleranceCode::L);
        assert_eq!(sp.input.tol_grade, 8);
        assert!((sp.input.direct_ess_mm - acc.g1.ess_um / 1000.0).abs() < 1e-6);
        assert!((sp.input.direct_esi_mm - acc.g1.esi_um / 1000.0).abs() < 1e-6);
        // 带入真实中心距后，SpanPin ByCode 计算出的 Ess/Esi 应与齿轮模块完全一致
        let sp_res = sp.last_result.as_ref().unwrap();
        assert!((sp_res.ess_mm - acc.g1.ess_um / 1000.0).abs() < 1e-6);
        assert!((sp_res.esi_mm - acc.g1.esi_um / 1000.0).abs() < 1e-6);

        // 验证 DIN 5480 N 120×3×38×9H 内花键（含正变位 x=+0.45）带入 SpanPin 后棒间距精确一致
        let mut din = Din5480App::new();
        din.input.part_type = DinPartType::Internal;
        din.input.m = 3.0;
        din.input.z = 38;
        din.input.d_ref = 120.0;
        din.input.tol_grade = 9;
        din.input.int_zone = crate::din5480::calc::DinIntZone::H;
        din.input.custom_pin_d = Some(5.25);
        din.load_state(din.input.clone());
        let dr = din.last_result.as_ref().unwrap();
        sp.apply_external_params(
            GearKind::Internal,
            dr.m,
            dr.z,
            dr.alpha_deg,
            dr.beta_deg,
            dr.x,
            dr.ha_star,
            dr.cn_star,
            din.input.fit_length,
            dr.s_or_e_max - dr.s_or_e_basic,
            dr.s_or_e_min - dr.s_or_e_basic,
            Some(dr.pin_d),
            None,
            None,
            None,
            &dr.designation,
        );
        let sp_din = sp.last_result.as_ref().unwrap();
        assert!((sp_din.m_min - dr.m_min).abs() < 1e-4, "m_min {} vs {}", sp_din.m_min, dr.m_min);
        assert!((sp_din.m_max - dr.m_max).abs() < 1e-4, "m_max {} vs {}", sp_din.m_max, dr.m_max);

        // 验证齿轮 2022 版报告包含新增分项且不含硬编码 88 标题
        let txt = crate::gear::report::generate_text_report(&gear.input, res, acc);
        assert!(txt.contains("GB/T 10095.1—2022"));
        assert!(txt.contains("ffαT"));
        assert!(txt.contains("fuT"));
        assert!(txt.contains("εγ"));

        // 验证带变位内齿轮在 Gear 与 SpanPin 中的理论棒间距 M_basic 完全一致
        let mut int_gear = GearApp::new();
        int_gear.input.mesh_type = crate::gear::calc::MeshType::Internal;
        int_gear.input.mn = 2.5;
        int_gear.input.z1 = 18;
        int_gear.input.z2 = 60;
        int_gear.input.x1 = 0.2;
        int_gear.input.x2 = 0.6;
        int_gear.load_state(int_gear.input.clone(), int_gear.acc_input.clone());
        let ig = int_gear.last_result.as_ref().unwrap();
        let ia = int_gear.last_acc.as_ref().unwrap();
        sp.apply_external_params(
            GearKind::Internal,
            ig.mn,
            ig.g2.z,
            ig.alpha_n_deg,
            ig.beta_deg,
            ig.g2.x,
            ig.ha_star,
            ig.c_star,
            ig.g2.b,
            -ia.g2.esi_um / 1000.0,
            -ia.g2.ess_um / 1000.0,
            Some(ig.g2.pin_d),
            None,
            Some(ia.g2.fw_um),
            Some(ig.a_prime),
            "内齿轮测试",
        );
        let sp_ig = sp.last_result.as_ref().unwrap();
        assert!(
            (sp_ig.m_basic - ig.g2.over_pins_m).abs() < 1e-6,
            "internal gear M mismatch: span_pin={} vs gear={}",
            sp_ig.m_basic,
            ig.g2.over_pins_m
        );

        // 验证带附加齿隙 backlash_factor 的外花键带入 SpanPin 后 Me_min/Me_max/Wk 完全一致
        let mut spl = SplineApp::new();
        spl.input.backlash_factor = 0.04;
        spl.load_state(spl.input.clone());
        let sr = spl.last_result.as_ref().unwrap();
        sp.apply_external_params(
            GearKind::External,
            sr.m,
            sr.z,
            sr.alpha_deg,
            0.0,
            sr.x,
            0.5,
            0.25,
            spl.input.fit_length,
            sr.s_max - sr.e_basic,
            sr.s_min - sr.e_basic,
            Some(sr.pin_ext),
            None,
            None,
            None,
            "外花键测试",
        );
        let sp_sr = sp.last_result.as_ref().unwrap();
        assert!((sp_sr.m_min - sr.me_min).abs() < 1e-6);
        assert!((sp_sr.m_max - sr.me_max).abs() < 1e-6);
        assert!((sp_sr.wk_min - sr.wk_min).abs() < 1e-6);
        assert!((sp_sr.wk_max - sr.wk_max).abs() < 1e-6);
    }

    #[test]
    fn test_toolbox_renders_all_four_modules_and_history() {
        let ctx = egui::Context::default();
        install_chinese_fonts(&ctx);
        apply_theme(&ctx, false);

        let mut app = ToolboxApp {
            active: ModuleId::Gear,
            dark_mode: false,
            gear: GearApp::new(),
            spline: SplineApp::new(),
            din5480: Din5480App::new(),
            span_pin: SpanPinApp::new(),
            store: StoreData::default(),
            store_path: PathBuf::from("test_unused.json"),
            show_history: true,
            history_filter: None,
            toast: None,
        };
        let (sum, payload) = app.current_snapshot(ModuleId::Din5480);
        app.store.push_entry(sum, payload);

        for m in [
            ModuleId::Gear,
            ModuleId::Spline,
            ModuleId::Din5480,
            ModuleId::SpanPin,
        ] {
            app.active = m;
            let mut raw = egui::RawInput::default();
            raw.screen_rect = Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1280.0, 840.0),
            ));
            let out = ctx.run(raw, |ctx| {
                match app.active {
                    ModuleId::Gear => app.gear.show_body(ctx, false),
                    ModuleId::Spline => app.spline.show_body(ctx, false),
                    ModuleId::Din5480 => app.din5480.show_body(ctx, false),
                    ModuleId::SpanPin => app.span_pin.show_body(ctx, false),
                }
                app.draw_history_window(ctx);
            });
            assert!(!out.shapes.is_empty());
        }
    }
}
