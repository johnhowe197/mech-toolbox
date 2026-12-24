//! DIN 5480-1:2006-03 官方标准查表数据（依据标准原文表 3、表 4、表 7、表 8 逐项核对原图录入）。

/// 加工工艺决定基本齿廓齿根高 hfP 与齿形裕度 cFP（表 3，第 13 页）
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DinProcess {
    Broach, // 拉刀
    Hob,    // 滚刀
    Shaper, // 插齿刀
    ColdRoll, // 冷轧
}

impl Default for DinProcess {
    fn default() -> Self {
        DinProcess::Broach
    }
}

impl DinProcess {
    pub const ALL: &'static [DinProcess] = &[
        DinProcess::Broach,
        DinProcess::Hob,
        DinProcess::Shaper,
        DinProcess::ColdRoll,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DinProcess::Broach => "拉刀 (hfP=0.55m)",
            DinProcess::Hob => "滚刀 (hfP=0.60m)",
            DinProcess::Shaper => "插齿刀 (hfP=0.65m)",
            DinProcess::ColdRoll => "冷轧 (hfP=0.84m)",
        }
    }

    pub fn hfp_factor(self) -> f64 {
        match self {
            DinProcess::Broach => 0.55,
            DinProcess::Hob => 0.60,
            DinProcess::Shaper => 0.65,
            DinProcess::ColdRoll => 0.84,
        }
    }

    pub fn cfp_factor(self) -> f64 {
        match self {
            DinProcess::Broach => 0.02,
            DinProcess::Hob => 0.07,
            DinProcess::Shaper => 0.12,
            DinProcess::ColdRoll => 0.12,
        }
    }
}

/// 基准直径 dB 分档索引 (0..=6): ≤12, 12..25, 25..50, 50..100, 100..200, 200..400, >400
pub fn db_band(d_ref: f64) -> usize {
    if d_ref <= 12.0 {
        0
    } else if d_ref <= 25.0 {
        1
    } else if d_ref <= 50.0 {
        2
    } else if d_ref <= 100.0 {
        3
    } else if d_ref <= 200.0 {
        4
    } else if d_ref <= 400.0 {
        5
    } else {
        6
    }
}

/// 模数 m 分档索引 (0..=2): 0.5~1.5, 1.75~4, 5~10
pub fn mod_band(m: f64) -> usize {
    if m <= 1.55 {
        0
    } else if m <= 4.1 {
        1
    } else {
        2
    }
}

/// 表 4：最小齿形间隙 cFmin (µm)（第 14 页）
pub fn lookup_cf_min_um(d_ref: f64, m: f64) -> f64 {
    let di = db_band(d_ref);
    let mi = mod_band(m);
    const TABLE: [[f64; 3]; 7] = [
        [25.0, 25.0, 25.0], // ≤12
        [28.0, 30.0, 30.0], // 13..25
        [30.0, 35.0, 40.0], // 26..50
        [35.0, 40.0, 45.0], // 51..100
        [40.0, 45.0, 50.0], // 101..200
        [45.0, 50.0, 55.0], // 201..400
        [55.0, 60.0, 65.0], // >400
    ];
    TABLE[di][mi]
}

/// 表 8：外花键推荐径向跳动 Fr (µm)（第 25 页）
pub fn lookup_fr_um(d: f64) -> f64 {
    if d < 18.0 {
        20.0
    } else if d < 30.0 {
        30.0
    } else if d < 50.0 {
        40.0
    } else if d < 100.0 {
        50.0
    } else if d < 200.0 {
        60.0
    } else {
        80.0
    }
}

/// 表 7 上半部：偏差值 Ae / As (µm) 9 列（第 24 页，按原图核对无 OCR 误差）
pub fn dev_col_index(d_ref: f64, m: f64) -> usize {
    let col = (6 - db_band(d_ref)) + (2 - mod_band(m));
    col.min(8)
}

/// 18 档偏差数组（单位 µm）：[col0..col8]
pub const DEV_SERIES_POS_F: [i32; 9] = [40, 36, 32, 28, 25, 22, 20, 18, 16]; // 内 F / 外 k
pub const DEV_SERIES_POS_G: [i32; 9] = [20, 18, 16, 14, 12, 11, 10, 9, 8];   // 内 G / 外 j（原图第 4 列为 14）
pub const DEV_SERIES_ZERO:  [i32; 9] = [0; 9];                                // 内 H / 外 h
pub const DEV_SERIES_NEG_J: [i32; 9] = [-20, -18, -16, -14, -12, -11, -10, -9, -8]; // 内 J / 外 g
pub const DEV_SERIES_NEG_K: [i32; 9] = [-40, -36, -32, -28, -25, -22, -20, -18, -16]; // 内 K / 外 f
pub const DEV_SERIES_NEG_M: [i32; 9] = [-60, -54, -48, -42, -37, -33, -30, -27, -24]; // 内 M / 外 e
pub const DEV_SERIES_EXT_D: [i32; 9] = [-80, -72, -64, -56, -50, -44, -40, -36, -32]; // 外 d
pub const DEV_SERIES_EXT_C: [i32; 9] = [-120, -108, -96, -84, -75, -66, -60, -54, -48]; // 外 c
pub const DEV_SERIES_EXT_B: [i32; 9] = [-160, -144, -128, -112, -100, -88, -80, -72, -64]; // 外 b
pub const DEV_SERIES_EXT_A: [i32; 9] = [-200, -180, -160, -140, -125, -110, -100, -90, -80]; // 外 a
pub const DEV_SERIES_EXT_M: [i32; 9] = [60, 54, 48, 42, 37, 33, 30, 27, 24];   // 外 m
pub const DEV_SERIES_EXT_N: [i32; 9] = [80, 72, 64, 56, 50, 44, 40, 36, 32];   // 外 n
pub const DEV_SERIES_EXT_P: [i32; 9] = [100, 90, 80, 70, 62, 55, 50, 45, 40];  // 外 p
pub const DEV_SERIES_EXT_R: [i32; 9] = [120, 108, 96, 84, 75, 66, 60, 54, 48]; // 外 r
pub const DEV_SERIES_EXT_S: [i32; 9] = [140, 126, 112, 98, 88, 77, 70, 63, 56];// 外 s
pub const DEV_SERIES_EXT_T: [i32; 9] = [160, 144, 128, 112, 100, 88, 80, 72, 64];// 外 t
pub const DEV_SERIES_EXT_U: [i32; 9] = [180, 162, 144, 126, 112, 99, 90, 81, 72];// 外 u
pub const DEV_SERIES_EXT_V: [i32; 9] = [200, 180, 160, 140, 125, 110, 100, 90, 80];// 外 v

/// 表 7 下半部：30 行官方阶梯表 [TG, Tact, Teff, fp, Fp, Fα, Fβ(≤50), Fβ(≤100), Fβ(≤200)] (µm)
#[derive(Debug, Clone, Copy)]
pub struct DinTolRow {
    pub tg: f64,
    pub t_act: f64,
    pub t_eff: f64,
    pub f_p: f64,
    pub fp_cum: f64,
    pub f_alpha: f64,
    pub f_beta_50: f64,
    pub f_beta_100: f64,
    pub f_beta_200: f64,
}

pub const DIN_TOL_TABLE: [DinTolRow; 30] = [
    DinTolRow { tg: 12.0,  t_act: 8.0,   t_eff: 4.0,   f_p: 3.5,  fp_cum: 8.0,   f_alpha: 5.0,  f_beta_50: 5.0,  f_beta_100: 8.0,  f_beta_200: 10.0 },
    DinTolRow { tg: 14.0,  t_act: 9.0,   t_eff: 5.0,   f_p: 4.0,  fp_cum: 9.0,   f_alpha: 5.5,  f_beta_50: 5.0,  f_beta_100: 8.0,  f_beta_200: 10.0 },
    DinTolRow { tg: 16.0,  t_act: 10.0,  t_eff: 6.0,   f_p: 4.5,  fp_cum: 10.0,  f_alpha: 6.0,  f_beta_50: 5.0,  f_beta_100: 8.0,  f_beta_200: 11.0 },
    DinTolRow { tg: 18.0,  t_act: 11.0,  t_eff: 7.0,   f_p: 5.0,  fp_cum: 11.0,  f_alpha: 6.0,  f_beta_50: 6.0,  f_beta_100: 9.0,  f_beta_200: 11.0 },
    DinTolRow { tg: 20.0,  t_act: 12.0,  t_eff: 8.0,   f_p: 5.5,  fp_cum: 12.0,  f_alpha: 7.0,  f_beta_50: 6.0,  f_beta_100: 9.0,  f_beta_200: 12.0 },
    DinTolRow { tg: 22.0,  t_act: 14.0,  t_eff: 8.0,   f_p: 6.0,  fp_cum: 14.0,  f_alpha: 8.0,  f_beta_50: 6.0,  f_beta_100: 9.0,  f_beta_200: 13.0 },
    DinTolRow { tg: 25.0,  t_act: 16.0,  t_eff: 9.0,   f_p: 7.0,  fp_cum: 16.0,  f_alpha: 9.0,  f_beta_50: 7.0,  f_beta_100: 10.0, f_beta_200: 13.0 },
    DinTolRow { tg: 28.0,  t_act: 18.0,  t_eff: 10.0,  f_p: 8.0,  fp_cum: 18.0,  f_alpha: 10.0, f_beta_50: 7.0,  f_beta_100: 10.0, f_beta_200: 14.0 },
    DinTolRow { tg: 32.0,  t_act: 20.0,  t_eff: 12.0,  f_p: 9.0,  fp_cum: 20.0,  f_alpha: 11.0, f_beta_50: 8.0,  f_beta_100: 11.0, f_beta_200: 14.0 },
    DinTolRow { tg: 36.0,  t_act: 22.0,  t_eff: 14.0,  f_p: 10.0, fp_cum: 22.0,  f_alpha: 12.0, f_beta_50: 8.0,  f_beta_100: 11.0, f_beta_200: 15.0 },
    DinTolRow { tg: 40.0,  t_act: 25.0,  t_eff: 15.0,  f_p: 11.0, fp_cum: 25.0,  f_alpha: 13.0, f_beta_50: 9.0,  f_beta_100: 12.0, f_beta_200: 16.0 },
    DinTolRow { tg: 45.0,  t_act: 28.0,  t_eff: 17.0,  f_p: 12.0, fp_cum: 28.0,  f_alpha: 15.0, f_beta_50: 9.0,  f_beta_100: 12.0, f_beta_200: 17.0 },
    DinTolRow { tg: 50.0,  t_act: 32.0,  t_eff: 18.0,  f_p: 13.0, fp_cum: 32.0,  f_alpha: 17.0, f_beta_50: 10.0, f_beta_100: 13.0, f_beta_200: 18.0 },
    DinTolRow { tg: 56.0,  t_act: 36.0,  t_eff: 20.0,  f_p: 15.0, fp_cum: 36.0,  f_alpha: 19.0, f_beta_50: 10.0, f_beta_100: 13.0, f_beta_200: 19.0 },
    DinTolRow { tg: 63.0,  t_act: 40.0,  t_eff: 23.0,  f_p: 17.0, fp_cum: 40.0,  f_alpha: 21.0, f_beta_50: 11.0, f_beta_100: 14.0, f_beta_200: 20.0 },
    DinTolRow { tg: 71.0,  t_act: 45.0,  t_eff: 26.0,  f_p: 19.0, fp_cum: 45.0,  f_alpha: 23.0, f_beta_50: 12.0, f_beta_100: 15.0, f_beta_200: 21.0 },
    DinTolRow { tg: 80.0,  t_act: 50.0,  t_eff: 30.0,  f_p: 21.0, fp_cum: 50.0,  f_alpha: 25.0, f_beta_50: 13.0, f_beta_100: 16.0, f_beta_200: 22.0 },
    DinTolRow { tg: 90.0,  t_act: 56.0,  t_eff: 34.0,  f_p: 24.0, fp_cum: 56.0,  f_alpha: 28.0, f_beta_50: 14.0, f_beta_100: 17.0, f_beta_200: 23.0 },
    DinTolRow { tg: 100.0, t_act: 63.0,  t_eff: 37.0,  f_p: 27.0, fp_cum: 63.0,  f_alpha: 31.0, f_beta_50: 15.0, f_beta_100: 18.0, f_beta_200: 24.0 },
    DinTolRow { tg: 112.0, t_act: 71.0,  t_eff: 41.0,  f_p: 30.0, fp_cum: 71.0,  f_alpha: 34.0, f_beta_50: 16.0, f_beta_100: 19.0, f_beta_200: 25.0 },
    DinTolRow { tg: 125.0, t_act: 80.0,  t_eff: 45.0,  f_p: 34.0, fp_cum: 80.0,  f_alpha: 37.0, f_beta_50: 17.0, f_beta_100: 20.0, f_beta_200: 26.0 },
    DinTolRow { tg: 140.0, t_act: 90.0,  t_eff: 50.0,  f_p: 38.0, fp_cum: 90.0,  f_alpha: 41.0, f_beta_50: 18.0, f_beta_100: 21.0, f_beta_200: 27.0 },
    DinTolRow { tg: 160.0, t_act: 100.0, t_eff: 60.0,  f_p: 43.0, fp_cum: 100.0, f_alpha: 45.0, f_beta_50: 19.0, f_beta_100: 22.0, f_beta_200: 28.0 },
    DinTolRow { tg: 180.0, t_act: 112.0, t_eff: 68.0,  f_p: 48.0, fp_cum: 112.0, f_alpha: 49.0, f_beta_50: 20.0, f_beta_100: 23.0, f_beta_200: 29.0 },
    DinTolRow { tg: 200.0, t_act: 125.0, t_eff: 75.0,  f_p: 53.0, fp_cum: 125.0, f_alpha: 53.0, f_beta_50: 21.0, f_beta_100: 24.0, f_beta_200: 30.0 },
    DinTolRow { tg: 224.0, t_act: 140.0, t_eff: 84.0,  f_p: 60.0, fp_cum: 140.0, f_alpha: 58.0, f_beta_50: 22.0, f_beta_100: 25.0, f_beta_200: 31.0 },
    DinTolRow { tg: 250.0, t_act: 160.0, t_eff: 90.0,  f_p: 68.0, fp_cum: 160.0, f_alpha: 63.0, f_beta_50: 23.0, f_beta_100: 26.0, f_beta_200: 32.0 },
    DinTolRow { tg: 280.0, t_act: 175.0, t_eff: 105.0, f_p: 75.0, fp_cum: 175.0, f_alpha: 68.0, f_beta_50: 24.0, f_beta_100: 27.0, f_beta_200: 33.0 },
    DinTolRow { tg: 320.0, t_act: 200.0, t_eff: 120.0, f_p: 85.0, fp_cum: 200.0, f_alpha: 73.0, f_beta_50: 25.0, f_beta_100: 28.0, f_beta_200: 34.0 },
    DinTolRow { tg: 360.0, t_act: 225.0, t_eff: 135.0, f_p: 96.0, fp_cum: 225.0, f_alpha: 78.0, f_beta_50: 26.0, f_beta_100: 29.0, f_beta_200: 35.0 },
];

/// 按表 7 阶梯索引查找官方公差行（验证官方算例：120×3×38×9H -> 行17 [90,56,34]；8f -> 行14 [63,40,23]）
pub fn lookup_tol_row(grade: u8, d_ref: f64, m: f64) -> DinTolRow {
    let g = grade.clamp(5, 12) as usize;
    let idx = (g - 5) * 3 + db_band(d_ref) + mod_band(m);
    DIN_TOL_TABLE[idx.min(DIN_TOL_TABLE.len() - 1)]
}

/// 根据配合长度选择 Fβ 推荐值 (µm)
pub fn lookup_fbeta_for_length(row: &DinTolRow, fit_length: f64) -> f64 {
    if fit_length <= 50.0 {
        row.f_beta_50
    } else if fit_length <= 100.0 {
        row.f_beta_100
    } else {
        row.f_beta_200
    }
}
