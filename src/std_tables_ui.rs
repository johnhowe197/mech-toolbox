//! 软件内置「标准查表参考」悬浮弹窗：
//! 直接读取各模块运行时的同一份官方查表常量（GB 10095-88 / GB/T 3478.1-2008 / DIN 5480-1:2006），
//! 支持像翻纸质标准一样逐表浏览、人工抽查核对，并自动高亮当前计算参数命中的行与列。

use eframe::egui::{self, Color32, CornerRadius, RichText, ScrollArea, Stroke};

use crate::din5480::calc::{
    self as din_calc, Din5480Input, DinExtZone, DinIntZone, DinPartType,
};
use crate::din5480::part2_pins::DIN5480_2_SPECS;
use crate::din5480::tables::{
    self as din_tbl, DinProcess, DEV_SERIES_EXT_A, DEV_SERIES_EXT_B, DEV_SERIES_EXT_C,
    DEV_SERIES_EXT_D, DEV_SERIES_EXT_M, DEV_SERIES_EXT_N, DEV_SERIES_EXT_P, DEV_SERIES_EXT_R,
    DEV_SERIES_EXT_S, DEV_SERIES_EXT_T, DEV_SERIES_EXT_U, DEV_SERIES_EXT_V, DEV_SERIES_NEG_J,
    DEV_SERIES_NEG_K, DEV_SERIES_NEG_M, DEV_SERIES_POS_F, DEV_SERIES_POS_G, DEV_SERIES_ZERO,
    DIN5480_1_TABLE1_MODS, DIN5480_1_TABLE1_ROWS, DIN5480_1_TABLE2_MODS, DIN5480_1_TABLE2_ROWS,
    DIN5480_2_TABLE1, DIN_TOL_TABLE, TABLE_CF_MIN,
};
use crate::gear::gb10095::{
    md_row_index, ToothThicknessCode, TABLE_FA_CENTER, TABLE_FF, TABLE_FPB, TABLE_FPT,
    TABLE_FP_CUM, TABLE_FR_88, TABLE_FW_88, TABLE_F_BETA,
};
use crate::history::ModuleId;
use crate::spline::gb3478_2008::{
    diam_band_idx, FrGrade, TABLE22_FBETA_UM, TABLE23_ESV_UM, TABLE24_RADIAL_DEV_UM,
    TABLE25_IT_UM, TABLE_B1_FR_UM,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdGroup {
    Gb10095_88,
    Gb3478_2008,
    Din5480_2006,
}

impl StdGroup {
    fn label(self) -> &'static str {
        match self {
            StdGroup::Gb10095_88 => "GB 10095-88 齿轮",
            StdGroup::Gb3478_2008 => "GB/T 3478.1-2008 花键",
            StdGroup::Din5480_2006 => "DIN 5480-1:2006 花键",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gb88Table {
    Fp,
    Fr,
    Fw,
    Ff,
    Fpt,
    Fpb,
    FBeta,
    Fa,
    ToothCode,
}

impl Gb88Table {
    const ALL: &'static [Gb88Table] = &[
        Gb88Table::Fp,
        Gb88Table::Fr,
        Gb88Table::Fw,
        Gb88Table::Ff,
        Gb88Table::Fpt,
        Gb88Table::Fpb,
        Gb88Table::FBeta,
        Gb88Table::Fa,
        Gb88Table::ToothCode,
    ];
    fn label(self) -> &'static str {
        match self {
            Gb88Table::Fp => "表1 Fp",
            Gb88Table::Fr => "表2 Fr",
            Gb88Table::Fw => "表C1 Fw",
            Gb88Table::Ff => "表4 ff",
            Gb88Table::Fpt => "表5 ±fpt",
            Gb88Table::Fpb => "表6 ±fpb",
            Gb88Table::FBeta => "表7 Fβ",
            Gb88Table::Fa => "表10 ±fa",
            Gb88Table::ToothCode => "表11 C~S",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gb3478Table {
    Table22FBeta,
    Table23Esv,
    Table24Die,
    Table25It,
    TableB1Fr,
}

impl Gb3478Table {
    const ALL: &'static [Gb3478Table] = &[
        Gb3478Table::Table22FBeta,
        Gb3478Table::Table23Esv,
        Gb3478Table::Table24Die,
        Gb3478Table::Table25It,
        Gb3478Table::TableB1Fr,
    ];
    fn label(self) -> &'static str {
        match self {
            Gb3478Table::Table22FBeta => "表22 Fβ",
            Gb3478Table::Table23Esv => "表23 esv",
            Gb3478Table::Table24Die => "表24 Die径向偏差",
            Gb3478Table::Table25It => "表25 IT10~12",
            Gb3478Table::TableB1Fr => "表B.1 Fr跳动",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DinTable {
    Part2Lookup,
    Table1Preferred,
    Table2Preferred,
    Table7AeAs,
    Table7Tg,
    Table4CfMin,
    Table5And9,
    Table3And8,
}

impl DinTable {
    const ALL: &'static [DinTable] = &[
        DinTable::Part2Lookup,
        DinTable::Table1Preferred,
        DinTable::Table2Preferred,
        DinTable::Table7AeAs,
        DinTable::Table7Tg,
        DinTable::Table4CfMin,
        DinTable::Table5And9,
        DinTable::Table3And8,
    ];
    fn label(self) -> &'static str {
        match self {
            DinTable::Part2Lookup => "5480-2 规格速查(可代入)",
            DinTable::Table1Preferred => "表1 优选(dB 6~58)",
            DinTable::Table2Preferred => "表2 优选(dB 60~500)",
            DinTable::Table7AeAs => "表7(上) Ae/As偏差",
            DinTable::Table7Tg => "表7(下) TG公差表",
            DinTable::Table4CfMin => "表4 cFmin",
            DinTable::Table5And9 => "表5 顶根 & 表9 配合",
            DinTable::Table3And8 => "表3/5480-2表1/表8",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part2ViewMode {
    Inspection,
    Nominal,
    Both,
}

#[derive(Debug, Clone)]
struct Part2CalcRow {
    db: u16,
    z: u16,
    d: f64,
    db_circ: f64,
    xm: f64,
    e2: f64,
    df2: f64,
    adf2: f64,
    dff2: f64,
    da2: f64,
    da1: f64,
    dff1: f64,
    df1: f64,
    adf1: f64,
    dm2: f64,
    m2: f64,
    a_star_m2: f64,
    dm1: f64,
    m1: f64,
    a_star_m1: f64,
    k: u32,
    wk: f64,
}

/// 查表弹窗向外发出的联动动作（如从 DIN 5480-2 速查表一键代入规格）
#[derive(Debug, Clone, Copy)]
pub enum StdTableAction {
    ApplyDin5480Spec { m: f64, d_ref: f64, z: u32 },
}

const PART2_MODULES_100: &[(u16, &str, u8, u8)] = &[
    (50,   "0.5",  2,  3),
    (60,   "0.6",  4,  5),
    (75,   "0.75", 6,  7),
    (80,   "0.8",  8,  9),
    (100,  "1",    10, 11),
    (125,  "1.25", 12, 13),
    (150,  "1.5",  14, 15),
    (175,  "1.75", 16, 17),
    (200,  "2",    18, 19),
    (250,  "2.5",  20, 21),
    (300,  "3",    22, 23),
    (400,  "4",    24, 25),
    (500,  "5",    26, 27),
    (600,  "6",    28, 29),
    (800,  "8",    30, 31),
    (1000, "10",   32, 33),
];

/// 当前软件实时计算上下文，用于在标准原表中高亮命中的单元格
#[derive(Debug, Clone)]
pub struct StdTablesContext {
    // Gear GB 10095-88
    pub gear_mn: f64,
    pub gear_d1: f64,
    pub gear_d2: f64,
    pub gear_b1: f64,
    pub gear_b2: f64,
    pub gear_a_prime: f64,
    pub gear_g1: u8,
    pub gear_g2: u8,
    pub gear_g3: u8,
    pub gear_gfa: u8,
    pub gear_es_code: ToothThicknessCode,
    pub gear_ei_code_short: &'static str,

    // Spline GB/T 3478.1-2008
    pub spline_m: f64,
    pub spline_d: f64,
    pub spline_l: f64,
    pub spline_grade: u8,
    pub spline_ext_short: &'static str,
    pub spline_fr_grade: FrGrade,

    // DIN 5480-1:2006
    pub din_part: DinPartType,
    pub din_m: f64,
    pub din_db: f64,
    pub din_d: f64,
    pub din_grade: u8,
    pub din_ext_zone: DinExtZone,
    pub din_int_zone: DinIntZone,
}

pub struct StdTablesWindow {
    pub open: bool,
    group: StdGroup,
    gb88_tbl: Gb88Table,
    gb3478_tbl: Gb3478Table,
    din_tbl: DinTable,
    part2_m100: u16,
    part2_view: Part2ViewMode,
    part2_cache: Option<(u16, Vec<Part2CalcRow>)>,
}

impl StdTablesWindow {
    pub fn new() -> Self {
        Self {
            open: false,
            group: StdGroup::Gb10095_88,
            gb88_tbl: Gb88Table::Fr,
            gb3478_tbl: Gb3478Table::Table23Esv,
            din_tbl: DinTable::Part2Lookup,
            part2_m100: 300,
            part2_view: Part2ViewMode::Inspection,
            part2_cache: None,
        }
    }

    fn ensure_part2_cache(&mut self) {
        let m100 = self.part2_m100;
        if self.part2_cache.as_ref().is_some_and(|(cm, _)| *cm == m100) {
            return;
        }
        let m = m100 as f64 / 100.0;
        let mut rows = Vec::new();
        for &(sm, db, z, _, _) in DIN5480_2_SPECS {
            if sm != m100 {
                continue;
            }
            let ext = din_calc::calculate(&Din5480Input {
                part_type: DinPartType::External,
                process: DinProcess::Hob,
                m,
                z: z as u32,
                d_ref: db as f64,
                custom_pin_d: None,
                ..Default::default()
            });
            let int = din_calc::calculate(&Din5480Input {
                part_type: DinPartType::Internal,
                process: DinProcess::Broach,
                m,
                z: z as u32,
                d_ref: db as f64,
                custom_pin_d: None,
                ..Default::default()
            });
            if let (Ok(e), Ok(i)) = (ext, int) {
                rows.push(Part2CalcRow {
                    db,
                    z,
                    d: e.d,
                    db_circ: e.db,
                    xm: e.xm,
                    e2: e.s_or_e_basic,
                    df2: i.df_theo,
                    adf2: i.adf_mm,
                    dff2: i.dff,
                    da2: i.da,
                    da1: e.da,
                    dff1: e.dff,
                    df1: e.df_theo,
                    adf1: e.adf_mm,
                    dm2: i.pin_d,
                    m2: i.m_basic,
                    a_star_m2: i.a_star_m,
                    dm1: e.pin_d,
                    m1: e.m_basic,
                    a_star_m1: e.a_star_m,
                    k: e.k,
                    wk: e.wk_basic,
                });
            }
        }
        self.part2_cache = Some((m100, rows));
    }

    /// 打开弹窗并自动切到当前工作模块对应的国标/德标
    pub fn open_for_module(&mut self, module: ModuleId) {
        self.open = true;
        self.group = match module {
            ModuleId::Gear | ModuleId::SpanPin => StdGroup::Gb10095_88,
            ModuleId::Spline => StdGroup::Gb3478_2008,
            ModuleId::Din5480 => StdGroup::Din5480_2006,
        };
    }

    pub fn show(&mut self, ctx: &egui::Context, dark: bool, live: &StdTablesContext) -> Option<StdTableAction> {
        let mut open = self.open;
        let mut action: Option<StdTableAction> = None;
        egui::Window::new("标准查表参考（程序内置原表 · 支持对照纸质标准抽查）")
            .open(&mut open)
            .resizable(true)
            .default_size([960.0, 600.0])
            .min_size([640.0, 380.0])
            .show(ctx, |ui| {
                // 顶层标准切换
                ui.horizontal_wrapped(|ui| {
                    for g in [StdGroup::Gb10095_88, StdGroup::Gb3478_2008, StdGroup::Din5480_2006] {
                        if ui
                            .selectable_label(self.group == g, RichText::new(g.label()).size(13.5).strong())
                            .clicked()
                        {
                            self.group = g;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (fill, stroke, fg) = hit_colors(dark, false);
                        egui::Frame::new()
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(3))
                            .inner_margin(egui::Margin::symmetric(6, 1))
                            .show(ui, |ui| {
                                ui.label(RichText::new("高亮格 = 当前参数命中值").size(11.0).strong().color(fg));
                            });
                    });
                });
                ui.separator();

                // 子表切换行
                ui.horizontal_wrapped(|ui| match self.group {
                    StdGroup::Gb10095_88 => {
                        for &t in Gb88Table::ALL {
                            if ui
                                .selectable_label(self.gb88_tbl == t, RichText::new(t.label()).size(12.0))
                                .clicked()
                            {
                                self.gb88_tbl = t;
                            }
                        }
                    }
                    StdGroup::Gb3478_2008 => {
                        for &t in Gb3478Table::ALL {
                            if ui
                                .selectable_label(self.gb3478_tbl == t, RichText::new(t.label()).size(12.0))
                                .clicked()
                            {
                                self.gb3478_tbl = t;
                            }
                        }
                    }
                    StdGroup::Din5480_2006 => {
                        for &t in DinTable::ALL {
                            if ui
                                .selectable_label(self.din_tbl == t, RichText::new(t.label()).size(12.0))
                                .clicked()
                            {
                                self.din_tbl = t;
                            }
                        }
                    }
                });
                ui.add_space(4.0);

                // DIN 5480-2 规格速查控制条（固定在滚动区上方）
                if self.group == StdGroup::Din5480_2006 && self.din_tbl == DinTable::Part2Lookup {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("选择模数 m：").strong());
                        let cur_lbl = PART2_MODULES_100
                            .iter()
                            .find(|&&(k, _, _, _)| k == self.part2_m100)
                            .map(|&(_, s, t_n, t_i)| format!("m = {s} mm (表{t_n}/表{t_i})"))
                            .unwrap_or_else(|| format!("m = {:.2}", self.part2_m100 as f64 / 100.0));
                        egui::ComboBox::from_id_salt("std_din5480_2_mod")
                            .width(175.0)
                            .selected_text(cur_lbl)
                            .show_ui(ui, |ui| {
                                for &(k, s, t_n, t_i) in PART2_MODULES_100 {
                                    ui.selectable_value(
                                        &mut self.part2_m100,
                                        k,
                                        format!("m = {s} mm（表 {t_n} 公称 / 表 {t_i} 检验）"),
                                    );
                                }
                            });
                        let live_m100 = (live.din_m * 100.0).round() as u16;
                        if PART2_MODULES_100.iter().any(|&(k, _, _, _)| k == live_m100)
                            && self.part2_m100 != live_m100
                            && ui.small_button(format!("跟随当前 m={:.2}", live.din_m)).clicked()
                        {
                            self.part2_m100 = live_m100;
                        }
                        ui.separator();
                        ui.selectable_value(&mut self.part2_view, Part2ViewMode::Inspection, "检验尺寸表 (表3~33)");
                        ui.selectable_value(&mut self.part2_view, Part2ViewMode::Nominal, "公称尺寸表 (表2~32)");
                        ui.selectable_value(&mut self.part2_view, Part2ViewMode::Both, "合并双表");
                    });
                    ui.add_space(4.0);
                    self.ensure_part2_cache();
                }

                // 滚动表格正文
                ScrollArea::both()
                    .id_salt(("std_tbl_scroll", self.group as u8, self.din_tbl as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.group {
                        StdGroup::Gb10095_88 => self.draw_gb88(ui, dark, live),
                        StdGroup::Gb3478_2008 => self.draw_gb3478(ui, dark, live),
                        StdGroup::Din5480_2006 => {
                            if let Some(act) = self.draw_din5480(ui, dark, live) {
                                action = Some(act);
                            }
                        }
                    });
            });
        self.open = open;
        action
    }

    fn draw_gb88(&self, ui: &mut egui::Ui, dark: bool, live: &StdTablesContext) {
        let muted = muted_col(dark);
        let r1_md = md_row_index(live.gear_mn, live.gear_d1);
        let r2_md = md_row_index(live.gear_mn, live.gear_d2);
        let c_g1 = (live.gear_g1.clamp(1, 12) - 1) as usize;
        let c_g2 = (live.gear_g2.clamp(1, 12) - 1) as usize;
        let c_g3 = (live.gear_g3.clamp(1, 12) - 1) as usize;

        match self.gb88_tbl {
            Gb88Table::Fp => {
                let hr1 = threshold_idx(TABLE_FP_CUM, live.gear_d1);
                let hr2 = threshold_idx(TABLE_FP_CUM, live.gear_d2);
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 1：齿距累积总公差 Fp (µm)  |  当前命中：小齿轮 d1={:.1} mm、大齿轮 d2={:.1} mm，第 I 组 {} 级",
                        live.gear_d1, live.gear_d2, live.gear_g1
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                draw_threshold_12_grid(ui, "std_gb88_fp", dark, "分度圆 d (mm)", TABLE_FP_CUM, &[(hr1, c_g1, false), (hr2, c_g1, true)]);
            }
            Gb88Table::Fw => {
                let hr1 = threshold_idx(TABLE_FW_88, live.gear_d1);
                let hr2 = threshold_idx(TABLE_FW_88, live.gear_d2);
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 C1：公法线长度变动公差 Fw (µm)  |  当前命中：d1={:.1} / d2={:.1} mm，第 I 组 {} 级",
                        live.gear_d1, live.gear_d2, live.gear_g1
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                draw_threshold_12_grid(ui, "std_gb88_fw", dark, "分度圆 d (mm)", TABLE_FW_88, &[(hr1, c_g1, false), (hr2, c_g1, true)]);
            }
            Gb88Table::Fr => {
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 2：齿圈径向跳动公差 Fr (µm)  |  当前命中：mn={:.2}，d1={:.1} / d2={:.1} mm，第 I 组 {} 级",
                        live.gear_mn, live.gear_d1, live.gear_d2, live.gear_g1
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                draw_md32_grid(ui, "std_gb88_fr", dark, TABLE_FR_88, &[(r1_md, c_g1, false), (r2_md, c_g1, true)]);
            }
            Gb88Table::Ff => {
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 4：齿形公差 ff (µm)  |  当前命中：mn={:.2}，d1={:.1} / d2={:.1} mm，第 II 组 {} 级",
                        live.gear_mn, live.gear_d1, live.gear_d2, live.gear_g2
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                draw_md32_grid(ui, "std_gb88_ff", dark, TABLE_FF, &[(r1_md, c_g2, false), (r2_md, c_g2, true)]);
            }
            Gb88Table::Fpt => {
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 5：齿距极限偏差 ±fpt (µm)  |  当前命中：mn={:.2}，d1={:.1} / d2={:.1} mm，第 II 组 {} 级",
                        live.gear_mn, live.gear_d1, live.gear_d2, live.gear_g2
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                draw_md32_grid(ui, "std_gb88_fpt", dark, TABLE_FPT, &[(r1_md, c_g2, false), (r2_md, c_g2, true)]);
            }
            Gb88Table::Fpb => {
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 6：基节极限偏差 ±fpb (µm)  |  当前命中：mn={:.2}，d1={:.1} / d2={:.1} mm，第 II 组 {} 级",
                        live.gear_mn, live.gear_d1, live.gear_d2, live.gear_g2
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                draw_md32_grid(ui, "std_gb88_fpb", dark, TABLE_FPB, &[(r1_md, c_g2, false), (r2_md, c_g2, true)]);
            }
            Gb88Table::FBeta => {
                let hr1 = threshold_idx(TABLE_F_BETA, live.gear_b1);
                let hr2 = threshold_idx(TABLE_F_BETA, live.gear_b2);
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 7：齿向公差 Fβ (µm)  |  当前命中：齿宽 b1={:.1} / b2={:.1} mm，第 III 组 {} 级",
                        live.gear_b1, live.gear_b2, live.gear_g3
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                draw_threshold_12_grid(ui, "std_gb88_fbeta", dark, "齿宽 b (mm)", TABLE_F_BETA, &[(hr1, c_g3, false), (hr2, c_g3, true)]);
            }
            Gb88Table::Fa => {
                let hr = TABLE_FA_CENTER
                    .iter()
                    .position(|&(b, _)| live.gear_a_prime <= b)
                    .unwrap_or(TABLE_FA_CENTER.len() - 1);
                let hc = if (4..=9).contains(&live.gear_gfa) {
                    Some((live.gear_gfa - 4) as usize)
                } else {
                    None
                };
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 10：中心距极限偏差 ±fa (µm)  |  当前命中：a'={:.2} mm，±fa 等级 {} 级",
                        live.gear_a_prime, live.gear_gfa
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                let labels = make_bound_labels(&TABLE_FA_CENTER.iter().map(|r| r.0).collect::<Vec<_>>());
                egui::Grid::new("std_gb88_fa")
                    .num_columns(7)
                    .striped(true)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("中心距 a' (mm)").strong());
                        for g in 4..=9 {
                            ui.label(RichText::new(format!("{g}级")).strong());
                        }
                        ui.end_row();
                        for (ri, (_, vals)) in TABLE_FA_CENTER.iter().enumerate() {
                            ui.label(RichText::new(&labels[ri]).monospace());
                            for (ci, &v) in vals.iter().enumerate() {
                                let is_hit = ri == hr && hc == Some(ci);
                                draw_cell(ui, &fmt_compact(v), is_hit, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            Gb88Table::ToothCode => {
                ui.label(
                    RichText::new(format!(
                        "GB 10095-88 表 11：齿厚极限偏差 14 种代号 C~S（以第 II 组 fpt 为基准）  |  当前双代号：{}{}",
                        live.gear_es_code.short(),
                        live.gear_ei_code_short
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_gb88_t11")
                    .num_columns(3)
                    .striped(true)
                    .spacing([24.0, 4.5])
                    .show(ui, |ui| {
                        ui.label(RichText::new("字母代号").strong());
                        ui.label(RichText::new("偏差公式 (× fpt)").strong());
                        ui.label(RichText::new("工程说明").strong());
                        ui.end_row();
                        for &c in ToothThicknessCode::ALL {
                            let hit_es = c == live.gear_es_code;
                            let hit_ei = c.short() == live.gear_ei_code_short;
                            draw_cell(ui, c.short(), hit_es || hit_ei, hit_ei && !hit_es, dark);
                            let mult = c.fpt_multiplier();
                            let f_str = if mult == 0.0 {
                                "0".into()
                            } else {
                                format!("{mult:+.0} × fpt")
                            };
                            draw_cell(ui, &f_str, hit_es || hit_ei, hit_ei && !hit_es, dark);
                            ui.label(RichText::new(c.label()).size(12.0).color(muted));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.label(
                    RichText::new("注：公法线平均长度上下偏差 Ewms = Ess·cosαn - 0.72·Fr·sinαn，Ewmi = Esi·cosαn + 0.72·Fr·sinαn。")
                        .size(11.5)
                        .color(muted),
                );
            }
        }
    }

    fn draw_gb3478(&self, ui: &mut egui::Ui, dark: bool, live: &StdTablesContext) {
        let muted = muted_col(dark);
        let d_idx = diam_band_idx(live.spline_d);
        let g_idx = (live.spline_grade.clamp(4, 7) - 4) as usize;
        const D15_LBLS: [&str; 15] = [
            "≤ 6", ">6 ~ 10", ">10 ~ 18", ">18 ~ 30", ">30 ~ 50", ">50 ~ 80", ">80 ~ 120",
            ">120 ~ 180", ">180 ~ 250", ">250 ~ 315", ">315 ~ 400", ">400 ~ 500", ">500 ~ 630",
            ">630 ~ 800", ">800 ~ 1000",
        ];

        match self.gb3478_tbl {
            Gb3478Table::Table22FBeta => {
                let l_idx = if live.spline_l <= 10.0 {
                    0
                } else if live.spline_l <= 20.0 {
                    1
                } else if live.spline_l <= 35.0 {
                    2
                } else if live.spline_l <= 50.0 {
                    3
                } else if live.spline_l <= 70.0 {
                    4
                } else {
                    5
                };
                ui.label(
                    RichText::new(format!(
                        "GB/T 3478.1-2008 表 22：齿向公差 Fβ (µm)  |  当前命中：{} 级，配合长度 L={:.1} mm（>100 mm 按 8.6 公式计算）",
                        live.spline_grade, live.spline_l
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_3478_t22")
                    .num_columns(7)
                    .striped(true)
                    .spacing([18.0, 5.0])
                    .show(ui, |ui| {
                        for h in ["精度等级", "L ≤ 10", "L ≤ 20", "L ≤ 35", "L ≤ 50", "L ≤ 70", "L ≤ 100"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (ri, row) in TABLE22_FBETA_UM.iter().enumerate() {
                            ui.label(RichText::new(format!("{} 级", ri + 4)).strong());
                            for (ci, &v) in row.iter().enumerate() {
                                draw_cell(ui, &fmt_compact(v), ri == g_idx && ci == l_idx, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            Gb3478Table::Table23Esv => {
                let c_fit = match live.spline_ext_short {
                    "d" => Some(0),
                    "e" => Some(1),
                    "f" => Some(2),
                    "h" => Some(3),
                    "js" => Some(4),
                    "k" => Some(5),
                    _ => None,
                };
                ui.label(
                    RichText::new(format!(
                        "GB/T 3478.1-2008 表 23：外花键作用齿厚上偏差 esv (µm)  |  当前命中：分度圆 D={:.2} mm，外花键 '{}'",
                        live.spline_d, live.spline_ext_short
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_3478_t23")
                    .num_columns(7)
                    .striped(true)
                    .spacing([18.0, 4.5])
                    .show(ui, |ui| {
                        for h in ["分度圆 D (mm)", "d", "e", "f", "h", "js (参考)", "k"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (ri, row) in TABLE23_ESV_UM.iter().enumerate() {
                            ui.label(RichText::new(D15_LBLS[ri]).monospace());
                            for (ci, &v) in row.iter().enumerate() {
                                let txt = if ci == 4 { format!("±{v}") } else { format!("{v:+}") };
                                draw_cell(ui, &txt, ri == d_idx && c_fit == Some(ci), false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            Gb3478Table::Table24Die => {
                ui.label(
                    RichText::new(format!(
                        "GB/T 3478.1-2008 表 24：外花键小径 Die 上偏差 esv/tan(αD) (µm)  |  当前命中：D={:.2} mm",
                        live.spline_d
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_3478_t24")
                    .num_columns(10)
                    .striped(true)
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        for h in ["分度圆 D", "d 30°", "d 37.5°", "d 45°", "e 30°", "e 37.5°", "e 45°", "f 30°", "f 37.5°", "f 45°"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (ri, blk) in TABLE24_RADIAL_DEV_UM.iter().enumerate() {
                            ui.label(RichText::new(D15_LBLS[ri]).monospace());
                            for fit_arr in blk {
                                for &v in fit_arr {
                                    draw_cell(ui, &format!("{v:+}"), ri == d_idx, false, dark);
                                }
                            }
                            ui.end_row();
                        }
                    });
            }
            Gb3478Table::Table25It => {
                ui.label(
                    RichText::new(format!(
                        "GB/T 3478.1-2008 表 25：标准公差 IT10 / IT11 / IT12 (µm)  |  当前参考分度圆 D={:.2} mm",
                        live.spline_d
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_3478_t25")
                    .num_columns(4)
                    .striped(true)
                    .spacing([22.0, 4.5])
                    .show(ui, |ui| {
                        for h in ["直径分段 (mm)", "IT10", "IT11", "IT12"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (ri, row) in TABLE25_IT_UM.iter().enumerate() {
                            ui.label(RichText::new(D15_LBLS[ri]).monospace());
                            for &v in row {
                                draw_cell(ui, &format!("{v}"), ri == d_idx, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            Gb3478Table::TableB1Fr => {
                let mi = if live.spline_m <= 3.0 {
                    0
                } else if live.spline_m <= 6.0 {
                    1
                } else {
                    2
                };
                let di = if live.spline_d <= 125.0 {
                    0
                } else if live.spline_d <= 400.0 {
                    1
                } else if live.spline_d <= 800.0 {
                    2
                } else {
                    3
                };
                let gi = live.spline_fr_grade.idx();
                let m_lbls = ["m ≤ 3", "3 < m ≤ 6", "m > 6 (8, 10)"];
                let d_lbls = ["D ≤ 125", "125 < D ≤ 400", "400 < D ≤ 800", "D > 800"];
                ui.label(
                    RichText::new(format!(
                        "GB/T 3478.1-2008 表 B.1：齿圈径向跳动公差 Fr (µm)  |  当前命中：m={:.2}, D={:.1} mm, {}",
                        live.spline_m,
                        live.spline_d,
                        live.spline_fr_grade.label()
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_3478_b1")
                    .num_columns(6)
                    .striped(true)
                    .spacing([18.0, 4.5])
                    .show(ui, |ui| {
                        for h in ["模数 m", "分度圆 D (mm)", "A 级", "B 级", "C 级", "D 级"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (m_i, m_grp) in TABLE_B1_FR_UM.iter().enumerate() {
                            for (d_i, vals) in m_grp.iter().enumerate() {
                                ui.label(RichText::new(m_lbls[m_i]).monospace());
                                ui.label(RichText::new(d_lbls[d_i]).monospace());
                                for (g_i, &v) in vals.iter().enumerate() {
                                    draw_cell(ui, &format!("{v}"), m_i == mi && d_i == di && g_i == gi, false, dark);
                                }
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(4.0);
                ui.label(
                    RichText::new("注：原标准纸质件 m≤3, 400<D≤800, C级误印为 405，程序已按 R20 优先数系修正为 45。")
                        .size(11.5)
                        .color(muted),
                );
            }
        }
    }

    fn draw_din5480(&self, ui: &mut egui::Ui, dark: bool, live: &StdTablesContext) -> Option<StdTableAction> {
        let mut action: Option<StdTableAction> = None;
        let muted = muted_col(dark);
        let col_idx = din_tbl::dev_col_index(live.din_db, live.din_m);
        let db_i = din_tbl::db_band(live.din_db);
        let m_i = din_tbl::mod_band(live.din_m);
        let tg_row_idx = ((live.din_grade.clamp(5, 12) as usize - 5) * 3 + db_i + m_i)
            .min(DIN_TOL_TABLE.len() - 1);

        match self.din_tbl {
            DinTable::Part2Lookup => {
                let m = self.part2_m100 as f64 / 100.0;
                let (t_nom, t_insp) = PART2_MODULES_100
                    .iter()
                    .find(|&&(k, _, _, _)| k == self.part2_m100)
                    .map(|&(_, _, a, b)| (a, b))
                    .unwrap_or((2, 3));
                let rows = self
                    .part2_cache
                    .as_ref()
                    .map(|(_, v)| v.as_slice())
                    .unwrap_or(&[]);
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-2:2005-11 表 {t_nom}（公称尺寸）& 表 {t_insp}（检验尺寸）| m = {m} mm（共 {} 组官方优选规格，点击「代入」直接加载到主界面计算）",
                        rows.len()
                    ))
                    .size(12.0)
                    .color(muted),
                );
                if self.part2_m100 == 600 {
                    ui.label(
                        RichText::new("勘误提示：DIN 5480-2:2005 原版纸质表 28 中 dB=300, z=48 误按 dB=296 印刷（df2 印为 296），紧邻表 29 检验值与本程序公式均为 dB=300 正确值。")
                            .size(11.0)
                            .color(Color32::from_rgb(180, 83, 9)),
                    );
                }
                ui.add_space(4.0);
                let m_hit = (live.din_m - m).abs() < 1e-3;
                let ncols = match self.part2_view {
                    Part2ViewMode::Inspection => 11,
                    Part2ViewMode::Nominal => 15,
                    Part2ViewMode::Both => 23,
                };
                egui::Grid::new(("std_din5480_2_grid", self.part2_m100, self.part2_view as u8))
                    .num_columns(ncols)
                    .striped(true)
                    .spacing([10.0, 3.5])
                    .show(ui, |ui| {
                        ui.label(RichText::new("操作").strong());
                        ui.label(RichText::new("dB").strong());
                        ui.label(RichText::new("z").strong());
                        if matches!(self.part2_view, Part2ViewMode::Nominal | Part2ViewMode::Both) {
                            for h in ["d", "db", "x1·m", "e2=s1", "df2", "Adf2", "dFf2", "da2", "da1", "dFf1", "df1", "Adf1"] {
                                ui.label(RichText::new(h).strong());
                            }
                        }
                        if matches!(self.part2_view, Part2ViewMode::Inspection | Part2ViewMode::Both) {
                            for h in ["DM2(内)", "M2(内)", "A*M2", "DM1(外)", "M1(外)", "A*M1", "k", "Wk"] {
                                ui.label(RichText::new(h).strong());
                            }
                        }
                        ui.end_row();

                        for r in rows {
                            let hit = m_hit && (live.din_db - r.db as f64).abs() < 0.5;
                            if ui.small_button("代入").clicked() {
                                action = Some(StdTableAction::ApplyDin5480Spec {
                                    m,
                                    d_ref: r.db as f64,
                                    z: r.z as u32,
                                });
                            }
                            draw_cell(ui, &format!("{}", r.db), hit, false, dark);
                            draw_cell(ui, &format!("{}", r.z), hit, false, dark);
                            if matches!(self.part2_view, Part2ViewMode::Nominal | Part2ViewMode::Both) {
                                draw_cell(ui, &fmt_compact(r.d), hit, false, dark);
                                draw_cell(ui, &format!("{:.3}", r.db_circ), hit, false, dark);
                                draw_cell(ui, &format!("{:+.3}", r.xm), hit, false, dark);
                                draw_cell(ui, &format!("{:.3}", r.e2), hit, false, dark);
                                draw_cell(ui, &fmt_compact(r.df2), hit, false, dark);
                                draw_cell(ui, &format!("{:+.2}", r.adf2), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.dff2), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.da2), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.da1), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.dff1), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.df1), hit, false, dark);
                                draw_cell(ui, &format!("{:+.2}", r.adf1), hit, false, dark);
                            }
                            if matches!(self.part2_view, Part2ViewMode::Inspection | Part2ViewMode::Both) {
                                draw_cell(ui, &format!("{:.2}", r.dm2), hit, false, dark);
                                draw_cell(ui, &format!("{:.3}", r.m2), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.a_star_m2), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.dm1), hit, false, dark);
                                draw_cell(ui, &format!("{:.3}", r.m1), hit, false, dark);
                                draw_cell(ui, &format!("{:.2}", r.a_star_m1), hit, false, dark);
                                draw_cell(ui, &format!("{}", r.k), hit, false, dark);
                                draw_cell(ui, &format!("{:.3}", r.wk), hit, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            DinTable::Table1Preferred => {
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-1:2006 表 1（第 10 页）：优选规格系列 dB = 6 ~ 58 mm 对应齿数 z  |  当前：dB={:.0}, m={:.2}",
                        live.din_db, live.din_m
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.label(
                    RichText::new("注：DIN 5480-2 表 2~33 的全部公称与检验尺寸均由表 1/表 2 对应 (dB, m, z) 经 DIN 5480-1 精确公式实时算出，在主界面输入即可获得同精度结果。")
                        .size(11.5)
                        .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_din_t1_pref")
                    .num_columns(15)
                    .striped(true)
                    .spacing([10.0, 3.5])
                    .show(ui, |ui| {
                        ui.label(RichText::new("dB \\ m").strong());
                        for &mv in &DIN5480_1_TABLE1_MODS {
                            let m_hit = (live.din_m - mv).abs() < 1e-3;
                            draw_cell(ui, &format!("{mv}"), m_hit, true, dark);
                        }
                        ui.end_row();
                        for &(db_val, cells) in DIN5480_1_TABLE1_ROWS {
                            let db_hit = (live.din_db - db_val as f64).abs() < 0.5;
                            draw_cell(ui, &format!("{db_val}"), db_hit, true, dark);
                            for (ci, &cell) in cells.iter().enumerate() {
                                let m_hit = (live.din_m - DIN5480_1_TABLE1_MODS[ci]).abs() < 1e-3;
                                draw_cell(ui, cell, db_hit && m_hit, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            DinTable::Table2Preferred => {
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-1:2006 表 2（第 11 页）：优选规格系列 dB = 60 ~ 500 mm 对应齿数 z  |  当前：dB={:.0}, m={:.2}",
                        live.din_db, live.din_m
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.label(
                    RichText::new("注：单元格写有两数（如 13,14）表示该 dB 与模数下有两个标准可选齿数。")
                        .size(11.5)
                        .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_din_t2_pref")
                    .num_columns(14)
                    .striped(true)
                    .spacing([10.0, 3.5])
                    .show(ui, |ui| {
                        ui.label(RichText::new("dB \\ m").strong());
                        for &mv in &DIN5480_1_TABLE2_MODS {
                            let m_hit = (live.din_m - mv).abs() < 1e-3;
                            draw_cell(ui, &format!("{mv}"), m_hit, true, dark);
                        }
                        ui.end_row();
                        for &(db_val, cells) in DIN5480_1_TABLE2_ROWS {
                            let db_hit = (live.din_db - db_val as f64).abs() < 0.5;
                            draw_cell(ui, &format!("{db_val}"), db_hit, true, dark);
                            for (ci, &cell) in cells.iter().enumerate() {
                                let m_hit = (live.din_m - DIN5480_1_TABLE2_MODS[ci]).abs() < 1e-3;
                                draw_cell(ui, cell, db_hit && m_hit, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            DinTable::Table7AeAs => {
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-1:2006 表 7（上半部）：基本偏差 As(外) / Ae(内) (µm)  |  当前命中：dB={:.0}, m={:.2} → 列 {}，代号 {}",
                        live.din_db,
                        live.din_m,
                        col_idx,
                        match live.din_part {
                            DinPartType::External => live.din_ext_zone.code(),
                            DinPartType::Internal => live.din_int_zone.code(),
                        }
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                let rows: &[(&str, &str, &[i32; 9])] = &[
                    ("v", "—", &DEV_SERIES_EXT_V),
                    ("u", "—", &DEV_SERIES_EXT_U),
                    ("t", "—", &DEV_SERIES_EXT_T),
                    ("s", "—", &DEV_SERIES_EXT_S),
                    ("r", "—", &DEV_SERIES_EXT_R),
                    ("p", "—", &DEV_SERIES_EXT_P),
                    ("n", "—", &DEV_SERIES_EXT_N),
                    ("m", "—", &DEV_SERIES_EXT_M),
                    ("k", "F", &DEV_SERIES_POS_F),
                    ("j", "G", &DEV_SERIES_POS_G),
                    ("h", "H", &DEV_SERIES_ZERO),
                    ("g", "J", &DEV_SERIES_NEG_J),
                    ("f", "K", &DEV_SERIES_NEG_K),
                    ("e", "M", &DEV_SERIES_NEG_M),
                    ("d", "—", &DEV_SERIES_EXT_D),
                    ("c", "—", &DEV_SERIES_EXT_C),
                    ("b", "—", &DEV_SERIES_EXT_B),
                    ("a", "—", &DEV_SERIES_EXT_A),
                ];
                let col_hdrs = ["列0(200)", "列1(180)", "列2(160)", "列3(140)", "列4(125)", "列5(110)", "列6(100)", "列7(90)", "列8(80)"];
                let active_code = match live.din_part {
                    DinPartType::External => live.din_ext_zone.code(),
                    DinPartType::Internal => live.din_int_zone.code(),
                };
                egui::Grid::new("std_din_t7_ae")
                    .num_columns(11)
                    .striped(true)
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("外(W)").strong());
                        ui.label(RichText::new("内(N)").strong());
                        for (ci, h) in col_hdrs.iter().enumerate() {
                            draw_cell(ui, h, ci == col_idx, true, dark);
                        }
                        ui.end_row();
                        for &(ec, ic, vals) in rows {
                            let row_hit = match live.din_part {
                                DinPartType::External => ec == active_code,
                                DinPartType::Internal => ic == active_code,
                            };
                            ui.label(RichText::new(ec).strong().monospace());
                            ui.label(RichText::new(ic).strong().monospace());
                            for (ci, &v) in vals.iter().enumerate() {
                                draw_cell(ui, &format!("{v:+}"), row_hit && ci == col_idx, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            DinTable::Table7Tg => {
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-1:2006 表 7（下半部）：30 行官方公差阶梯表 (µm)  |  当前命中：{} 级, dB={:.0}, m={:.2} → 第 {} 行",
                        live.din_grade,
                        live.din_db,
                        live.din_m,
                        tg_row_idx + 1
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_din_t7_tg")
                    .num_columns(10)
                    .striped(true)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        for h in ["行号", "TG", "Tact", "Teff", "fp", "Fp", "Fα", "Fβ≤50", "Fβ≤100", "Fβ≤200"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (ri, r) in DIN_TOL_TABLE.iter().enumerate() {
                            let hit = ri == tg_row_idx;
                            draw_cell(ui, &format!("{}", ri + 1), hit, false, dark);
                            for v in [r.tg, r.t_act, r.t_eff, r.f_p, r.fp_cum, r.f_alpha, r.f_beta_50, r.f_beta_100, r.f_beta_200] {
                                draw_cell(ui, &fmt_compact(v), hit, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            DinTable::Table4CfMin => {
                let db_lbls = ["dB ≤ 12", "12 < dB ≤ 25", "25 < dB ≤ 50", "50 < dB ≤ 100", "100 < dB ≤ 200", "200 < dB ≤ 400", "dB > 400"];
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-1:2006 表 4：最小齿形间隙 cFmin (µm)  |  当前命中：dB={:.0}, m={:.2}",
                        live.din_db, live.din_m
                    ))
                    .size(12.0)
                    .color(muted),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_din_t4")
                    .num_columns(4)
                    .striped(true)
                    .spacing([22.0, 5.0])
                    .show(ui, |ui| {
                        for h in ["基准直径 dB (mm)", "m = 0.5 ~ 1.5", "m = 1.75 ~ 4", "m = 5 ~ 10"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (ri, row) in TABLE_CF_MIN.iter().enumerate() {
                            ui.label(RichText::new(db_lbls[ri]).monospace());
                            for (ci, &v) in row.iter().enumerate() {
                                draw_cell(ui, &fmt_compact(v), ri == db_i && ci == m_i, false, dark);
                            }
                            ui.end_row();
                        }
                    });
            }
            DinTable::Table5And9 => {
                ui.label(
                    RichText::new("DIN 5480-1:2006 表 5（第 17 页）：齿顶圆与齿根圆推荐公差及偏差")
                        .size(12.5)
                        .strong(),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_din_t5")
                    .num_columns(4)
                    .striped(true)
                    .spacing([18.0, 5.0])
                    .show(ui, |ui| {
                        for h in ["直径项目", "齿侧定心 (Flank)", "大径定心 (External, 9H/9e)", "小径定心 (Internal, 9H/9e)"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (n, a, b, c) in [
                            ("内花键齿顶圆 da2", "H11", "H11", "H7"),
                            ("外花键齿顶圆 da1", "h11", "h6", "h11"),
                            ("内花键齿根圆偏差 df2", "Adf2 = +(0.2·m + 1.73·(Ae+TG)) [按 9H]", "H7", "H14"),
                            ("外花键齿根圆偏差 df1 (切削)", "Adf1 = -(0.2·m + 1.73·(-As+TG)) [按 11a]", "h14", "h6"),
                            ("外花键齿根圆偏差 df1 (冷轧)", "Adf1 = -0.76·m (max.)", "h14", "h6"),
                        ] {
                            ui.label(n);
                            ui.label(RichText::new(a).monospace());
                            ui.label(RichText::new(b).monospace());
                            ui.label(RichText::new(c).monospace());
                            ui.end_row();
                        }
                    });

                ui.add_space(12.0);
                ui.label(
                    RichText::new("DIN 5480-1:2006 表 9（第 25 页）：推荐配合类型组合")
                        .size(12.5)
                        .strong(),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_din_t9")
                    .num_columns(3)
                    .striped(true)
                    .spacing([24.0, 5.0])
                    .show(ui, |ui| {
                        for h in ["配合类型 (Type of fit)", "内花键 (Hub)", "外花键 (Shaft)"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (ty, hub, shaft) in [
                            ("粗过盈配合 (Rough interference fit)", "9H", "9v"),
                            ("精过盈配合 (Fine interference fit)", "7H / 8H", "7p / 8s"),
                            ("粗过渡配合 (Rough transitional fit)", "9H", "9p"),
                            ("精过渡配合 (Fine transitional fit)", "7H / 8H", "7m / 8n"),
                            ("粗间隙配合 (Rough free fit)", "9H", "9g / 9e / 9d / 10c / 11a"),
                            ("精间隙配合 (Fine free fit)", "7H / 8H", "7h / 7g / 8f"),
                        ] {
                            ui.label(ty);
                            ui.label(RichText::new(hub).monospace());
                            ui.label(RichText::new(shaft).monospace());
                            ui.end_row();
                        }
                    });
            }
            DinTable::Table3And8 => {
                ui.label(RichText::new("DIN 5480-1:2006 表 3：加工工艺与基本齿廓系数").size(12.5).strong());
                ui.add_space(4.0);
                egui::Grid::new("std_din_t3")
                    .num_columns(4)
                    .striped(true)
                    .spacing([22.0, 5.0])
                    .show(ui, |ui| {
                        for h in ["加工工艺", "基本齿根高 hfP", "齿形裕度 cFP", "齿根圆角 ρFP"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (n, a, b, c) in [
                            ("拉刀 (Broach)", "0.55 m", "0.02 m", "0.16 m (min)"),
                            ("滚刀 (Hob)", "0.60 m", "0.07 m", "0.16 m (min)"),
                            ("插齿刀 (Shaper)", "0.65 m", "0.12 m", "0.16 m (min)"),
                            ("冷轧 (ColdRoll)", "0.84 m", "0.12 m", "0.54 m (m≤4)"),
                        ] {
                            ui.label(n);
                            ui.label(RichText::new(a).monospace());
                            ui.label(RichText::new(b).monospace());
                            ui.label(RichText::new(c).monospace());
                            ui.end_row();
                        }
                    });

                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-2:2005 表 1（第 7 页）：各模数最小齿根圆角半径 ρFmin / 冷轧 ρF 与 A*Wk  |  当前 m={:.2}",
                        live.din_m
                    ))
                    .size(12.5)
                    .strong(),
                );
                ui.add_space(4.0);
                egui::Grid::new("std_din2_t1")
                    .num_columns(4)
                    .striped(true)
                    .spacing([22.0, 4.0])
                    .show(ui, |ui| {
                        for h in ["模数 m (mm)", "切削最小圆角 ρFmin (mm)", "冷轧圆角 ρF (mm)", "公法线偏差系数 A*Wk"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for &(mv, r_min, r_cr, awk) in DIN5480_2_TABLE1 {
                            let hit = (live.din_m - mv).abs() < 1e-3;
                            draw_cell(ui, &format!("{mv}"), hit, false, dark);
                            draw_cell(ui, r_min, hit, false, dark);
                            draw_cell(ui, r_cr, hit, false, dark);
                            draw_cell(ui, awk, hit, false, dark);
                            ui.end_row();
                        }
                    });

                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!(
                        "DIN 5480-1:2006 表 8：外花键推荐径向跳动 Fr (µm)  |  当前分度圆 d={:.2} mm",
                        live.din_d
                    ))
                    .size(12.5)
                    .strong(),
                );
                ui.add_space(4.0);
                let fr_idx = if live.din_d < 18.0 {
                    0
                } else if live.din_d < 30.0 {
                    1
                } else if live.din_d < 50.0 {
                    2
                } else if live.din_d < 100.0 {
                    3
                } else if live.din_d < 200.0 {
                    4
                } else {
                    5
                };
                egui::Grid::new("std_din_t8")
                    .num_columns(7)
                    .striped(true)
                    .spacing([18.0, 5.0])
                    .show(ui, |ui| {
                        for h in ["分度圆 d (mm)", "d < 18", "18 ≤ d < 30", "30 ≤ d < 50", "50 ≤ d < 100", "100 ≤ d < 200", "d ≥ 200"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        ui.label(RichText::new("Fr (µm)").strong());
                        for (ci, v) in [20, 30, 40, 50, 60, 80].iter().enumerate() {
                            draw_cell(ui, &format!("{v}"), ci == fr_idx, false, dark);
                        }
                        ui.end_row();
                    });
            }
        }
        action
    }
}

const MD32_LABELS: [&str; 32] = [
    "≤125 / ≤3.5", "≤125 / >3.5~6.3", "≤125 / >6.3~10",
    ">125~400 / ≤3.5", ">125~400 / >3.5~6.3", ">125~400 / >6.3~10", ">125~400 / >10~16", ">125~400 / >16~25",
    ">400~800 / ≤3.5", ">400~800 / >3.5~6.3", ">400~800 / >6.3~10", ">400~800 / >10~16", ">400~800 / >16~25", ">400~800 / >25~40",
    ">800~1600 / ≤3.5", ">800~1600 / >3.5~6.3", ">800~1600 / >6.3~10", ">800~1600 / >10~16", ">800~1600 / >16~25", ">800~1600 / >25~40",
    ">1600~2500 / ≤3.5", ">1600~2500 / >3.5~6.3", ">1600~2500 / >6.3~10", ">1600~2500 / >10~16", ">1600~2500 / >16~25", ">1600~2500 / >25~40",
    ">2500~4000 / ≤3.5", ">2500~4000 / >3.5~6.3", ">2500~4000 / >6.3~10", ">2500~4000 / >10~16", ">2500~4000 / >16~25", ">2500~4000 / >25~40",
];

fn muted_col(dark: bool) -> Color32 {
    if dark { Color32::from_rgb(165, 175, 190) } else { Color32::from_rgb(94, 107, 124) }
}

fn hit_colors(dark: bool, secondary: bool) -> (Color32, Stroke, Color32) {
    if secondary {
        if dark {
            (Color32::from_rgb(20, 52, 92), Stroke::new(1.2_f32, Color32::from_rgb(96, 165, 250)), Color32::from_rgb(147, 197, 253))
        } else {
            (Color32::from_rgb(224, 240, 255), Stroke::new(1.2_f32, Color32::from_rgb(37, 99, 235)), Color32::from_rgb(29, 78, 216))
        }
    } else if dark {
        (Color32::from_rgb(78, 56, 20), Stroke::new(1.2_f32, Color32::from_rgb(245, 180, 60)), Color32::from_rgb(253, 224, 71))
    } else {
        (Color32::from_rgb(255, 243, 205), Stroke::new(1.2_f32, Color32::from_rgb(217, 119, 6)), Color32::from_rgb(180, 83, 9))
    }
}

fn draw_cell(ui: &mut egui::Ui, text: &str, hit: bool, secondary: bool, dark: bool) {
    if hit {
        let (fill, stroke, fg) = hit_colors(dark, secondary);
        egui::Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(3))
            .inner_margin(egui::Margin::symmetric(4, 1))
            .show(ui, |ui| {
                ui.label(RichText::new(text).monospace().strong().color(fg));
            });
    } else {
        ui.label(RichText::new(text).monospace());
    }
}

fn fmt_compact(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.1}")
    }
}

fn threshold_idx(table: &[(f64, [f64; 12])], key: f64) -> usize {
    table.iter().position(|&(b, _)| key <= b).unwrap_or(table.len() - 1)
}

fn make_bound_labels(bounds: &[f64]) -> Vec<String> {
    let mut out = Vec::with_capacity(bounds.len());
    let mut prev: Option<f64> = None;
    for &b in bounds {
        if let Some(p) = prev {
            out.push(format!(">{} ~ {}", fmt_compact(p), fmt_compact(b)));
        } else {
            out.push(format!("≤ {}", fmt_compact(b)));
        }
        prev = Some(b);
    }
    out
}

fn draw_threshold_12_grid(
    ui: &mut egui::Ui,
    id: &str,
    dark: bool,
    row_hdr: &str,
    table: &[(f64, [f64; 12])],
    hits: &[(usize, usize, bool)],
) {
    let labels = make_bound_labels(&table.iter().map(|r| r.0).collect::<Vec<_>>());
    egui::Grid::new(id)
        .num_columns(13)
        .striped(true)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.label(RichText::new(row_hdr).strong());
            for g in 1..=12 {
                ui.label(RichText::new(format!("{g}级")).strong());
            }
            ui.end_row();
            for (ri, (_, vals)) in table.iter().enumerate() {
                ui.label(RichText::new(&labels[ri]).monospace());
                for (ci, &v) in vals.iter().enumerate() {
                    let hit_opt = hits.iter().find(|&&(hr, hc, _)| hr == ri && hc == ci);
                    draw_cell(ui, &fmt_compact(v), hit_opt.is_some(), hit_opt.is_some_and(|h| h.2), dark);
                }
                ui.end_row();
            }
        });
}

fn draw_md32_grid(
    ui: &mut egui::Ui,
    id: &str,
    dark: bool,
    table: &[[f64; 12]; 32],
    hits: &[(usize, usize, bool)],
) {
    egui::Grid::new(id)
        .num_columns(13)
        .striped(true)
        .spacing([11.0, 3.5])
        .show(ui, |ui| {
            ui.label(RichText::new("d / mn (mm)").strong());
            for g in 1..=12 {
                ui.label(RichText::new(format!("{g}级")).strong());
            }
            ui.end_row();
            for (ri, vals) in table.iter().enumerate() {
                ui.label(RichText::new(MD32_LABELS[ri]).monospace());
                for (ci, &v) in vals.iter().enumerate() {
                    let hit_opt = hits.iter().find(|&&(hr, hc, _)| hr == ri && hc == ci);
                    draw_cell(ui, &fmt_compact(v), hit_opt.is_some(), hit_opt.is_some_and(|h| h.2), dark);
                }
                ui.end_row();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_std_tables_window_renders_all_subtables() {
        let ctx = egui::Context::default();
        crate::ui_common::install_chinese_fonts(&ctx);
        let live = StdTablesContext {
            gear_mn: 3.0,
            gear_d1: 60.0,
            gear_d2: 141.0,
            gear_b1: 40.0,
            gear_b2: 36.0,
            gear_a_prime: 100.5,
            gear_g1: 7,
            gear_g2: 7,
            gear_g3: 7,
            gear_gfa: 7,
            gear_es_code: ToothThicknessCode::F,
            gear_ei_code_short: "L",
            spline_m: 1.0,
            spline_d: 25.0,
            spline_l: 20.0,
            spline_grade: 5,
            spline_ext_short: "h",
            spline_fr_grade: FrGrade::C,
            din_part: DinPartType::External,
            din_m: 3.0,
            din_db: 120.0,
            din_d: 114.0,
            din_grade: 8,
            din_ext_zone: DinExtZone::F,
            din_int_zone: DinIntZone::H,
        };
        let mut win = StdTablesWindow::new();
        win.open = true;

        for &t in Gb88Table::ALL {
            win.group = StdGroup::Gb10095_88;
            win.gb88_tbl = t;
            let mut raw = egui::RawInput::default();
            raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 840.0)));
            let out = ctx.run(raw, |ctx| {
                let _ = win.show(ctx, false, &live);
            });
            assert!(!out.shapes.is_empty());
        }
        for &t in Gb3478Table::ALL {
            win.group = StdGroup::Gb3478_2008;
            win.gb3478_tbl = t;
            let mut raw = egui::RawInput::default();
            raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 840.0)));
            let out = ctx.run(raw, |ctx| {
                let _ = win.show(ctx, true, &live);
            });
            assert!(!out.shapes.is_empty());
        }
        for &t in DinTable::ALL {
            win.group = StdGroup::Din5480_2006;
            win.din_tbl = t;
            let mut raw = egui::RawInput::default();
            raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 840.0)));
            let out = ctx.run(raw, |ctx| {
                let _ = win.show(ctx, false, &live);
            });
            assert!(!out.shapes.is_empty());
        }
    }
}
