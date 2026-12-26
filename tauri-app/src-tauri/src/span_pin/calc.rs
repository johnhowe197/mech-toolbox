//! 公法线长度、量棒距（外跨棒距 / 内棒间距）及上下偏差精确计算内核。
//! 覆盖原工具 `公法线、量棒距及上下偏差.exe` 的全部核心能力：
//! - 支持外齿轮/内齿轮、直齿/斜齿
//! - 支持“齿厚上下偏差代号查算（GB 10095-88）”与“直接输入齿厚上下偏差 Ess / Esi”两种模式
//! - 采用精确两端重算（无近似微分截断误差），输出公法线 Wk 与量棒距 M 的上下偏差与极限尺寸
//! - 自动核验量棒接触切点是否处于基圆与齿顶圆有效区间内
//! - 支持实测值（实测 Wk / 实测 M）反算实际法面齿厚偏差与合格判定

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

use crate::gear::calc::{inv, inv_inv, recommended_k};
use crate::gear::gb10095::{
    self, AccuracyInput, AccuracyStandard, ToothThicknessCode, ToothToleranceCode,
};

/// 常用标准量棒/量球直径序列 (mm)
pub const STANDARD_PIN_DIAMETERS: &[f64] = &[
    1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.75, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5, 7.0, 7.5,
    8.0, 8.5, 9.0, 9.5, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 22.0,
    25.0, 28.0, 30.0, 32.0, 36.0, 40.0,
];

/// 齿廓类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GearKind {
    External,
    Internal,
}

impl GearKind {
    pub fn label(self) -> &'static str {
        match self {
            GearKind::External => "外齿轮",
            GearKind::Internal => "内齿轮",
        }
    }
}

/// 齿厚偏差输入模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviationMode {
    /// 按 GB 10095-88 齿厚偏差代号 + 公差等级查算
    ByCode,
    /// 直接输入齿厚上/下偏差 Ess / Esi (mm)
    DirectMm,
    /// 直接输入齿厚上/下偏差 Ess / Esi (µm)
    DirectUm,
}

impl DeviationMode {
    pub fn label(self) -> &'static str {
        match self {
            DeviationMode::ByCode => "GB 10095-88 查表 (C~S 双代号)",
            DeviationMode::DirectMm => "新国标/花键直输 Ess/Esi (mm)",
            DeviationMode::DirectUm => "新国标/花键直输 Ess/Esi (µm)",
        }
    }
}

/// 输入参数
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SpanPinInput {
    pub kind: GearKind,
    pub mn: f64,
    pub z: u32,
    pub alpha_n_deg: f64,
    pub beta_deg: f64,
    pub x: f64,
    pub ha_star: f64,
    pub c_star: f64,
    pub b: f64,

    // 测量设置
    pub custom_k: Option<u32>,
    pub custom_pin_d: Option<f64>,

    // 偏差模式
    pub dev_mode: DeviationMode,
    pub tol_grade: u8,
    pub es_code: ToothThicknessCode,
    pub ei_code: ToothToleranceCode,
    pub ei_grade: u8,
    pub direct_ess_mm: f64,
    pub direct_esi_mm: f64,
    pub direct_ess_um: f64,
    pub direct_esi_um: f64,
    /// 径向跳动公差 Fr（可自定义，None 时按 GB 10095-88 表 2 查表）
    pub custom_fr_um: Option<f64>,
    /// 公法线变动 Fw（可自定义，None 时按 GB 10095-88 表 C1 查表）
    pub custom_fw_um: Option<f64>,
    /// 公法线上下偏差是否计入 GB 10095-88 表 11 附注的径向跳动折算项 ±0.72·Fr·sin(αn)
    pub include_fr_in_wk: bool,
    /// 参考中心距 a'（从齿轮模块带入时用于记录，None 时按 1.2*d 估算）
    pub ref_center_dist: Option<f64>,

    // 实测反算（可选）
    pub measured_wk: Option<f64>,
    pub measured_m: Option<f64>,
}

impl Default for SpanPinInput {
    fn default() -> Self {
        Self {
            kind: GearKind::External,
            mn: 4.0,
            z: 24,
            alpha_n_deg: 20.0,
            beta_deg: 0.0,
            x: 0.0,
            ha_star: 1.0,
            c_star: 0.25,
            b: 50.0,
            custom_k: None,
            custom_pin_d: None,
            dev_mode: DeviationMode::ByCode,
            tol_grade: 7,
            es_code: ToothThicknessCode::F,
            ei_code: ToothToleranceCode::L,
            ei_grade: 7,
            direct_ess_mm: -0.050,
            direct_esi_mm: -0.120,
            direct_ess_um: -50.0,
            direct_esi_um: -120.0,
            custom_fr_um: None,
            custom_fw_um: None,
            include_fr_in_wk: true,
            ref_center_dist: None,
            measured_wk: None,
            measured_m: None,
        }
    }
}

/// 实测反算结果
#[derive(Debug, Clone, Serialize)]
pub struct ReverseCheck {
    pub measured: f64,
    pub delta_sn_mm: f64,
    pub in_tolerance: bool,
    pub status_text: String,
}

/// 完整计算结果
#[derive(Debug, Clone, Serialize)]
pub struct SpanPinResult {
    pub kind: GearKind,
    pub mn: f64,
    pub mt: f64,
    pub z: u32,
    pub alpha_n_deg: f64,
    pub alpha_t_deg: f64,
    pub beta_deg: f64,
    pub beta_b_deg: f64,
    pub x: f64,
    pub d: f64,
    pub db: f64,
    pub da: f64,
    pub df: f64,
    pub sn_basic: f64,

    // 齿厚偏差与 GB 10095-88 查表基准 (mm 与 µm)
    pub ess_mm: f64,
    pub esi_mm: f64,
    pub fpt_um: f64,
    pub fr_um: f64,
    pub fw_um: f64,
    pub ts_um: f64,
    pub include_fr_in_wk: bool,

    // 公法线结果 (mm)
    pub k: u32,
    pub wk_basic: f64,
    pub wk_max: f64,
    pub wk_min: f64,
    pub ews_mm: f64,
    pub ewi_mm: f64,
    pub ews_geom_mm: f64,
    pub ewi_geom_mm: f64,
    pub wk_prev: Option<f64>,
    pub wk_next: f64,
    pub wk_min_width: f64,
    pub wk_contact_d: f64,
    pub wk_contact_ok: bool,

    // 量棒距结果 (mm)
    pub pin_d_rec: f64,
    pub pin_d: f64,
    pub m_basic: f64,
    pub m_max: f64,
    pub m_min: f64,
    pub ems_mm: f64,
    pub emi_mm: f64,
    pub pin_center_d: f64,
    pub alpha_m_deg: f64,
    pub contact_d: f64,
    pub contact_ok: bool,
    pub sens_k: f64,

    // 实测反算
    pub rev_wk: Option<ReverseCheck>,
    pub rev_m: Option<ReverseCheck>,

    pub warnings: Vec<String>,
}

/// 精确计算给定法面齿厚 sn (外齿轮) 或法面齿槽宽 en (内齿轮) 对应的公法线 Wk
fn calc_wk_from_sn(mn: f64, alpha_n: f64, alpha_t: f64, z: u32, k: u32, sn_or_en: f64) -> f64 {
    let zf = z as f64;
    let kf = k as f64;
    let cos_an = alpha_n.cos();
    mn * cos_an * (PI * (kf - 1.0) + zf * inv(alpha_t)) + sn_or_en * cos_an
}

/// 精确计算给定法面齿厚 sn (外齿轮) 或法面齿槽宽 en (内齿轮) 对应的量棒距 M
fn calc_pin_span_exact(
    mn: f64,
    alpha_t: f64,
    beta: f64,
    beta_b: f64,
    z: u32,
    sn_or_en_mm: f64,
    pin_d: f64,
    is_int: bool,
) -> Result<(f64, f64, f64, f64, f64), String> {
    let cos_b = beta.cos();
    let mt = mn / cos_b;
    let zf = z as f64;
    let d = mt * zf;
    let db = d * alpha_t.cos();
    let d_eff = pin_d / beta_b.cos();
    let st = sn_or_en_mm / cos_b; // 端面齿厚 (外齿) 或端面齿槽宽 (内齿)

    let inv_am = if is_int {
        inv(alpha_t) + (st / d) - (d_eff / db)
    } else {
        inv(alpha_t) + (d_eff / db) + (st / d) - (PI / zf)
    };
    let am = inv_inv(inv_am)?;
    let dm = db / am.cos();
    let odd_cos = if z % 2 == 0 {
        1.0
    } else {
        (PI / (2.0 * zf)).cos()
    };
    let span = dm * odd_cos;
    let m_val = if is_int { span - pin_d } else { span + pin_d };
    let t_len = if is_int {
        db * am.tan() + d_eff
    } else {
        db * am.tan() - d_eff
    };
    let dc = (db * db + t_len * t_len).sqrt();
    let sens_k = odd_cos * alpha_t.cos() / (am.sin() * cos_b);
    Ok((m_val, dm, am, dc, sens_k))
}

/// 给定实测量棒距 M，精确解析反算法面齿厚 (外齿) 或法面齿槽宽 (内齿)
fn invert_pin_span_to_sn(
    mn: f64,
    alpha_t: f64,
    beta: f64,
    beta_b: f64,
    z: u32,
    measured_m: f64,
    pin_d: f64,
    is_int: bool,
) -> Option<f64> {
    let cos_b = beta.cos();
    let mt = mn / cos_b;
    let zf = z as f64;
    let d = mt * zf;
    let db = d * alpha_t.cos();
    let d_eff = pin_d / beta_b.cos();
    let odd_cos = if z % 2 == 0 {
        1.0
    } else {
        (PI / (2.0 * zf)).cos()
    };
    let dm = if is_int {
        (measured_m + pin_d) / odd_cos
    } else {
        (measured_m - pin_d) / odd_cos
    };
    if !dm.is_finite() || dm <= db {
        return None;
    }
    let am = (db / dm).clamp(-1.0, 1.0).acos();
    let st = if is_int {
        d * (inv(am) - inv(alpha_t) + d_eff / db)
    } else {
        d * (inv(am) - inv(alpha_t) - d_eff / db + PI / zf)
    };
    Some(st * cos_b)
}

fn recommend_k(z: u32, alpha_n: f64, beta: f64, x: f64) -> u32 {
    recommended_k(z, alpha_n, beta, x)
}

pub fn calculate(input: &SpanPinInput) -> Result<SpanPinResult, String> {
    if !input.mn.is_finite() || input.mn <= 0.0 || input.mn > 100.0 {
        return Err("模数 mn 必须在 (0, 100] mm 范围内".into());
    }
    if input.z < 5 || input.z > 600 {
        return Err("齿数 z 必须在 5 ~ 600 之间".into());
    }
    if !input.alpha_n_deg.is_finite() || input.alpha_n_deg <= 5.0 || input.alpha_n_deg > 50.0 {
        return Err("压力角 αn 必须在 (5°, 50°] 范围内（支持 20° 齿轮及 30°/37.5°/45° 花键）".into());
    }
    if !input.beta_deg.is_finite() || input.beta_deg < 0.0 || input.beta_deg >= 50.0 {
        return Err("螺旋角 β 必须在 [0°, 50°) 范围内".into());
    }

    let is_int = input.kind == GearKind::Internal;
    let mn = input.mn;
    let z = input.z;
    let zf = z as f64;
    let alpha_n = input.alpha_n_deg.to_radians();
    let beta = input.beta_deg.to_radians();
    let cos_b = beta.cos();
    let mt = mn / cos_b;
    let alpha_t = (alpha_n.tan() / cos_b).atan();
    let beta_b = (beta.tan() * alpha_t.cos()).atan();
    let d = mt * zf;
    let db = d * alpha_t.cos();

    let (da, df) = if is_int {
        (
            d - 2.0 * (input.ha_star - input.x) * mn,
            d + 2.0 * (input.ha_star + input.c_star + input.x) * mn,
        )
    } else {
        (
            d + 2.0 * (input.ha_star + input.x) * mn,
            d - 2.0 * (input.ha_star + input.c_star - input.x) * mn,
        )
    };

    // 基本法面齿厚 sn (外齿) 或基本法面齿槽宽 en (内齿)
    // 注：正变位 x>0 时，外齿轮齿厚增大、内齿轮/DIN 5480 内花键齿槽宽增大，均为 mn*(π/2 + 2x·tan αn)
    let sn_basic = mn * (0.5 * PI + 2.0 * input.x * alpha_n.tan());

    // 获取齿厚/槽宽上下偏差 (mm) 与 GB 10095-88 的 fpt / Fr / Fw (µm)
    let a_ref = input.ref_center_dist.filter(|&v| v > 0.0).unwrap_or(d * 1.2);
    let acc_res = gb10095::calculate_accuracy(
        mn,
        input.alpha_n_deg,
        a_ref,
        d,
        input.b.max(10.0),
        d,
        input.b.max(10.0),
        &AccuracyInput {
            standard: AccuracyStandard::Gb10095_1988,
            grade_g1: input.tol_grade.clamp(1, 12),
            grade_g2: input.ei_grade.clamp(1, 12),
            grade_g3: input.tol_grade.clamp(1, 12),
            grade_fa: input.tol_grade.clamp(1, 12),
            tooth_thickness_code: input.es_code,
            tooth_tol_code: input.ei_code,
            ..AccuracyInput::default()
        },
    );
    let fpt_um = acc_res.g1.fpt_um;
    let fr_um = input.custom_fr_um.unwrap_or(acc_res.g1.fr_um);
    let fw_um = input.custom_fw_um.unwrap_or(acc_res.g1.fw_um);

    let (raw_ess, raw_esi) = match input.dev_mode {
        DeviationMode::ByCode => {
            if is_int {
                // 内齿轮齿厚减薄(负值)等效于齿槽宽增大(正值)
                (-acc_res.g1.esi_um / 1000.0, -acc_res.g1.ess_um / 1000.0)
            } else {
                (acc_res.g1.ess_um / 1000.0, acc_res.g1.esi_um / 1000.0)
            }
        }
        DeviationMode::DirectMm => (input.direct_ess_mm, input.direct_esi_mm),
        DeviationMode::DirectUm => (input.direct_ess_um / 1000.0, input.direct_esi_um / 1000.0),
    };
    let (ess_mm, esi_mm) = if raw_ess >= raw_esi {
        (raw_ess, raw_esi)
    } else {
        (raw_esi, raw_ess)
    };
    let ts_um = (ess_mm - esi_mm) * 1000.0;

    let mut warnings = Vec::new();

    // 公法线（外齿轮为跨齿公法线，内齿轮为跨槽公法线参考）
    let k_auto = recommend_k(z, alpha_n, beta, input.x);
    let k = input.custom_k.unwrap_or(k_auto).clamp(1, z.saturating_sub(1).max(1));
    let wk_basic = calc_wk_from_sn(mn, alpha_n, alpha_t, z, k, sn_basic);
    let wk_geom_hi = calc_wk_from_sn(mn, alpha_n, alpha_t, z, k, sn_basic + ess_mm);
    let wk_geom_lo = calc_wk_from_sn(mn, alpha_n, alpha_t, z, k, sn_basic + esi_mm);
    let ews_geom_mm = wk_geom_hi - wk_basic;
    let ewi_geom_mm = wk_geom_lo - wk_basic;

    let fr_term_mm = if input.include_fr_in_wk {
        0.72 * (fr_um / 1000.0) * alpha_n.sin()
    } else {
        0.0
    };
    let ews_mm = ews_geom_mm - fr_term_mm;
    let ewi_mm = ewi_geom_mm + fr_term_mm;
    let wk_max = wk_basic + ews_mm;
    let wk_min = wk_basic + ewi_mm;
    if input.include_fr_in_wk && ews_mm < ewi_mm - 1e-9 {
        warnings.push(format!(
            "齿厚公差 Ts={ts_um:.1} µm 过小，不足以容纳径向跳动折算量 1.44·Fr·sin αn={:.1} µm，导致公法线平均长度上下偏差倒挂，请放宽齿厚公差或提高第 I 组精度等级",
            2.0 * fr_term_mm * 1000.0
        ));
    }
    let wk_prev = if k > 1 {
        Some(calc_wk_from_sn(mn, alpha_n, alpha_t, z, k - 1, sn_basic))
    } else {
        None
    };
    let wk_next = calc_wk_from_sn(
        mn,
        alpha_n,
        alpha_t,
        z,
        (k + 1).min(z.saturating_sub(1).max(1)),
        sn_basic,
    );
    let wk_min_width = wk_basic * beta_b.sin() + 5.0;
    let wk_contact_d = (db * db + (wk_basic * beta_b.cos()).powi(2)).sqrt();
    let wk_contact_ok = if is_int {
        wk_contact_d > da + 0.05 && wk_contact_d < df - 0.05
    } else {
        wk_contact_d > db + 0.05 && wk_contact_d < da - 0.05
    };
    if !wk_contact_ok {
        warnings.push(format!(
            "公法线接触切点圆 dcw={wk_contact_d:.3} mm 接近或超出有效渐开线区间，请调整跨测齿数 k（推荐 k={k_auto}）"
        ));
    }

    // 量棒距（精准两端重算）
    let pin_d_rec = if is_int {
        (1.68 * mn * 100.0).round() / 100.0
    } else {
        (1.728 * mn * 100.0).round() / 100.0
    };
    let pin_d = input.custom_pin_d.filter(|&v| v > 0.0).unwrap_or(pin_d_rec);

    let (m_basic, pin_center_d, am, contact_d, sens_k) =
        calc_pin_span_exact(mn, alpha_t, beta, beta_b, z, sn_basic, pin_d, is_int)?;
    let (m_a, _, _, _, _) =
        calc_pin_span_exact(mn, alpha_t, beta, beta_b, z, sn_basic + ess_mm, pin_d, is_int)?;
    let (m_b, _, _, _, _) =
        calc_pin_span_exact(mn, alpha_t, beta, beta_b, z, sn_basic + esi_mm, pin_d, is_int)?;
    let (m_max, m_min) = (m_a.max(m_b), m_a.min(m_b));
    let ems_mm = m_max - m_basic;
    let emi_mm = m_min - m_basic;

    let contact_ok = if is_int {
        contact_d > da + 0.05 && contact_d < df - 0.05
    } else {
        contact_d > db + 0.05 && contact_d < da - 0.05
    };
    if !contact_ok {
        warnings.push(format!(
            "量棒接触切点圆 d_c={contact_d:.3} mm 接近或超出有效渐开线区间，请更换量棒直径 d_p"
        ));
    }
    if input.beta_deg > 0.0 && input.b < wk_min_width {
        warnings.push(format!(
            "斜齿轮齿宽 b={:.1} mm < 推荐最小公法线测量齿宽 {wk_min_width:.1} mm，建议优先使用量棒距 M 测量",
            input.b
        ));
    }
    if !is_int && pin_center_d + pin_d < da {
        warnings.push("量棒外径未超出齿顶圆，卡尺可能干涉，建议适当增大 d_p".into());
    }

    // 实测反算（公法线与量棒距均采用精确解析反算）
    let rev_wk = input.measured_wk.map(|mw| {
        let delta_wk = mw - wk_basic;
        let delta_sn = delta_wk / alpha_n.cos();
        let ok = mw >= wk_min - 1e-6 && mw <= wk_max + 1e-6;
        let status_text = if ok {
            "合格（在公差带内）".into()
        } else if mw > wk_max {
            format!("偏大 +{:.4} mm（超上极限）", mw - wk_max)
        } else {
            format!("偏小 -{:.4} mm（超下极限）", wk_min - mw)
        };
        ReverseCheck {
            measured: mw,
            delta_sn_mm: delta_sn,
            in_tolerance: ok,
            status_text,
        }
    });

    let rev_m = input.measured_m.map(|mm| {
        let delta_sn = invert_pin_span_to_sn(mn, alpha_t, beta, beta_b, z, mm, pin_d, is_int)
            .map(|sn_meas| sn_meas - sn_basic)
            .unwrap_or_else(|| (mm - m_basic) / sens_k.max(1e-6));
        let ok = mm >= m_min - 1e-6 && mm <= m_max + 1e-6;
        let status_text = if ok {
            "合格（在公差带内）".into()
        } else if mm > m_max {
            format!("偏大 +{:.4} mm（超上极限）", mm - m_max)
        } else {
            format!("偏小 -{:.4} mm（超下极限）", m_min - mm)
        };
        ReverseCheck {
            measured: mm,
            delta_sn_mm: delta_sn,
            in_tolerance: ok,
            status_text,
        }
    });

    Ok(SpanPinResult {
        kind: input.kind,
        mn,
        mt,
        z,
        alpha_n_deg: input.alpha_n_deg,
        alpha_t_deg: alpha_t.to_degrees(),
        beta_deg: input.beta_deg,
        beta_b_deg: beta_b.to_degrees(),
        x: input.x,
        d,
        db,
        da,
        df,
        sn_basic,
        ess_mm,
        esi_mm,
        fpt_um,
        fr_um,
        fw_um,
        ts_um,
        include_fr_in_wk: input.include_fr_in_wk,
        k,
        wk_basic,
        wk_max,
        wk_min,
        ews_mm,
        ewi_mm,
        ews_geom_mm,
        ewi_geom_mm,
        wk_prev,
        wk_next,
        wk_min_width,
        wk_contact_d,
        wk_contact_ok,
        pin_d_rec,
        pin_d,
        m_basic,
        m_max,
        m_min,
        ems_mm,
        emi_mm,
        pin_center_d,
        alpha_m_deg: am.to_degrees(),
        contact_d,
        contact_ok,
        sens_k,
        rev_wk,
        rev_m,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_external_spur_span_and_pin_deviations() {
        let input = SpanPinInput {
            kind: GearKind::External,
            mn: 4.0,
            z: 20,
            alpha_n_deg: 20.0,
            beta_deg: 0.0,
            x: 0.0,
            dev_mode: DeviationMode::DirectMm,
            direct_ess_mm: -0.050,
            direct_esi_mm: -0.120,
            include_fr_in_wk: false,
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert_eq!(res.k, 3);
        assert!((res.wk_basic - 30.6418).abs() < 1e-3);
        assert!(res.wk_contact_ok);
        // 关闭跳动折算时，公法线偏差严格等于 Ess/Esi * cos(20°)
        let c = 20.0_f64.to_radians().cos();
        assert!((res.ews_mm - (-0.050 * c)).abs() < 1e-6);
        assert!((res.ewi_mm - (-0.120 * c)).abs() < 1e-6);
        assert!(res.m_max < res.m_basic); // 负齿厚偏差使跨棒距变小
        assert!(res.m_min < res.m_max);
        assert!(res.contact_ok);
    }

    #[test]
    fn test_gb10095_88_bycode_8jl_matches_standard() {
        // 对标案例：mn=8, z=76 (d=608), 8级 JL (GB 10095-88)
        let input = SpanPinInput {
            kind: GearKind::External,
            mn: 8.0,
            z: 76,
            alpha_n_deg: 20.0,
            beta_deg: 0.0,
            x: 0.0,
            b: 70.0,
            dev_mode: DeviationMode::ByCode,
            tol_grade: 8,
            ei_grade: 8,
            es_code: ToothThicknessCode::J,
            ei_code: ToothToleranceCode::L,
            include_fr_in_wk: true,
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert_eq!(res.k, 9);
        assert!((res.wk_basic - 209.2600).abs() < 1e-3);
        assert_eq!(res.fpt_um, 36.0);
        assert_eq!(res.fr_um, 100.0);
        assert_eq!(res.fw_um, 63.0);
        assert!((res.ess_mm - (-0.360)).abs() < 1e-6);
        assert!((res.esi_mm - (-0.576)).abs() < 1e-6);
        // Ewms = -0.360*cos(20°) - 0.72*0.100*sin(20°) = -0.36291 mm
        // Ewmi = -0.576*cos(20°) + 0.72*0.100*sin(20°) = -0.51664 mm
        assert!((res.ews_mm - (-0.3629)).abs() < 1e-3);
        assert!((res.ewi_mm - (-0.5166)).abs() < 1e-3);
        assert!(res.wk_contact_ok);
    }

    #[test]
    fn test_gb3478_spline_m10_z45_exact_span_and_pins() {
        // 核验用户截图案例：m=10, z=45, 30°, 7H/h 平齿根
        // 实际齿厚 Smax=15.556, Smin=15.369 (基本齿厚 15.7080), DRe=19.1, DRi=18.0
        let s_basic = 10.0 * PI * 0.5;
        let ext = SpanPinInput {
            kind: GearKind::External,
            mn: 10.0,
            z: 45,
            alpha_n_deg: 30.0,
            beta_deg: 0.0,
            x: 0.0,
            ha_star: 0.5,
            c_star: 0.25,
            custom_pin_d: Some(19.1),
            dev_mode: DeviationMode::DirectMm,
            direct_ess_mm: 15.556 - s_basic,
            direct_esi_mm: 15.369 - s_basic,
            include_fr_in_wk: false,
            ..Default::default()
        };
        let re = calculate(&ext).unwrap();
        assert_eq!(re.k, 8);
        assert!((re.wk_basic - 225.0000).abs() < 1e-3);
        assert!((re.wk_min - 224.7064).abs() < 1e-3);
        assert!((re.wk_max - 224.8684).abs() < 1e-3);
        assert!((re.m_min - 478.9012).abs() < 1e-3);
        assert!((re.m_max - 479.2054).abs() < 1e-3);

        let intr = SpanPinInput {
            kind: GearKind::Internal,
            mn: 10.0,
            z: 45,
            alpha_n_deg: 30.0,
            beta_deg: 0.0,
            x: 0.0,
            ha_star: 0.5,
            c_star: 0.25,
            custom_pin_d: Some(18.0),
            dev_mode: DeviationMode::DirectMm,
            direct_ess_mm: 16.047 - s_basic,
            direct_esi_mm: 15.859 - s_basic,
            include_fr_in_wk: false,
            ..Default::default()
        };
        let ri = calculate(&intr).unwrap();
        assert!((ri.m_min - 422.9310).abs() < 1e-3);
        assert!((ri.m_max - 423.2776).abs() < 1e-3);
    }

    #[test]
    fn test_internal_pin_span_and_reverse_check() {
        let input = SpanPinInput {
            kind: GearKind::Internal,
            mn: 10.0,
            z: 45,
            alpha_n_deg: 30.0,
            beta_deg: 0.0,
            x: 0.0,
            custom_pin_d: Some(19.0),
            dev_mode: DeviationMode::DirectUm,
            direct_ess_um: 0.0,
            direct_esi_um: 120.0,
            measured_m: Some(420.0),
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!(res.m_basic < res.d);
        assert!(res.m_max > res.m_min);
        assert!(res.rev_m.is_some());
    }

    #[test]
    fn test_45deg_spline_and_exact_pin_reverse_roundtrip() {
        // 45° 花键应正常计算不被拒绝
        let sp45 = SpanPinInput {
            kind: GearKind::Internal,
            mn: 1.0,
            z: 24,
            alpha_n_deg: 45.0,
            ha_star: 0.4,
            c_star: 0.2,
            dev_mode: DeviationMode::DirectUm,
            direct_ess_um: 60.0,
            direct_esi_um: 20.0,
            ..Default::default()
        };
        let r45 = calculate(&sp45).unwrap();
        assert!(r45.m_max > r45.m_min);

        // 精确解析反算：代入 m_max 反算得到的 Δsn 应精确等于 ess_mm（零线性截断误差）
        let mut check_in = sp45.clone();
        check_in.measured_m = Some(r45.m_max);
        let r_chk = calculate(&check_in).unwrap();
        let rev = r_chk.rev_m.unwrap();
        assert!(rev.in_tolerance);
        assert!((rev.delta_sn_mm - 0.060).abs() < 1e-6, "delta_sn={}", rev.delta_sn_mm);
    }
}
