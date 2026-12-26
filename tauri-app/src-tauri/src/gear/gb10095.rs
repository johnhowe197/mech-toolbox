//! GB 10095-88 渐开线圆柱齿轮精度公差与极限偏差查询模块（对齐原工具所用旧版国标）。
//! 表格数值基于原程序随附的 `datacl.xdb`（50 字节定长记录 x 188）解析并对照 GB 10095-88
//! 修正原文件少量录入笔误（如 R20: 255->355、R74: 1105->11.5、R187: 676->675）。
//! 对于超出标准查表范围的极端直径/模数，采用 GB 10095-88 / ISO 1328-1975 经验公式兜底。

use serde::{Deserialize, Serialize};

/// 齿轮精度标准选择
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccuracyStandard {
    /// 旧版国标 GB 10095-88（对齐原 VB6 工具与老图纸，来自 datacl.xdb）
    Gb10095_1988,
    /// 现行国标 GB/T 10095.1/.2-2022（等同 ISO 1328-1:2013，纯解析公式）
    Gb10095_2022,
}

impl Default for AccuracyStandard {
    fn default() -> Self {
        AccuracyStandard::Gb10095_2022
    }
}

/// 兼容旧版历史 JSON：缺少 `standard` 字段时回退到 GB 10095-88
fn default_legacy_accuracy_standard() -> AccuracyStandard {
    AccuracyStandard::Gb10095_1988
}

impl AccuracyStandard {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            AccuracyStandard::Gb10095_1988 => "GB 10095-88 (旧标查表)",
            AccuracyStandard::Gb10095_2022 => "GB/T 10095-2022 (新标公式)",
        }
    }
}

/// 精度输入配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AccuracyInput {
    /// 精度标准版本（新建默认 2022 版；历史 JSON 缺省字段自动回退 88 版）
    #[serde(default = "default_legacy_accuracy_standard")]
    pub standard: AccuracyStandard,
    /// 第 I 公差组精度等级（运动准确性：Fp, Fi', Fr, Fw, Fi''）
    pub grade_g1: u8,
    /// 第 II 公差组精度等级（传动平稳性：fpt, fpb, ff, fi', fi''）
    pub grade_g2: u8,
    /// 第 III 公差组精度等级（载荷分布均匀性：Fβ）
    pub grade_g3: u8,
    /// 中心距公差组等级（默认取第 I 组，或独立设置 3..=12）
    pub grade_fa: u8,
    /// 齿厚上偏差代号（GB 10095-88：C/D/E/F/G/H/J/K）
    pub tooth_thickness_code: ToothThicknessCode,
    /// 齿厚下偏差/公差代号（GB 10095-88：J/K/L/M/N/P/R/S/T/U，默认 L）
    pub tooth_tol_code: ToothToleranceCode,
    /// 小齿轮是否直接输入齿厚上下偏差 (µm)
    pub manual_es1: bool,
    pub manual_ess1_um: f64,
    pub manual_esi1_um: f64,
    /// 大齿轮是否直接输入齿厚上下偏差 (µm)
    pub manual_es2: bool,
    pub manual_ess2_um: f64,
    pub manual_esi2_um: f64,
}

impl Default for AccuracyInput {
    fn default() -> Self {
        Self {
            standard: AccuracyStandard::Gb10095_2022,
            grade_g1: 7,
            grade_g2: 7,
            grade_g3: 7,
            grade_fa: 7,
            tooth_thickness_code: ToothThicknessCode::F,
            tooth_tol_code: ToothToleranceCode::L,
            manual_es1: false,
            manual_ess1_um: -50.0,
            manual_esi1_um: -130.0,
            manual_es2: false,
            manual_ess2_um: -60.0,
            manual_esi2_um: -150.0,
        }
    }
}

/// GB 10095-88 表 11 齿厚极限偏差代号（14 种：C~S，按第 II 公差组 fpt 的整数倍查算）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToothThicknessCode {
    C,
    D,
    E,
    F,
    G,
    H,
    J,
    K,
    L,
    M,
    N,
    P,
    R,
    S,
}

impl ToothThicknessCode {
    pub const ALL: &'static [ToothThicknessCode] = &[
        ToothThicknessCode::C,
        ToothThicknessCode::D,
        ToothThicknessCode::E,
        ToothThicknessCode::F,
        ToothThicknessCode::G,
        ToothThicknessCode::H,
        ToothThicknessCode::J,
        ToothThicknessCode::K,
        ToothThicknessCode::L,
        ToothThicknessCode::M,
        ToothThicknessCode::N,
        ToothThicknessCode::P,
        ToothThicknessCode::R,
        ToothThicknessCode::S,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ToothThicknessCode::C => "C (+1·fpt)",
            ToothThicknessCode::D => "D (0)",
            ToothThicknessCode::E => "E (-2·fpt)",
            ToothThicknessCode::F => "F (-4·fpt)",
            ToothThicknessCode::G => "G (-6·fpt)",
            ToothThicknessCode::H => "H (-8·fpt)",
            ToothThicknessCode::J => "J (-10·fpt)",
            ToothThicknessCode::K => "K (-12·fpt)",
            ToothThicknessCode::L => "L (-16·fpt)",
            ToothThicknessCode::M => "M (-20·fpt)",
            ToothThicknessCode::N => "N (-25·fpt)",
            ToothThicknessCode::P => "P (-32·fpt)",
            ToothThicknessCode::R => "R (-40·fpt)",
            ToothThicknessCode::S => "S (-50·fpt)",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            ToothThicknessCode::C => "C",
            ToothThicknessCode::D => "D",
            ToothThicknessCode::E => "E",
            ToothThicknessCode::F => "F",
            ToothThicknessCode::G => "G",
            ToothThicknessCode::H => "H",
            ToothThicknessCode::J => "J",
            ToothThicknessCode::K => "K",
            ToothThicknessCode::L => "L",
            ToothThicknessCode::M => "M",
            ToothThicknessCode::N => "N",
            ToothThicknessCode::P => "P",
            ToothThicknessCode::R => "R",
            ToothThicknessCode::S => "S",
        }
    }

    /// GB 10095-88 表 11：各代号对应的 fpt 倍数（C=+1·fpt，D=0，E~S 为负值）
    pub fn fpt_multiplier(self) -> f64 {
        match self {
            ToothThicknessCode::C => 1.0,
            ToothThicknessCode::D => 0.0,
            ToothThicknessCode::E => -2.0,
            ToothThicknessCode::F => -4.0,
            ToothThicknessCode::G => -6.0,
            ToothThicknessCode::H => -8.0,
            ToothThicknessCode::J => -10.0,
            ToothThicknessCode::K => -12.0,
            ToothThicknessCode::L => -16.0,
            ToothThicknessCode::M => -20.0,
            ToothThicknessCode::N => -25.0,
            ToothThicknessCode::P => -32.0,
            ToothThicknessCode::R => -40.0,
            ToothThicknessCode::S => -50.0,
        }
    }
}

/// 单个齿轮精度与公差结果（单位：µm，除标注外）
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct GearTolerance {
    pub label: String,
    pub d: f64,
    pub b: f64,
    // 第 I 组（运动准确性）
    pub fp_cum_um: f64,     // Fp 齿距累积总公差
    pub fi_prime_tot: f64,  // Fi' 切向综合总公差
    pub fr_um: f64,         // Fr 齿圈径向跳动公差
    pub fw_um: f64,         // Fw 公法线长度变动公差
    pub fi_dprime_tot: f64, // Fi'' 径向综合总公差
    // 第 II 组（传动平稳性）
    pub fpt_um: f64,        // ±fpt 齿距极限偏差
    pub fpb_um: f64,        // ±fpb 基节极限偏差
    pub ff_um: f64,         // ff 齿形公差
    pub fi_prime_one: f64,  // fi' 一齿切向综合公差
    pub fi_dprime_one: f64, // fi'' 一齿径向综合公差
    // 第 III 组（载荷分布均匀性）
    pub f_beta_um: f64,     // Fβ 齿向/螺旋线总公差
    // GB/T 10095.1-2022 (ISO 1328-1:2013) 新增形状/倾斜分项与相邻齿距差 (µm)
    pub ff_alpha_um: f64,   // ffαT 齿廓形状公差
    pub fh_alpha_um: f64,   // ±fHαT 齿廓倾斜公差
    pub ff_beta_um: f64,    // ffβT 螺旋线形状公差
    pub fh_beta_um: f64,    // ±fHβT 螺旋线倾斜公差
    pub fu_um: f64,         // fuT 相邻齿距差公差 (附录 G)
    // 齿厚与公法线极限偏差
    pub ess_um: f64,        // Ess 齿厚上偏差
    pub esi_um: f64,        // Esi 齿厚下偏差
    pub ews_um: f64,        // Ews 公法线长度上偏差 = Ess * cos(alpha_n)
    pub ewi_um: f64,        // Ewi 公法线长度下偏差 = Esi * cos(alpha_n)
    pub ts_um: f64,         // Ts 齿厚公差 = Ess - Esi
    pub is_manual_es: bool,
}

/// 齿轮副精度结果
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct AccuracyResult {
    pub standard: AccuracyStandard,
    pub grade_g1: u8,
    pub grade_g2: u8,
    pub grade_g3: u8,
    pub grade_fa: u8,
    pub designation: String,
    /// 中心距极限偏差 ±fa (µm)
    pub fa_center_um: f64,
    pub g1: GearTolerance,
    pub g2: GearTolerance,
    pub note: String,
}

// ============================================================================
// 来自 datacl.xdb (GB 10095-88) 的精确分档表，每行 12 列对应精度等级 1..=12
// ============================================================================

/// 齿距累积公差 Fp（按分度圆直径 d 分档，取自 datacl.xdb R0..R14）
pub const TABLE_FP_CUM: &[(f64, [f64; 12])] = &[
    (12.0,    [1.1, 1.8, 2.8, 4.5, 7.0, 11.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0]),
    (25.0,    [1.6, 2.5, 4.0, 6.0, 10.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0]),
    (50.0,    [2.0, 3.2, 5.0, 8.0, 12.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0]),
    (80.0,    [2.2, 3.6, 5.5, 9.0, 14.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0]),
    (125.0,   [2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0]),
    (200.0,   [3.2, 5.0, 8.0, 12.0, 20.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0]),
    (315.0,   [4.5, 7.0, 11.0, 18.0, 28.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0, 355.0]),
    (500.0,   [6.0, 10.0, 16.0, 25.0, 40.0, 63.0, 90.0, 125.0, 180.0, 250.0, 355.0, 500.0]),
    (800.0,   [8.0, 12.0, 20.0, 32.0, 50.0, 80.0, 112.0, 160.0, 224.0, 315.0, 450.0, 630.0]),
    (1250.0,  [10.0, 16.0, 25.0, 40.0, 63.0, 100.0, 140.0, 200.0, 280.0, 400.0, 560.0, 800.0]),
    (1600.0,  [11.0, 18.0, 28.0, 45.0, 71.0, 112.0, 160.0, 224.0, 315.0, 450.0, 630.0, 900.0]),
    (2500.0,  [14.0, 22.0, 36.0, 56.0, 90.0, 140.0, 200.0, 280.0, 400.0, 560.0, 800.0, 1120.0]),
    (4000.0,  [16.0, 25.0, 40.0, 63.0, 100.0, 160.0, 224.0, 315.0, 450.0, 630.0, 900.0, 1250.0]),
    (6300.0,  [18.0, 28.0, 45.0, 71.0, 112.0, 180.0, 250.0, 355.0, 500.0, 710.0, 1000.0, 1400.0]),
    (10000.0, [20.0, 32.0, 50.0, 80.0, 125.0, 200.0, 280.0, 400.0, 560.0, 800.0, 1120.0, 1600.0]),
];

/// 齿向公差 Fβ（按齿宽 b 分档，取自 datacl.xdb R149..R154）
pub const TABLE_F_BETA: &[(f64, [f64; 12])] = &[
    (25.0,  [2.8, 3.6, 4.5, 5.5, 7.0, 9.0, 11.0, 18.0, 28.0, 45.0, 71.0, 112.0]),
    (50.0,  [4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 25.0, 40.0, 63.0, 100.0, 160.0]),
    (100.0, [5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 32.0, 50.0, 80.0, 125.0, 200.0]),
    (200.0, [6.0, 7.5, 10.0, 12.0, 16.0, 19.0, 24.0, 38.0, 60.0, 105.0, 160.0, 240.0]),
    (315.0, [7.0, 9.0, 12.0, 14.0, 18.0, 24.0, 28.0, 45.0, 75.0, 120.0, 190.0, 300.0]),
    (500.0, [8.5, 11.0, 14.0, 17.0, 22.0, 28.0, 34.0, 55.0, 90.0, 140.0, 220.0, 360.0]),
];

/// 中心距极限偏差 ±fa（按实际中心距 a' 分档，取自 datacl.xdb R169..R187）
/// 6 档对应 GB 10095-88 中心距公差等级 4,5,6,7,8,9（10~12 级按倍率外推）
pub const TABLE_FA_CENTER: &[(f64, [f64; 6])] = &[
    (25.0,   [2.0, 4.5, 7.5, 11.0, 18.0, 45.0]),
    (50.0,   [2.5, 5.5, 9.0, 13.5, 21.5, 55.0]),
    (80.0,   [3.0, 6.5, 10.5, 16.5, 26.0, 65.0]),
    (125.0,  [3.5, 8.0, 12.5, 19.5, 31.0, 80.0]),
    (160.0,  [4.0, 9.5, 15.0, 23.0, 37.0, 90.0]),
    (200.0,  [5.0, 11.0, 17.5, 27.0, 43.5, 110.0]),
    (250.0,  [6.0, 12.5, 20.0, 31.5, 50.0, 125.0]),
    (315.0,  [7.0, 14.5, 23.0, 36.0, 57.5, 145.0]),
    (400.0,  [8.0, 16.0, 26.0, 40.5, 65.0, 160.0]),
    (500.0,  [9.0, 18.0, 28.5, 44.5, 70.0, 180.0]),
    (630.0,  [10.0, 20.0, 31.5, 48.5, 77.5, 200.0]),
    (800.0,  [11.0, 22.0, 35.0, 55.0, 87.0, 220.0]),
    (1000.0, [12.5, 25.0, 40.0, 62.0, 100.0, 250.0]),
    (1250.0, [14.5, 28.0, 45.0, 70.0, 115.0, 280.0]),
    (1600.0, [17.0, 33.0, 52.0, 82.0, 130.0, 330.0]),
    (2000.0, [20.0, 39.0, 62.0, 97.0, 155.0, 390.0]),
    (2500.0, [24.0, 46.0, 75.0, 115.0, 185.0, 460.0]),
    (3150.0, [28.5, 50.0, 87.0, 140.0, 220.0, 550.0]),
    (4000.0, [34.5, 67.5, 105.0, 165.0, 270.0, 675.0]), // 修正原 datacl.xdb 笔误 676 -> 675
];

/// 按 GB 10095-88 表 2 / 表 4 / 表 5 / 表 6 的 32 行索引（外层分度圆直径 d × 内层法向模数 mn）：
/// - 直径段：0:[<=125](3行), 1:(125~400](5行), 2:(400~800](6行), 3:(800~1600](6行), 4:(1600~2500](6行), 5:(2500~4000](6行)
/// - 模数段：0:[<=3.5], 1:(3.5~6.3], 2:(6.3~10], 3:(10~16], 4:(16~25], 5:(25~40]
pub fn md_row_index(mn: f64, d: f64) -> usize {
    let d_band = if d <= 125.0 {
        0
    } else if d <= 400.0 {
        1
    } else if d <= 800.0 {
        2
    } else if d <= 1600.0 {
        3
    } else if d <= 2500.0 {
        4
    } else {
        5
    };
    let m_band = if mn <= 3.5 {
        0
    } else if mn <= 6.3 {
        1
    } else if mn <= 10.0 {
        2
    } else if mn <= 16.0 {
        3
    } else if mn <= 25.0 {
        4
    } else {
        5
    };
    match d_band {
        0 => m_band.min(2),          // 0..=2 (3 rows: m<=3.5, 3.5~6.3, 6.3~10)
        1 => 3 + m_band.min(4),      // 3..=7 (5 rows: m<=3.5 .. 16~25)
        2 => 8 + m_band,             // 8..=13 (6 rows)
        3 => 14 + m_band,            // 14..=19 (6 rows)
        4 => 20 + m_band,            // 20..=25 (6 rows)
        _ => 26 + m_band,            // 26..=31 (6 rows)
    }
}

/// 公法线长度变动公差 Fw（GB 10095-88 表 C1，按分度圆直径 d 6 档，取自 datacl.xdb R016..R021）
/// 已修正 2 处原文件笔误：R017 col2 `4.9 -> 4.0`、R021 col11 `255 -> 355`。
pub const TABLE_FW_88: &[(f64, [f64; 12])] = &[
    (125.0,  [2.0, 3.0, 5.0, 8.0, 12.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0]),
    (400.0,  [2.5, 4.0, 6.5, 10.0, 16.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0]),
    (800.0,  [3.0, 5.0, 8.0, 12.0, 20.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0]),
    (1600.0, [4.0, 6.5, 10.0, 16.0, 25.0, 40.0, 56.0, 80.0, 112.0, 160.0, 224.0, 315.0]),
    (2500.0, [4.5, 7.0, 11.0, 18.0, 28.0, 45.0, 71.0, 100.0, 140.0, 200.0, 280.0, 400.0]),
    (4000.0, [6.5, 10.0, 16.0, 25.0, 40.0, 63.0, 90.0, 125.0, 180.0, 250.0, 355.0, 500.0]),
];

/// 齿圈径向跳动公差 Fr（GB 10095-88 表 2，32 行 d×m 分档，取自 datacl.xdb R022..R053）
/// 已修正 2 处原文件笔误：R027 col8 `86 -> 80`、R047 col8 `190 -> 180`。
pub const TABLE_FR_88: &[[f64; 12]; 32] = &[
    [2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 36.0, 45.0, 71.0, 100.0, 125.0, 160.0],
    [2.8, 4.5, 7.0, 11.0, 18.0, 28.0, 40.0, 50.0, 80.0, 125.0, 160.0, 200.0],
    [3.2, 5.0, 8.0, 13.0, 20.0, 32.0, 45.0, 56.0, 90.0, 140.0, 180.0, 224.0],
    [3.5, 5.5, 9.0, 15.0, 22.0, 36.0, 50.0, 63.0, 80.0, 112.0, 140.0, 180.0],
    [4.0, 6.0, 10.0, 16.0, 25.0, 40.0, 56.0, 71.0, 100.0, 140.0, 180.0, 224.0],
    [4.5, 7.0, 11.0, 18.0, 28.0, 45.0, 63.0, 80.0, 112.0, 160.0, 200.0, 250.0], // R027: 86->80
    [5.0, 8.0, 13.0, 20.0, 32.0, 50.0, 71.0, 90.0, 125.0, 180.0, 224.0, 280.0],
    [5.5, 9.0, 14.0, 22.0, 36.0, 56.0, 80.0, 100.0, 160.0, 224.0, 280.0, 355.0],
    [4.5, 7.0, 11.0, 18.0, 28.0, 45.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0],
    [5.0, 8.0, 13.0, 20.0, 32.0, 50.0, 71.0, 90.0, 112.0, 140.0, 180.0, 224.0],
    [5.5, 9.0, 14.0, 22.0, 36.0, 56.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0],
    [6.0, 10.0, 16.0, 25.0, 40.0, 63.0, 90.0, 112.0, 160.0, 200.0, 250.0, 315.0],
    [7.0, 11.0, 18.0, 28.0, 45.0, 71.0, 100.0, 125.0, 200.0, 250.0, 315.0, 400.0],
    [8.0, 13.0, 20.0, 32.0, 50.0, 80.0, 112.0, 140.0, 250.0, 315.0, 400.0, 500.0],
    [5.0, 8.0, 13.0, 20.0, 32.0, 50.0, 71.0, 90.0, 112.0, 140.0, 180.0, 224.0],
    [5.5, 9.0, 14.0, 22.0, 36.0, 56.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0],
    [6.0, 10.0, 16.0, 25.0, 40.0, 63.0, 90.0, 112.0, 140.0, 180.0, 224.0, 280.0],
    [7.0, 11.0, 18.0, 28.0, 45.0, 71.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0],
    [8.0, 13.0, 20.0, 32.0, 50.0, 80.0, 112.0, 140.0, 200.0, 250.0, 315.0, 400.0],
    [9.0, 14.0, 22.0, 36.0, 56.0, 90.0, 125.0, 160.0, 250.0, 315.0, 400.0, 500.0],
    [5.5, 9.0, 14.0, 22.0, 36.0, 56.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0],
    [6.0, 10.0, 16.0, 25.0, 40.0, 63.0, 90.0, 112.0, 140.0, 180.0, 224.0, 280.0],
    [7.0, 11.0, 18.0, 28.0, 45.0, 71.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0],
    [8.0, 13.0, 20.0, 32.0, 50.0, 80.0, 112.0, 140.0, 180.0, 224.0, 280.0, 355.0],
    [9.0, 14.0, 22.0, 36.0, 56.0, 90.0, 125.0, 160.0, 224.0, 280.0, 355.0, 450.0],
    [10.0, 16.0, 25.0, 40.0, 63.0, 100.0, 140.0, 180.0, 280.0, 355.0, 450.0, 560.0], // R047: 190->180
    [6.0, 10.0, 16.0, 25.0, 40.0, 63.0, 90.0, 112.0, 140.0, 180.0, 224.0, 280.0],
    [7.0, 11.0, 18.0, 28.0, 45.0, 71.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0],
    [8.0, 13.0, 20.0, 32.0, 50.0, 80.0, 112.0, 140.0, 180.0, 224.0, 280.0, 355.0],
    [9.0, 14.0, 22.0, 36.0, 56.0, 90.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0],
    [10.0, 16.0, 25.0, 40.0, 63.0, 100.0, 140.0, 180.0, 224.0, 280.0, 355.0, 450.0],
    [13.0, 20.0, 32.0, 50.0, 80.0, 125.0, 180.0, 224.0, 280.0, 355.0, 450.0, 560.0],
];

/// 齿形公差 ff（32 行 x 12 级，来自 datacl.xdb R54..R85，已修正 R75 笔误 1105 -> 11.5）
pub const TABLE_FF: &[[f64; 12]; 32] = &[
    [2.1, 2.6, 3.6, 4.8, 6.0, 8.0, 11.0, 14.0, 22.0, 36.0, 56.0, 90.0],
    [2.4, 3.0, 4.0, 5.3, 7.0, 10.0, 14.0, 20.0, 32.0, 50.0, 80.0, 125.0],
    [2.5, 3.4, 4.5, 6.0, 8.0, 12.0, 17.0, 22.0, 36.0, 56.0, 90.0, 140.0],
    [2.4, 3.0, 4.0, 5.3, 7.0, 9.0, 13.0, 18.0, 28.0, 45.0, 71.0, 112.0],
    [2.5, 3.2, 4.5, 6.0, 8.0, 11.0, 16.0, 22.0, 36.0, 56.0, 90.0, 140.0],
    [2.6, 3.6, 5.0, 6.5, 9.0, 13.0, 19.0, 28.0, 45.0, 71.0, 112.0, 180.0],
    [3.0, 4.0, 5.5, 7.5, 11.0, 16.0, 22.0, 32.0, 50.0, 80.0, 125.0, 200.0],
    [3.4, 4.8, 6.5, 9.5, 14.0, 20.0, 30.0, 45.0, 71.0, 112.0, 180.0, 280.0],
    [2.6, 3.4, 4.5, 6.5, 9.0, 12.0, 17.0, 25.0, 40.0, 63.0, 100.0, 160.0],
    [2.8, 3.8, 5.0, 7.0, 10.0, 14.0, 20.0, 28.0, 45.0, 71.0, 112.0, 180.0],
    [3.0, 4.0, 5.5, 7.5, 11.0, 16.0, 24.0, 36.0, 56.0, 90.0, 140.0, 224.0],
    [3.2, 4.5, 6.0, 9.0, 13.0, 18.0, 26.0, 40.0, 63.0, 100.0, 160.0, 250.0],
    [3.8, 5.3, 7.5, 10.5, 16.0, 24.0, 36.0, 56.0, 90.0, 140.0, 224.0, 355.0],
    [4.5, 6.5, 9.5, 14.0, 21.0, 30.0, 48.0, 71.0, 112.0, 180.0, 280.0, 450.0],
    [3.0, 4.2, 5.5, 8.0, 11.0, 17.0, 24.0, 36.0, 56.0, 90.0, 140.0, 224.0],
    [3.2, 4.5, 6.0, 9.0, 13.0, 18.0, 28.0, 40.0, 63.0, 100.0, 160.0, 250.0],
    [3.4, 4.8, 6.5, 9.5, 14.0, 20.0, 30.0, 45.0, 71.0, 112.0, 180.0, 280.0],
    [3.6, 5.0, 7.5, 10.5, 15.0, 22.0, 34.0, 50.0, 80.0, 125.0, 200.0, 315.0],
    [4.2, 6.0, 8.5, 12.0, 19.0, 28.0, 42.0, 63.0, 100.0, 160.0, 250.0, 400.0],
    [5.0, 7.0, 10.5, 15.0, 28.0, 36.0, 53.0, 80.0, 125.0, 200.0, 315.0, 500.0],
    [3.8, 5.3, 7.5, 11.0, 16.0, 24.0, 36.0, 50.0, 80.0, 125.0, 200.0, 315.0],
    [4.0, 5.5, 8.0, 11.5, 17.0, 25.0, 38.0, 56.0, 90.0, 140.0, 224.0, 355.0], // R74: 1105->11.5
    [4.0, 6.0, 8.5, 12.0, 18.0, 28.0, 40.0, 63.0, 100.0, 160.0, 250.0, 400.0],
    [4.2, 6.5, 9.0, 13.0, 20.0, 30.0, 45.0, 71.0, 112.0, 180.0, 280.0, 450.0],
    [4.8, 7.0, 10.5, 15.0, 22.0, 36.0, 53.0, 80.0, 125.0, 200.0, 315.0, 500.0],
    [5.5, 8.0, 12.0, 18.0, 28.0, 42.0, 63.0, 100.0, 160.0, 250.0, 400.0, 630.0],
    [4.5, 6.5, 10.0, 14.0, 21.0, 32.0, 50.0, 71.0, 112.0, 180.0, 280.0, 450.0],
    [4.8, 7.0, 10.0, 15.0, 22.0, 34.0, 53.0, 80.0, 125.0, 200.0, 315.0, 500.0],
    [5.0, 7.5, 10.5, 16.0, 24.0, 36.0, 56.0, 90.0, 140.0, 224.0, 355.0, 560.0],
    [5.3, 7.5, 11.0, 17.0, 25.0, 38.0, 60.0, 90.0, 140.0, 224.0, 355.0, 560.0],
    [5.5, 8.5, 13.0, 19.0, 28.0, 45.0, 67.0, 100.0, 160.0, 250.0, 400.0, 630.0],
    [6.5, 9.5, 15.0, 22.0, 34.0, 50.0, 80.0, 125.0, 200.0, 315.0, 500.0, 800.0],
];

/// 齿距极限偏差 ±fpt（32 行 x 12 级，来自 datacl.xdb R85..R116）
pub const TABLE_FPT: &[[f64; 12]; 32] = &[
    [1.0, 1.6, 2.5, 4.0, 6.0, 10.0, 14.0, 20.0, 28.0, 40.0, 56.0, 80.0],
    [1.2, 2.0, 3.2, 5.0, 8.0, 13.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0],
    [1.4, 2.2, 3.6, 5.5, 9.0, 14.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0],
    [1.1, 1.8, 2.8, 4.5, 7.0, 11.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0],
    [1.4, 2.2, 3.6, 5.5, 9.0, 14.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0],
    [1.6, 2.5, 4.0, 6.0, 10.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0],
    [1.8, 2.8, 4.5, 7.0, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.2, 3.6, 5.5, 9.0, 14.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0],
    [1.2, 2.0, 3.2, 5.0, 8.0, 13.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0],
    [1.4, 2.2, 3.6, 5.5, 9.0, 14.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0],
    [1.8, 2.8, 4.5, 7.0, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.0, 3.2, 5.0, 8.0, 13.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0],
    [2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0],
    [3.2, 5.0, 8.0, 13.0, 20.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0],
    [1.2, 2.0, 3.6, 5.5, 9.0, 14.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0],
    [1.6, 2.5, 4.0, 6.0, 10.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0],
    [1.8, 2.8, 4.5, 7.0, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.0, 3.2, 5.0, 8.0, 13.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0],
    [2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0],
    [3.2, 5.0, 8.0, 13.0, 20.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0],
    [1.6, 2.5, 4.0, 6.0, 10.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0],
    [1.8, 2.8, 4.5, 7.0, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.0, 3.2, 5.0, 8.0, 13.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0],
    [2.2, 3.6, 5.5, 9.0, 14.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0],
    [2.8, 4.5, 7.0, 11.0, 18.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0, 224.0],
    [3.6, 5.5, 9.0, 14.0, 22.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0, 280.0],
    [1.8, 2.8, 4.5, 7.0, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.0, 3.2, 5.0, 8.0, 13.0, 20.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0],
    [2.2, 3.6, 5.5, 9.0, 14.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0],
    [2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0],
    [2.8, 4.5, 7.0, 11.0, 18.0, 28.0, 40.0, 56.0, 80.0, 112.0, 160.0, 224.0],
    [3.6, 5.5, 9.0, 14.0, 22.0, 36.0, 56.0, 71.0, 100.0, 140.0, 200.0, 280.0],
];

/// 基节极限偏差 ±fpb（32 行 x 12 级，来自 datacl.xdb R117..R148）
pub const TABLE_FPB: &[[f64; 12]; 32] = &[
    [1.0, 1.4, 2.4, 3.6, 5.0, 9.0, 13.0, 18.0, 25.0, 36.0, 50.0, 71.0],
    [1.2, 1.8, 3.0, 4.5, 7.0, 11.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0],
    [1.4, 2.0, 3.2, 5.0, 8.0, 13.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0],
    [1.0, 1.6, 2.4, 4.2, 6.0, 10.0, 14.0, 20.0, 30.0, 40.0, 60.0, 80.0],
    [1.2, 2.0, 3.2, 5.0, 8.0, 13.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0],
    [1.4, 2.4, 3.6, 5.5, 9.0, 14.0, 20.0, 30.0, 40.0, 60.0, 80.0, 112.0],
    [1.6, 2.6, 4.2, 6.5, 10.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0],
    [2.0, 3.4, 5.0, 8.5, 13.0, 20.0, 30.0, 40.0, 60.0, 80.0, 112.0, 160.0],
    [1.2, 1.8, 3.0, 4.5, 7.0, 11.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0],
    [1.4, 2.0, 3.2, 5.0, 8.0, 13.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0],
    [1.6, 2.6, 4.2, 6.5, 10.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0],
    [1.8, 3.0, 4.5, 7.5, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.4, 3.6, 5.5, 9.5, 14.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0],
    [3.0, 4.5, 7.5, 11.0, 18.0, 30.0, 40.0, 60.0, 80.0, 112.0, 160.0, 224.0],
    [1.2, 1.8, 3.2, 5.0, 8.0, 13.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0],
    [1.4, 2.4, 3.6, 5.5, 9.0, 14.0, 20.0, 30.0, 40.0, 60.0, 80.0, 112.0],
    [1.6, 2.6, 4.2, 6.5, 10.0, 16.0, 22.0, 32.0, 45.0, 67.0, 90.0, 125.0],
    [1.8, 3.0, 4.5, 7.0, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.4, 3.6, 5.5, 9.5, 14.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0],
    [3.0, 4.5, 7.5, 11.0, 18.0, 30.0, 40.0, 60.0, 80.0, 112.0, 160.0, 224.0],
    [1.4, 2.4, 3.6, 5.5, 9.0, 14.0, 20.0, 30.0, 40.0, 60.0, 80.0, 112.0],
    [1.6, 2.6, 4.2, 6.5, 10.0, 16.0, 22.0, 32.0, 45.0, 67.0, 90.0, 125.0],
    [1.8, 3.0, 4.5, 7.0, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.0, 3.2, 5.0, 8.5, 13.0, 20.0, 30.0, 40.0, 60.0, 80.0, 112.0, 160.0],
    [2.4, 4.2, 6.5, 10.0, 16.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0],
    [3.4, 5.0, 8.5, 13.0, 20.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0],
    [1.6, 2.6, 4.2, 6.5, 10.0, 16.0, 22.0, 32.0, 45.0, 63.0, 90.0, 125.0],
    [1.8, 3.0, 4.5, 7.5, 11.0, 18.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0],
    [2.0, 3.2, 5.0, 8.5, 13.0, 20.0, 30.0, 40.0, 60.0, 80.0, 112.0, 160.0],
    [2.4, 3.6, 5.5, 9.5, 14.0, 22.0, 32.0, 45.0, 67.0, 90.0, 125.0, 180.0],
    [2.6, 4.2, 6.5, 10.0, 16.0, 25.0, 36.0, 50.0, 71.0, 100.0, 140.0, 200.0],
    [3.4, 5.0, 8.5, 13.0, 20.0, 32.0, 45.0, 63.0, 90.0, 125.0, 180.0, 250.0],
];

/// 按阈值表查找 12 级公差
fn lookup_12(table: &[(f64, [f64; 12])], key: f64, grade: u8) -> f64 {
    let idx = (grade.clamp(1, 12) - 1) as usize;
    for &(max_k, vals) in table {
        if key <= max_k {
            return vals[idx];
        }
    }
    table.last().map(|r| r.1[idx]).unwrap_or(0.0)
}

/// 查找中心距极限偏差 ±fa
fn lookup_fa(a_prime: f64, grade: u8) -> f64 {
    let row = TABLE_FA_CENTER
        .iter()
        .find(|&&(max_a, _)| a_prime <= max_a)
        .map(|r| r.1)
        .unwrap_or_else(|| TABLE_FA_CENTER.last().unwrap().1);
    match grade {
        1..=3 => (row[0] * 0.63_f64.powi((4 - grade as i32).max(0)) * 2.0).round() / 2.0,
        4..=9 => row[(grade - 4) as usize],
        10 => (row[5] * 1.4).round(),
        11 => (row[5] * 2.0).round(),
        _ => (row[5] * 2.8).round(),
    }
}

/// 圆整到 1 µm
fn round_um(v: f64) -> f64 {
    v.round()
}

/// GB 10095-88 表 11 齿厚下偏差代号（与上偏差同查 14 种代号 C~S，向下兼容旧历史 JSON 的 T/U）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToothToleranceCode {
    C,
    D,
    E,
    F,
    G,
    H,
    J,
    K,
    L,
    M,
    N,
    P,
    R,
    #[serde(alias = "T", alias = "U")]
    S,
}

impl Default for ToothToleranceCode {
    fn default() -> Self {
        ToothToleranceCode::L
    }
}

impl ToothToleranceCode {
    pub const ALL: &'static [ToothToleranceCode] = &[
        ToothToleranceCode::C,
        ToothToleranceCode::D,
        ToothToleranceCode::E,
        ToothToleranceCode::F,
        ToothToleranceCode::G,
        ToothToleranceCode::H,
        ToothToleranceCode::J,
        ToothToleranceCode::K,
        ToothToleranceCode::L,
        ToothToleranceCode::M,
        ToothToleranceCode::N,
        ToothToleranceCode::P,
        ToothToleranceCode::R,
        ToothToleranceCode::S,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ToothToleranceCode::C => "C (+1·fpt)",
            ToothToleranceCode::D => "D (0)",
            ToothToleranceCode::E => "E (-2·fpt)",
            ToothToleranceCode::F => "F (-4·fpt)",
            ToothToleranceCode::G => "G (-6·fpt)",
            ToothToleranceCode::H => "H (-8·fpt)",
            ToothToleranceCode::J => "J (-10·fpt)",
            ToothToleranceCode::K => "K (-12·fpt)",
            ToothToleranceCode::L => "L (-16·fpt)",
            ToothToleranceCode::M => "M (-20·fpt)",
            ToothToleranceCode::N => "N (-25·fpt)",
            ToothToleranceCode::P => "P (-32·fpt)",
            ToothToleranceCode::R => "R (-40·fpt)",
            ToothToleranceCode::S => "S (-50·fpt)",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            ToothToleranceCode::C => "C",
            ToothToleranceCode::D => "D",
            ToothToleranceCode::E => "E",
            ToothToleranceCode::F => "F",
            ToothToleranceCode::G => "G",
            ToothToleranceCode::H => "H",
            ToothToleranceCode::J => "J",
            ToothToleranceCode::K => "K",
            ToothToleranceCode::L => "L",
            ToothToleranceCode::M => "M",
            ToothToleranceCode::N => "N",
            ToothToleranceCode::P => "P",
            ToothToleranceCode::R => "R",
            ToothToleranceCode::S => "S",
        }
    }

    /// GB 10095-88 表 11：各代号对应的 fpt 倍数（与上偏差同表查算）
    pub fn fpt_multiplier(self) -> f64 {
        match self {
            ToothToleranceCode::C => 1.0,
            ToothToleranceCode::D => 0.0,
            ToothToleranceCode::E => -2.0,
            ToothToleranceCode::F => -4.0,
            ToothToleranceCode::G => -6.0,
            ToothToleranceCode::H => -8.0,
            ToothToleranceCode::J => -10.0,
            ToothToleranceCode::K => -12.0,
            ToothToleranceCode::L => -16.0,
            ToothToleranceCode::M => -20.0,
            ToothToleranceCode::N => -25.0,
            ToothToleranceCode::P => -32.0,
            ToothToleranceCode::R => -40.0,
            ToothToleranceCode::S => -50.0,
        }
    }
}

/// 按 GB 10095-88 表 5 (±fpt) 与表 11（14 档 C~S）精确查算齿厚上偏差 Ess 与下偏差 Esi (µm)
fn lookup_tooth_thickness_dev_88(
    mn: f64,
    d: f64,
    grade_g2: u8,
    es_code: ToothThicknessCode,
    ei_code: ToothToleranceCode,
) -> (f64, f64) {
    let md_idx = md_row_index(mn, d);
    let fpt_88 = TABLE_FPT[md_idx][(grade_g2.clamp(1, 12) - 1) as usize];
    let ess = round_um(fpt_88 * es_code.fpt_multiplier());
    let esi = round_um(fpt_88 * ei_code.fpt_multiplier());
    (ess, esi)
}

/// GB/T 10095.1—2022 (5.2.3) 圆整规则：
/// - > 10 µm：圆整到最接近的整数
/// - 5 ~ 10 µm：圆整到最接近的 0.5 µm
/// - < 5 µm：圆整到最接近的 0.1 µm
fn round_iso1328(v: f64) -> f64 {
    if v > 10.0 {
        v.round()
    } else if v >= 5.0 {
        (v * 2.0).round() / 2.0
    } else {
        (v * 10.0).round() / 10.0
    }
}

/// 查询单个齿轮的精度公差（支持 GB 10095-88 查表与 GB/T 10095.1-2022 纯解析公式）
fn calc_single_tol(
    label: &str,
    mn: f64,
    alpha_n_deg: f64,
    d: f64,
    b: f64,
    a_prime: f64,
    acc: &AccuracyInput,
    is_pinion: bool,
) -> GearTolerance {
    let g1 = acc.grade_g1.clamp(1, 12);
    let g2 = acc.grade_g2.clamp(1, 12);
    let g3 = acc.grade_g3.clamp(1, 12);

    let (
        fp_cum,
        ff,
        fpt,
        fpb,
        f_beta,
        ff_alpha,
        fh_alpha,
        ff_beta,
        fh_beta,
        fi_prime_one,
        fi_prime_tot,
        fr,
        fw,
        fi_dprime_tot,
        fu_tol,
    ) = match acc.standard {
        AccuracyStandard::Gb10095_1988 => {
            let md_idx = md_row_index(mn, d);
            let fp = lookup_12(TABLE_FP_CUM, d, g1);
            let ff_v = TABLE_FF[md_idx][(g2 - 1) as usize];
            let fpt_v = TABLE_FPT[md_idx][(g2 - 1) as usize];
            let fpb_v = TABLE_FPB[md_idx][(g2 - 1) as usize];
            let fb = if b <= 500.0 {
                lookup_12(TABLE_F_BETA, b, g3)
            } else {
                round_um(lookup_12(TABLE_F_BETA, 500.0, g3) * (b / 500.0).sqrt())
            };
            // GB 10095-88 附录 A1：Fi' = Fp + ff，fi' = 0.6*(fpt + ff)，Fi'' = 1.4*Fr
            let fr_v = if d <= 4000.0 {
                TABLE_FR_88[md_idx][(g1 - 1) as usize]
            } else {
                round_um(TABLE_FR_88[md_idx][(g1 - 1) as usize] * (d / 4000.0).sqrt())
            };
            let fw_v = if d <= 4000.0 {
                lookup_12(TABLE_FW_88, d, g1)
            } else {
                round_um(lookup_12(TABLE_FW_88, 4000.0, g1) * (d / 4000.0).sqrt())
            };
            let fi1 = round_um(0.6 * (fpt_v + ff_v));
            let fit = round_um(fp + ff_v);
            let fid_tot = round_um(1.4 * fr_v);
            (
                fp, ff_v, fpt_v, fpb_v, fb, 0.0, 0.0, 0.0, 0.0, fi1, fit, fr_v, fw_v, fid_tot, 0.0,
            )
        }
        AccuracyStandard::Gb10095_2022 => {
            // GB/T 10095.1—2022 / ISO 1328-1:2013 第 5.3 章公式 (5)~(12)、附录 E (E.1)、附录 F (F.1/F.5)、附录 G (G.2)
            let s1 = 2.0_f64.powf((g1.min(11) as f64 - 5.0) * 0.5);
            let s2 = 2.0_f64.powf((g2.min(11) as f64 - 5.0) * 0.5);
            let s3 = 2.0_f64.powf((g3.min(11) as f64 - 5.0) * 0.5);
            let mn_c = mn.max(0.5);
            let d_c = d.max(5.0);
            let b_c = b.max(4.0);

            // 未圆整基础值（供总公差公式 (9)、(12)、(E.1)、(F.5)、(G.2) 使用）
            let fpt_raw = (0.001 * d_c + 0.4 * mn_c + 5.0) * s2;                       // (5)
            let fp_raw = (0.002 * d_c + 0.55 * d_c.sqrt() + 0.7 * mn_c + 12.0) * s1;   // (6)
            let fha_raw = (0.4 * mn_c + 0.001 * d_c + 4.0) * s2;                       // (7)
            let ffa_raw = (0.55 * mn_c + 5.0) * s2;                                    // (8)
            let f_alpha_raw = (fha_raw * fha_raw + ffa_raw * ffa_raw).sqrt();          // (9)
            let fhb_raw = (0.05 * d_c.sqrt() + 0.35 * b_c.sqrt() + 4.0) * s3;          // (10)
            let ffb_raw = (0.07 * d_c.sqrt() + 0.45 * b_c.sqrt() + 4.0) * s3;          // (11)
            let f_beta_raw = (fhb_raw * fhb_raw + ffb_raw * ffb_raw).sqrt();           // (12)
            let fr_raw = 0.9 * fp_raw;                                                 // (E.1)
            let fis_raw = (0.375 * mn_c + 5.0) * s2;                                   // (F.1, 无修形 fis(design)=0)
            let fis_tot_raw = fp_raw + fis_raw;                                        // (F.5)
            let fu_raw = 2.0 * fpt_raw;                                                // (G.2)

            let fpt_v = round_iso1328(fpt_raw);
            let fp = round_iso1328(fp_raw);
            let f_alpha = round_iso1328(f_alpha_raw);
            let f_beta_v = round_iso1328(f_beta_raw);
            let ffa = round_iso1328(ffa_raw);
            let fha = round_iso1328(fha_raw);
            let ffb = round_iso1328(ffb_raw);
            let fhb = round_iso1328(fhb_raw);
            let fr_v = round_iso1328(fr_raw);
            let fi1 = round_iso1328(fis_raw);
            let fit = round_iso1328(fis_tot_raw);
            let fu_v = round_iso1328(fu_raw);
            let fpb_v = 0.0;
            let fw_v = 0.0;
            let fid_tot = 0.0;
            (
                fp, f_alpha, fpt_v, fpb_v, f_beta_v, ffa, fha, ffb, fhb, fi1, fit, fr_v, fw_v,
                fid_tot, fu_v,
            )
        }
    };

    let _ = a_prime;
    let fi_dprime_one = if acc.standard == AccuracyStandard::Gb10095_1988 {
        round_um((fi_prime_one * 0.72).max(2.0))
    } else {
        0.0
    };

    // 严格按标准分流齿厚极限偏差：
    // - GB 10095-88：默认按表 11 (C~S 乘第 II 组 fpt) 查算，支持手动覆盖；
    // - GB/T 10095.1—2022：新国标已剥离齿厚偏差代号，始终由设计独立输入 Ess/Esi (µm)。
    let (ess, esi, is_manual) = match acc.standard {
        AccuracyStandard::Gb10095_2022 => {
            if is_pinion {
                (acc.manual_ess1_um, acc.manual_esi1_um, true)
            } else {
                (acc.manual_ess2_um, acc.manual_esi2_um, true)
            }
        }
        AccuracyStandard::Gb10095_1988 => {
            if is_pinion && acc.manual_es1 {
                (acc.manual_ess1_um, acc.manual_esi1_um, true)
            } else if !is_pinion && acc.manual_es2 {
                (acc.manual_ess2_um, acc.manual_esi2_um, true)
            } else {
                let (e1, e2) = lookup_tooth_thickness_dev_88(
                    mn,
                    d,
                    g2,
                    acc.tooth_thickness_code,
                    acc.tooth_tol_code,
                );
                (e1, e2, false)
            }
        }
    };

    let an_rad = alpha_n_deg.to_radians();
    let cos_an = an_rad.cos();
    let sin_an = an_rad.sin();
    let (hi, lo) = if ess >= esi { (ess, esi) } else { (esi, ess) };
    // GB 10095-88 表 11 附注：计入径跳折算 ±0.72·Fr·sin(αn)；
    // GB/T 10095.1—2022：新标不含该 88 附注，按纯几何法向投影 Ess/Esi·cos(αn) 换算。
    let (ews, ewi) = match acc.standard {
        AccuracyStandard::Gb10095_1988 => {
            let fr_term = 0.72 * fr * sin_an;
            (
                ((hi * cos_an - fr_term) * 10.0).round() / 10.0,
                ((lo * cos_an + fr_term) * 10.0).round() / 10.0,
            )
        }
        AccuracyStandard::Gb10095_2022 => (
            (hi * cos_an * 10.0).round() / 10.0,
            (lo * cos_an * 10.0).round() / 10.0,
        ),
    };

    GearTolerance {
        label: label.to_string(),
        d,
        b,
        fp_cum_um: fp_cum,
        fi_prime_tot,
        fr_um: fr,
        fw_um: fw,
        fi_dprime_tot,
        fpt_um: fpt,
        fpb_um: fpb,
        ff_um: ff,
        fi_prime_one,
        fi_dprime_one,
        f_beta_um: f_beta,
        ff_alpha_um: ff_alpha,
        fh_alpha_um: fh_alpha,
        ff_beta_um: ff_beta,
        fh_beta_um: fh_beta,
        fu_um: fu_tol,
        ess_um: hi,
        esi_um: lo,
        ews_um: ews,
        ewi_um: ewi,
        ts_um: hi - lo,
        is_manual_es: is_manual,
    }
}

/// 查询齿轮副完整精度数据
pub fn calculate_accuracy(
    mn: f64,
    alpha_n_deg: f64,
    a_prime: f64,
    d1: f64,
    b1: f64,
    d2: f64,
    b2: f64,
    acc: &AccuracyInput,
) -> AccuracyResult {
    let max_grade = match acc.standard {
        AccuracyStandard::Gb10095_2022 => 11,
        AccuracyStandard::Gb10095_1988 => 12,
    };
    let clamped_2022 = acc.standard == AccuracyStandard::Gb10095_2022
        && (acc.grade_g1 > 11 || acc.grade_g2 > 11 || acc.grade_g3 > 11);
    let g1_num = acc.grade_g1.clamp(1, max_grade);
    let g2_num = acc.grade_g2.clamp(1, max_grade);
    let g3_num = acc.grade_g3.clamp(1, max_grade);
    let fa_num = acc.grade_fa.clamp(1, 12);

    let designation = match acc.standard {
        AccuracyStandard::Gb10095_1988 => {
            let code_pair = format!(
                "{}{}",
                acc.tooth_thickness_code.short(),
                acc.tooth_tol_code.short()
            );
            if acc.manual_es1 && acc.manual_es2 {
                if g1_num == g2_num && g2_num == g3_num {
                    format!("{g1_num} GB 10095-88")
                } else {
                    format!("{g1_num}-{g2_num}-{g3_num} GB 10095-88")
                }
            } else if g1_num == g2_num && g2_num == g3_num {
                format!("{g1_num}{code_pair} GB 10095-88")
            } else {
                format!("{g1_num}-{g2_num}-{g3_num} {code_pair} GB 10095-88")
            }
        }
        AccuracyStandard::Gb10095_2022 => {
            // GB/T 10095.1—2022 规范标记：仅标齿面精度等级与标准号，不混入旧标 C~S 双字母代号
            if g1_num == g2_num && g2_num == g3_num {
                format!("{g1_num} GB/T 10095.1-2022")
            } else {
                format!("{g1_num}-{g2_num}-{g3_num} GB/T 10095.1-2022")
            }
        }
    };

    let fa_center = match acc.standard {
        AccuracyStandard::Gb10095_1988 => lookup_fa(a_prime, fa_num),
        AccuracyStandard::Gb10095_2022 => 0.0,
    };

    let g1 = calc_single_tol("小齿轮 (z₁)", mn, alpha_n_deg, d1, b1, a_prime, acc, true);
    let g2 = calc_single_tol("大齿轮 (z₂)", mn, alpha_n_deg, d2, b2, a_prime, acc, false);

    let note = match acc.standard {
        AccuracyStandard::Gb10095_1988 => "说明：GB 10095-88 模式下，Fp(表1) / Fr(表2) / ff(表4) / fpt(表5) / fpb(表6) / Fβ(表7) / ±fa(表10) / Fw(表C1) 严格查自标准分档表；Fi'/fi'/Fi'' 按附录 A1 关系式计算；双字母齿厚偏差按表 11（C~S 乘第 II 组 fpt）精确查算，公法线平均长度极限偏差按表 11 附注计入 ±0.72·Fr·sin αn。".into(),
        AccuracyStandard::Gb10095_2022 => {
            let mut n = "说明：GB/T 10095.1—2022 模式（等同 ISO 1328-1:2013）严格按标准公式 (5)~(12)、附录 E (FrT=0.9FpT)、附录 F (fisT/FisT)、附录 G (fuT=2fpT) 及 5.2.3 圆整规则计算，适用 1~11 级；本标准仅规范单齿轮齿面几何精度，不含旧标 C~S 齿厚代号、±fa 与 Fw，齿厚极限偏差 Ess/Esi 由设计按侧隙要求独立输入，公法线偏差按 Ess/Esi·cos αn 给出。".to_string();
            if clamped_2022 {
                n.push_str("（注：输入等级超过 11 级，已按 2022 版上限 11 级计算）");
            }
            n
        }
    };

    AccuracyResult {
        standard: acc.standard,
        grade_g1: g1_num,
        grade_g2: g2_num,
        grade_g3: g3_num,
        grade_fa: fa_num,
        designation,
        fa_center_um: fa_center,
        g1,
        g2,
        note,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gb10095_table_values() {
        let acc = AccuracyInput {
            standard: AccuracyStandard::Gb10095_1988,
            grade_g1: 7,
            grade_g2: 7,
            grade_g3: 7,
            grade_fa: 7,
            ..Default::default()
        };
        let res = calculate_accuracy(4.0, 20.0, 130.0, 80.0, 55.0, 180.0, 50.0, &acc);
        // d1=80 <= 80 -> Fp 7级 = 32 µm (TABLE_FP_CUM 第 4 档)
        assert_eq!(res.g1.fp_cum_um, 32.0);
        // d2=180 <= 200 -> Fp 7级 = 45 µm
        assert_eq!(res.g2.fp_cum_um, 45.0);
        // b1=55 <= 100 -> Fβ 7级 = 20 µm
        assert_eq!(res.g1.f_beta_um, 20.0);
        // b2=50 <= 50 -> Fβ 7级 = 16 µm
        assert_eq!(res.g2.f_beta_um, 16.0);
        // a=130 <= 160 -> ±fa 7级 = 23 µm
        assert_eq!(res.fa_center_um, 23.0);
        // 核验修正过的两处 datacl.xdb 原文件笔误：
        // R74 (表 4 ff 行 21: 1600<d<=2500, 3.5<m<=6.3, 4级 = 11.5)、R187 (±fa a=3500 9级 = 675)
        let res_fix = calculate_accuracy(
            5.0,
            20.0,
            3500.0,
            2000.0,
            40.0,
            120.0,
            40.0,
            &AccuracyInput {
                standard: AccuracyStandard::Gb10095_1988,
                grade_g1: 4,
                grade_g2: 4,
                grade_g3: 4,
                grade_fa: 9,
                ..Default::default()
            },
        );
        assert_eq!(res_fix.g1.ff_um, 11.5);
        assert_eq!(res_fix.fa_center_um, 675.0);
        // 核验 GB 10095-88 实际案例：m=8, z=76 (d=608, 400<d<=800, 6.3<m<=10), 8-7-7 JL
        let r_608 = calculate_accuracy(
            8.0,
            20.0,
            484.0,
            608.0,
            70.0,
            360.0,
            50.0,
            &AccuracyInput {
                standard: AccuracyStandard::Gb10095_1988,
                grade_g1: 8,
                grade_g2: 7,
                grade_g3: 7,
                grade_fa: 7,
                tooth_thickness_code: ToothThicknessCode::J,
                tooth_tol_code: ToothToleranceCode::L,
                ..Default::default()
            },
        );
        assert_eq!(r_608.g1.fp_cum_um, 160.0);
        assert_eq!(r_608.g1.fr_um, 100.0); // 表 2: 400<d<=800, 6.3<m<=10, 8级 = 100
        assert_eq!(r_608.g1.fw_um, 63.0);  // 表 C1: 400<d<=800, 8级 = 63
        assert_eq!(r_608.g1.fpt_um, 25.0); // 表 5: 400<d<=800, 6.3<m<=10, 7级 = 25
        assert_eq!(r_608.g1.fpb_um, 22.0); // 表 6: 400<d<=800, 6.3<m<=10, 7级 = 22
        assert_eq!(r_608.g1.ff_um, 24.0);  // 表 4: 400<d<=800, 6.3<m<=10, 7级 = 24
        assert_eq!(r_608.g1.fi_prime_tot, 184.0); // 附录 A1: Fp + ff = 160 + 24
        assert_eq!(r_608.g1.ess_um, -250.0); // 表 11: J = -10 * fpt(7级=25)
        assert_eq!(r_608.g1.esi_um, -400.0); // 表 11: L = -16 * fpt(7级=25)
        // Ewms = Ess*cos(20°) - 0.72*Fr*sin(20°) = -234.92 - 24.63 = -259.6
        // Ewmi = Esi*cos(20°) + 0.72*Fr*sin(20°) = -375.88 + 24.63 = -351.3
        assert!((r_608.g1.ews_um - (-259.6)).abs() < 0.2);
        assert!((r_608.g1.ewi_um - (-351.3)).abs() < 0.2);
    }

    #[test]
    fn test_dual_tooth_thickness_codes() {
        let base_acc = AccuracyInput {
            standard: AccuracyStandard::Gb10095_1988,
            grade_g1: 7,
            grade_g2: 7,
            grade_g3: 7,
            tooth_thickness_code: ToothThicknessCode::F,
            tooth_tol_code: ToothToleranceCode::L,
            ..Default::default()
        };
        let fl = calculate_accuracy(4.0, 20.0, 130.0, 80.0, 55.0, 180.0, 50.0, &base_acc);
        assert!(fl.designation.contains("7FL"));
        // d=80(<=125), m=4(3.5~6.3), 7级 -> fpt = 18 µm; F=-4*18=-72, L=-16*18=-288
        assert_eq!(fl.g1.fpt_um, 18.0);
        assert_eq!(fl.g1.ess_um, -72.0);
        assert_eq!(fl.g1.esi_um, -288.0);

        let fk = calculate_accuracy(
            4.0,
            20.0,
            130.0,
            80.0,
            55.0,
            180.0,
            50.0,
            &AccuracyInput {
                tooth_tol_code: ToothToleranceCode::K,
                ..base_acc.clone()
            },
        );
        assert!(fk.designation.contains("7FK"));
        // K (-12*fpt) 比 L (-16*fpt) 齿厚下偏差绝对值更小，故同上偏差 F 时 Ts 更严
        assert_eq!(fk.g1.ess_um, fl.g1.ess_um);
        assert_eq!(fk.g1.esi_um, -216.0);
        assert!(fk.g1.ts_um < fl.g1.ts_um);

        let jl = calculate_accuracy(
            4.0,
            20.0,
            130.0,
            80.0,
            55.0,
            180.0,
            50.0,
            &AccuracyInput {
                tooth_thickness_code: ToothThicknessCode::J,
                ..base_acc
            },
        );
        assert!(jl.designation.contains("7JL"));
        // GB 10095-88 表 11：J=-10*fpt=-180 < F=-4*fpt=-72（字母越靠后减薄量越大）
        assert_eq!(jl.g1.ess_um, -180.0);
        assert!(jl.g1.ess_um < fl.g1.ess_um);

        // 兼容旧历史 JSON（缺少 tooth_tol_code 字段时自动默认为 L；旧 T/U 映射至 S）
        let old_json = r#"{"grade_g1":7,"tooth_thickness_code":"G"}"#;
        let parsed: AccuracyInput = serde_json::from_str(old_json).unwrap();
        assert_eq!(parsed.tooth_thickness_code, ToothThicknessCode::G);
        assert_eq!(parsed.tooth_tol_code, ToothToleranceCode::L);
        let legacy_tu: AccuracyInput = serde_json::from_str(r#"{"tooth_tol_code":"U"}"#).unwrap();
        assert_eq!(legacy_tu.tooth_tol_code, ToothToleranceCode::S);
    }

    #[test]
    fn test_gb10095_2022_iso1328_formulas() {
        let acc = AccuracyInput {
            standard: AccuracyStandard::Gb10095_2022,
            grade_g1: 7,
            grade_g2: 7,
            grade_g3: 7,
            manual_ess1_um: -50.0,
            manual_esi1_um: -130.0,
            ..Default::default()
        };
        let res = calculate_accuracy(4.0, 20.0, 130.0, 80.0, 55.0, 180.0, 50.0, &acc);
        // 2022 新标标记严格不拼旧标双字母 FL/JL
        assert_eq!(res.designation, "7 GB/T 10095.1-2022");
        assert_eq!(res.fa_center_um, 0.0);
        assert_eq!(res.g1.fw_um, 0.0);
        assert_eq!(res.g1.fpb_um, 0.0);
        // 2022 新标齿厚偏差直接采用独立输入值，公法线按 Ess/Esi·cos αn 换算
        assert!(res.g1.is_manual_es);
        assert_eq!(res.g1.ess_um, -50.0);
        assert_eq!(res.g1.esi_um, -130.0);
        assert!((res.g1.ews_um - (-50.0 * 20.0_f64.to_radians().cos())).abs() < 0.15);
        assert!((res.g1.ewi_um - (-130.0 * 20.0_f64.to_radians().cos())).abs() < 0.15);
        // 核验 GB/T 10095.1—2022 公式 (5)~(12), E.1, F.1, F.5, G.2 (mn=4, d=80, b=55, A=7)
        assert_eq!(res.g1.fpt_um, 13.0);
        assert_eq!(res.g1.fp_cum_um, 40.0);
        assert_eq!(res.g1.fr_um, 36.0);
        assert_eq!(res.g1.fh_alpha_um, 11.0);
        assert_eq!(res.g1.ff_alpha_um, 14.0);
        assert_eq!(res.g1.ff_um, 18.0);
        assert_eq!(res.g1.fh_beta_um, 14.0);
        assert_eq!(res.g1.ff_beta_um, 16.0);
        assert_eq!(res.g1.f_beta_um, 21.0);
        assert_eq!(res.g1.fi_prime_one, 13.0);
        assert_eq!(res.g1.fi_prime_tot, 53.0);
        assert_eq!(res.g1.fu_um, 27.0);
        // 核验 5.2.3 圆整规则：5~10 µm 按 0.5 µm，小于 5 µm 按 0.1 µm
        assert_eq!(round_iso1328(4.26), 4.3);
        assert_eq!(round_iso1328(7.24), 7.0);
        assert_eq!(round_iso1328(7.26), 7.5);
        assert_eq!(round_iso1328(10.6), 11.0);
        // 旧版历史 JSON 无 standard 字段时应默认回退到 Gb10095_1988
        let old: AccuracyInput = serde_json::from_str(r#"{"grade_g1":7}"#).unwrap();
        assert_eq!(old.standard, AccuracyStandard::Gb10095_1988);
        // 新建默认值应为最新 GB/T 10095.1—2022
        assert_eq!(AccuracyInput::default().standard, AccuracyStandard::Gb10095_2022);
    }

    #[test]
    fn test_manual_tooth_thickness_override() {
        let acc = AccuracyInput {
            manual_es1: true,
            manual_ess1_um: -40.0,
            manual_esi1_um: -100.0,
            ..Default::default()
        };
        let res = calculate_accuracy(3.0, 20.0, 100.0, 60.0, 30.0, 140.0, 30.0, &acc);
        assert!(res.g1.is_manual_es);
        assert_eq!(res.g1.ess_um, -40.0);
        assert_eq!(res.g1.esi_um, -100.0);
        assert_eq!(res.g1.ts_um, 60.0);
    }

    #[test]
    fn test_gb10095_d_zero_ess_and_2022_grade12_clamp() {
        // GB 10095-88 表 11 中 D 代号对应零偏差 Ess = 0（C=+1·fpt，E=-2·fpt ... S=-50·fpt）
        let d_acc = AccuracyInput {
            standard: AccuracyStandard::Gb10095_1988,
            grade_g1: 7,
            grade_g2: 7,
            tooth_thickness_code: ToothThicknessCode::D,
            ..Default::default()
        };
        let r_d = calculate_accuracy(4.0, 20.0, 130.0, 80.0, 55.0, 180.0, 50.0, &d_acc);
        assert_eq!(r_d.g1.ess_um, 0.0);

        // GB/T 10095.1-2022 仅定义 1~11 级，传入 12 级应钳位至 11 级并在说明中提示
        let g12 = AccuracyInput {
            standard: AccuracyStandard::Gb10095_2022,
            grade_g1: 12,
            grade_g2: 12,
            grade_g3: 12,
            ..Default::default()
        };
        let r12 = calculate_accuracy(4.0, 20.0, 130.0, 80.0, 55.0, 180.0, 50.0, &g12);
        assert_eq!(r12.grade_g1, 11);
        assert!(r12.designation.starts_with("11"));
        assert!(r12.note.contains("11 级"));
    }
}
