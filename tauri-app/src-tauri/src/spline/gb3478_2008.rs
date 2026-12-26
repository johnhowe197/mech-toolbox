//! GB/T 3478.1—2008《圆柱直齿渐开线花键（米制模数 齿侧配合）第1部分：总论》
//! (ISO 4156-1:2005, MOD) 官方规范表与第 8 章解析公式。

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// GB/T 3478.1—2008 标准模数序列（表 2，含 0.25 仅限 45°）
pub const GB2008_MODULES: &[f64] = &[
    0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0,
];

/// 表 B.1 齿圈径向跳动公差 Fr 等级（与花键公差等级 4~7 无关）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FrGrade {
    A,
    #[default]
    B,
    C,
    D,
}

impl FrGrade {
    pub const ALL: &'static [FrGrade] = &[FrGrade::A, FrGrade::B, FrGrade::C, FrGrade::D];

    pub fn label(self) -> &'static str {
        match self {
            FrGrade::A => "A 级",
            FrGrade::B => "B 级",
            FrGrade::C => "C 级",
            FrGrade::D => "D 级",
        }
    }

    pub fn idx(self) -> usize {
        match self {
            FrGrade::A => 0,
            FrGrade::B => 1,
            FrGrade::C => 2,
            FrGrade::D => 3,
        }
    }
}

/// 15 档分度圆直径/大径/小径上界 (mm)，用于表 23 / 表 24 / 表 25
const DIAM_BOUNDS_15: [f64; 14] = [
    6.0, 10.0, 18.0, 30.0, 50.0, 80.0, 120.0, 180.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0,
];

#[inline]
pub fn diam_band_idx(diam: f64) -> usize {
    DIAM_BOUNDS_15
        .iter()
        .position(|&b| diam <= b)
        .unwrap_or(14)
}

/// 表 22：齿向公差 Fβ (µm) — 4~7 级 × 6 档长度 (≤10, ≤20, ≤35, ≤50, ≤70, ≤100)
/// 超过 100 mm 按 8.6 公式计算。
pub const TABLE22_FBETA_UM: [[f64; 6]; 4] = [
    [7.0, 9.0, 11.0, 13.0, 15.0, 18.0],   // 4 级
    [11.0, 14.0, 17.0, 20.0, 24.0, 29.0], // 5 级
    [18.0, 22.0, 27.0, 32.0, 38.0, 45.0], // 6 级
    [28.0, 36.0, 44.0, 52.0, 61.0, 72.0], // 7 级
];

/// 表 23：作用齿厚 Sv 上偏差 esv (µm) — [d, e, f, h, js(参考), k]
/// 注：表 23 中 js 列为 ±1..±15 参考值，附录 C.5 示例按 ±(T+λ)/2 计算。
pub const TABLE23_ESV_UM: [[i32; 6]; 15] = [
    [-19, -11, -6, 0, 1, 4],     // <= 6
    [-24, -14, -8, 0, 2, 5],     // >6 ~ 10
    [-30, -18, -10, 0, 2, 7],    // >10 ~ 18
    [-37, -22, -13, 0, 3, 8],    // >18 ~ 30
    [-46, -28, -16, 0, 3, 10],   // >30 ~ 50
    [-58, -35, -20, 0, 4, 13],   // >50 ~ 80
    [-73, -44, -25, 0, 5, 16],   // >80 ~ 120
    [-87, -52, -30, 0, 6, 19],   // >120 ~ 180
    [-104, -62, -36, 0, 7, 23],  // >180 ~ 250
    [-119, -71, -41, 0, 8, 26],  // >250 ~ 315
    [-135, -81, -46, 0, 9, 30],  // >315 ~ 400
    [-152, -91, -52, 0, 10, 33], // >400 ~ 500
    [-173, -104, -60, 0, 12, 38],// >500 ~ 630
    [-195, -117, -67, 0, 13, 43],// >630 ~ 800
    [-223, -134, -77, 0, 15, 49],// >800 ~ 1000
];

/// 表 24：外花键小径 Die 上偏差 esv/tan(αD) (µm) — [d, e, f] × [30°, 37.5°, 45°]
/// 注：表 24 注 a 说明采用 h/js/k 时大径取值为 0。
pub const TABLE24_RADIAL_DEV_UM: [[[i32; 3]; 3]; 15] = [
    [[-33, -25, -19], [-19, -14, -11], [-10, -8, -6]],     // <= 6
    [[-42, -31, -24], [-24, -18, -14], [-14, -10, -8]],    // >6 ~ 10
    [[-52, -39, -30], [-31, -23, -18], [-17, -13, -10]],   // >10 ~ 18
    [[-64, -48, -37], [-38, -29, -22], [-23, -17, -13]],   // >18 ~ 30
    [[-80, -60, -46], [-48, -36, -28], [-28, -21, -16]],   // >30 ~ 50
    [[-100, -76, -58], [-61, -46, -35], [-35, -26, -20]],  // >50 ~ 80
    [[-126, -95, -73], [-76, -57, -44], [-43, -33, -25]],  // >80 ~ 120
    [[-151, -113, -87], [-90, -68, -52], [-52, -39, -30]], // >120 ~ 180
    [[-180, -136, -104], [-107, -81, -62], [-62, -47, -36]], // >180 ~ 250
    [[-206, -155, -119], [-123, -93, -71], [-71, -53, -41]], // >250 ~ 315
    [[-234, -176, -135], [-140, -106, -81], [-80, -60, -46]], // >315 ~ 400
    [[-263, -198, -152], [-158, -119, -91], [-90, -68, -52]], // >400 ~ 500
    [[-300, -225, -173], [-180, -135, -104], [-104, -78, -60]], // >500 ~ 630
    [[-338, -254, -195], [-203, -152, -117], [-116, -87, -67]], // >630 ~ 800
    [[-386, -290, -223], [-232, -175, -134], [-133, -100, -77]], // >800 ~ 1000
];

/// 表 25：标准公差 IT10 / IT11 / IT12 (µm) — 也是内花键小径 H10 / H11 / H12 上偏差
pub const TABLE25_IT_UM: [[i32; 3]; 15] = [
    [48, 75, 120],   // <= 6
    [58, 90, 150],   // >6 ~ 10
    [70, 110, 180],  // >10 ~ 18
    [84, 130, 210],  // >18 ~ 30
    [100, 160, 250], // >30 ~ 50
    [120, 190, 300], // >50 ~ 80
    [140, 220, 350], // >80 ~ 120
    [160, 250, 400], // >120 ~ 180
    [185, 290, 460], // >180 ~ 250
    [210, 320, 520], // >250 ~ 315
    [230, 360, 570], // >315 ~ 400
    [250, 400, 630], // >400 ~ 500
    [280, 440, 700], // >500 ~ 630
    [320, 500, 800], // >630 ~ 800
    [360, 560, 900], // >800 ~ 1000
];

/// 附录 B 表 B.1：齿圈径向跳动公差 Fr (µm) — [m档][D档][A/B/C/D]
/// 注：原标准 PDF m<=3, D>400~800, C级误印为 `405`，按 R20 优先数系及上下行规律修正为 `45`。
pub const TABLE_B1_FR_UM: [[[i32; 4]; 4]; 3] = [
    // m <= 3
    [
        [10, 16, 25, 36], // D <= 125
        [15, 22, 36, 50], // 125 < D <= 400
        [18, 28, 45, 63], // 400 < D <= 800 (原件误印 405)
        [20, 32, 50, 71], // D > 800
    ],
    // 4 <= m <= 6 (3 < m <= 6)
    [
        [12, 20, 32, 45],
        [16, 25, 40, 56],
        [20, 32, 50, 71],
        [22, 36, 56, 80],
    ],
    // m = 8, 10 (m > 6)
    [
        [15, 22, 36, 50],
        [18, 28, 45, 63],
        [22, 36, 56, 80],
        [25, 40, 63, 90],
    ],
];

/// 第 8 章公差精确计算结果 (µm)
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Tol2008Result {
    pub t_plus_lambda_um: f64,
    pub lambda_um: f64,
    pub fp_um: f64,
    pub f_alpha_um: f64,
    pub f_beta_um: f64,
    pub f_beta_actual_um: f64,
}

/// 8.1 公差单位 i_d (µm)
#[inline]
pub fn tol_unit_id(d_mm: f64) -> f64 {
    if d_mm <= 500.0 {
        0.45 * d_mm.cbrt() + 0.001 * d_mm
    } else {
        0.004 * d_mm + 2.1
    }
}

/// 8.1 公差单位 i_E / i_S (µm)
#[inline]
pub fn tol_unit_es(es_mm: f64) -> f64 {
    0.45 * es_mm.cbrt() + 0.001 * es_mm
}

/// 8.1~8.6 按 GB/T 3478.1—2008 第 8 章公式计算全部公差 (µm)
///
/// - `use_std_lambda_len = true`: 按表 7~21 及附录 C 基准长度 `g = D/2` 计算 `λ`；
/// - `use_std_lambda_len = false`: 按实际配合长度 `fit_len_mm` 计算 `λ`。
pub fn calc_tolerances(
    m: f64,
    z: u32,
    fit_len_mm: f64,
    grade: u8,
    use_std_lambda_len: bool,
) -> Tol2008Result {
    let g_idx = grade.clamp(4, 7);
    let d = m * z as f64;
    let e_basic = 0.5 * PI * m;
    let id = tol_unit_id(d);
    let ie = tol_unit_es(e_basic);

    let (k_id, k_ie, fp_a, fp_b, fa_a, fa_b, fb_a, fb_b) = match g_idx {
        4 => (10.0, 40.0, 2.5, 6.3, 1.6, 10.0, 0.8, 4.0),
        5 => (16.0, 64.0, 3.55, 9.0, 2.5, 16.0, 1.0, 5.0),
        6 => (25.0, 100.0, 5.0, 12.5, 4.0, 25.0, 1.25, 6.3),
        _ => (40.0, 160.0, 7.1, 18.0, 6.3, 40.0, 2.0, 10.0),
    };

    let t_plus_lambda_um = k_id * id + k_ie * ie;
    let half_circ = PI * d * 0.5;
    let fp_um = fp_a * half_circ.sqrt() + fp_b;
    let phi_f = m + 0.0125 * d;
    let f_alpha_um = fa_a * phi_f + fa_b;

    let f_beta_actual_um = fb_a * fit_len_mm.max(0.1).sqrt() + fb_b;
    let g_lambda = if use_std_lambda_len {
        (d * 0.5).max(0.1)
    } else {
        fit_len_mm.max(0.1)
    };
    let f_beta_for_lambda = fb_a * g_lambda.sqrt() + fb_b;
    let lambda_um = 0.6 * (fp_um * fp_um + f_alpha_um * f_alpha_um + f_beta_for_lambda * f_beta_for_lambda).sqrt();

    Tol2008Result {
        t_plus_lambda_um,
        lambda_um,
        fp_um,
        f_alpha_um,
        f_beta_um: f_beta_for_lambda,
        f_beta_actual_um,
    }
}

/// 查表 22 齿向公差 Fβ (µm)，超过 100 mm 按 8.6 公式计算
pub fn lookup_fbeta_table22_um(bc_mm: f64, grade: u8) -> f64 {
    let gi = (grade.clamp(4, 7) - 4) as usize;
    if bc_mm <= 10.0 {
        TABLE22_FBETA_UM[gi][0]
    } else if bc_mm <= 20.0 {
        TABLE22_FBETA_UM[gi][1]
    } else if bc_mm <= 35.0 {
        TABLE22_FBETA_UM[gi][2]
    } else if bc_mm <= 50.0 {
        TABLE22_FBETA_UM[gi][3]
    } else if bc_mm <= 70.0 {
        TABLE22_FBETA_UM[gi][4]
    } else if bc_mm <= 100.0 {
        TABLE22_FBETA_UM[gi][5]
    } else {
        match gi {
            0 => 0.07 * bc_mm + 11.0,
            1 => 0.10 * bc_mm + 19.0,
            2 => 0.16 * bc_mm + 29.0,
            _ => 0.25 * bc_mm + 47.0,
        }
    }
}

/// 查表 25 标准公差 (µm)，按模数自动选 IT10 / IT11 / IT12（注：m<1→IT10, 1≤m≤1.75→IT11, m≥2→IT12）
pub fn lookup_it_dii_dee_um(diam_mm: f64, m: f64) -> (i32, &'static str) {
    let row = TABLE25_IT_UM[diam_band_idx(diam_mm)];
    if m < 0.999 {
        (row[0], "10")
    } else if m < 1.999 {
        (row[1], "11")
    } else {
        (row[2], "12")
    }
}

/// 查表 25 IT12 (µm)（用于内花键大径 Dei 和外花键小径 Die）
pub fn lookup_it12_um(diam_mm: f64) -> i32 {
    TABLE25_IT_UM[diam_band_idx(diam_mm)][2]
}

/// 查表 B.1 齿圈径向跳动公差 Fr (µm)
pub fn lookup_fr_b1_um(m: f64, d_mm: f64, grade: FrGrade) -> i32 {
    let m_idx = if m <= 3.001 {
        0
    } else if m <= 6.5 {
        1
    } else {
        2
    };
    let d_idx = if d_mm <= 125.0 {
        0
    } else if d_mm <= 400.0 {
        1
    } else if d_mm <= 800.0 {
        2
    } else {
        3
    };
    TABLE_B1_FR_UM[m_idx][d_idx][grade.idx()]
}

/// 查表 23 某直径档的全部 6 列 [d, e, f, h, js, k] (µm)
pub fn lookup_esv_row_2008(d_mm: f64) -> [i32; 6] {
    TABLE23_ESV_UM[diam_band_idx(d_mm)]
}

/// 查表 24 外花键小径 Die 上偏差 esv/tan(αD) (µm)（fit_idx: 0=d, 1=e, 2=f）
pub fn lookup_table24_die_dev_um(d_mm: f64, fit_idx: usize, alpha_deg: f64) -> Option<i32> {
    if fit_idx > 2 {
        return None;
    }
    let a_idx = if (alpha_deg - 30.0).abs() < 1.5 {
        0
    } else if (alpha_deg - 37.5).abs() < 1.5 {
        1
    } else if (alpha_deg - 45.0).abs() < 1.5 {
        2
    } else {
        return None;
    };
    Some(TABLE24_RADIAL_DEV_UM[diam_band_idx(d_mm)][fit_idx][a_idx])
}

/// 表 3：按齿条形刀具加工原理计算外花键渐开线起始圆直径最大值 DFe max (mm)
pub fn calc_dfe_max(d: f64, db: f64, alpha: f64, hs: f64, esv_mm: f64) -> f64 {
    let sin_a = alpha.sin();
    let tan_a = alpha.tan();
    let num = hs - 0.5 * esv_mm / tan_a;
    let term = 0.5 * d * sin_a - num / sin_a;
    2.0 * ((0.5 * db).powi(2) + term.powi(2)).sqrt()
}

/// 附录 C 注：公式推荐内花键量棒直径 D'Ri (mm)
pub fn recommend_pin_int_2008(d: f64, db: f64, alpha: f64, e_max: f64, d_ci: f64) -> Option<f64> {
    if d_ci <= db || db <= 0.0 || d <= 0.0 {
        return None;
    }
    let alpha_ci = (db / d_ci).clamp(-1.0, 1.0).acos();
    let inv_a = alpha.tan() - alpha;
    let inv_ci = alpha_ci.tan() - alpha_ci;
    let arg = alpha_ci - e_max / d + inv_ci - inv_a;
    if arg <= 0.0 || arg >= PI * 0.49 {
        return None;
    }
    let dri = db * (alpha_ci.tan() - arg.tan());
    (dri.is_finite() && dri > 0.0).then_some(dri)
}

/// 附录 C 注：公式推荐外花键量棒直径 D'Re (mm)
pub fn recommend_pin_ext_2008(
    z: u32,
    d: f64,
    db: f64,
    alpha: f64,
    s_min: f64,
    d_ce: f64,
) -> Option<f64> {
    if d_ce <= db || db <= 0.0 || d <= 0.0 {
        return None;
    }
    let alpha_ce = (db / d_ce).clamp(-1.0, 1.0).acos();
    let inv_a = alpha.tan() - alpha;
    let inv_ce = alpha_ce.tan() - alpha_ce;
    let arg = alpha_ce + inv_ce + PI / z as f64 - s_min / d - inv_a;
    if arg <= 0.0 || arg >= PI * 0.49 {
        return None;
    }
    let dre = db * (arg.tan() - alpha_ce.tan());
    (dre.is_finite() && dre > 0.0).then_some(dre)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table10_m1_spot_check() {
        // 核验 GB/T 3478.1-2008 表 10 (m=1 mm) 与官方高清抄录表一致 (误差 <= 0.6 µm，即 round 后相等)
        let cases: &[(u32, u8, i32, i32, i32, i32)] = &[
            (10, 4, 31, 13, 16, 12),
            (10, 5, 49, 18, 23, 19),
            (10, 6, 77, 27, 32, 30),
            (10, 7, 123, 40, 46, 47),
            (25, 4, 34, 16, 22, 12),
            (25, 5, 55, 23, 31, 19),
            (25, 6, 86, 33, 44, 30),
            (25, 7, 138, 48, 62, 48),
            (55, 4, 39, 20, 30, 13),
            (55, 5, 62, 29, 42, 20),
            (55, 6, 97, 41, 59, 32),
            (55, 7, 154, 60, 84, 51),
        ];
        for &(z, g, tl, lam, fp, fa) in cases {
            let r = calc_tolerances(1.0, z, 10.0, g, true);
            assert!(
                (r.t_plus_lambda_um - tl as f64).abs() <= 0.65,
                "m=1 z={z} g={g} T+λ: got {:.3}, exp {tl}",
                r.t_plus_lambda_um
            );
            assert!(
                (r.lambda_um - lam as f64).abs() <= 0.65,
                "m=1 z={z} g={g} λ: got {:.3}, exp {lam}",
                r.lambda_um
            );
            assert!(
                (r.fp_um - fp as f64).abs() <= 0.65,
                "m=1 z={z} g={g} Fp: got {:.3}, exp {fp}",
                r.fp_um
            );
            assert!(
                (r.f_alpha_um - fa as f64).abs() <= 0.65,
                "m=1 z={z} g={g} Fα: got {:.3}, exp {fa}",
                r.f_alpha_um
            );
        }
    }

    #[test]
    fn test_table21_m10_spot_check() {
        let cases: &[(u32, u8, i32, i32, i32, i32)] = &[
            (10, 4, 68, 29, 38, 28),
            (10, 7, 270, 94, 107, 111),
            (30, 5, 126, 61, 86, 50),
            (45, 4, 85, 49, 73, 35),
            (45, 5, 135, 71, 103, 55),
            (45, 6, 211, 103, 145, 88),
            (45, 7, 338, 151, 207, 138),
            (55, 7, 355, 164, 227, 146),
        ];
        for &(z, g, tl, lam, fp, fa) in cases {
            let r = calc_tolerances(10.0, z, 100.0, g, true);
            assert!(
                (r.t_plus_lambda_um - tl as f64).abs() <= 1.0,
                "m=10 z={z} g={g} T+λ: got {:.3}, exp {tl}",
                r.t_plus_lambda_um
            );
            assert!(
                (r.lambda_um - lam as f64).abs() <= 0.7,
                "m=10 z={z} g={g} λ: got {:.3}, exp {lam}",
                r.lambda_um
            );
            assert!(
                (r.fp_um - fp as f64).abs() <= 0.7,
                "m=10 z={z} g={g} Fp: got {:.3}, exp {fp}",
                r.fp_um
            );
            assert!(
                (r.f_alpha_um - fa as f64).abs() <= 0.7,
                "m=10 z={z} g={g} Fα: got {:.3}, exp {fa}",
                r.f_alpha_um
            );
        }
    }
}
