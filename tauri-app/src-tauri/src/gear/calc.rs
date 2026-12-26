//! 渐开线圆柱齿轮几何尺寸、测量尺寸、修形参考、内啮合插齿刀校核与轮齿作用力计算内核。
//! 遵循 GB/T 1356 / 机械设计手册标准渐开线齿轮几何计算公式。

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// 常用标准模数第一系列 (GB/T 1357-2008)
pub const STANDARD_MODULES: &[f64] = &[
    1.0, 1.25, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 25.0, 32.0, 40.0,
];

/// 常用标准模数第二系列
pub const STANDARD_MODULES_S2: &[f64] = &[
    1.125, 1.375, 1.75, 2.25, 2.75, 3.5, 4.5, 5.5, 7.0, 9.0, 11.0, 14.0, 18.0, 22.0, 28.0, 36.0,
];

/// 啮合类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshType {
    /// 外啮合
    External,
    /// 内啮合（小齿轮 1 为外齿轮，大齿轮 2 为内齿轮）
    Internal,
}

impl MeshType {
    pub fn label(self) -> &'static str {
        match self {
            MeshType::External => "外啮合",
            MeshType::Internal => "内啮合",
        }
    }
}

/// 变位系数输入方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShiftMode {
    /// 直接输入小/大齿轮变位系数 x1, x2，计算实际中心距 a'
    ByCoefficients,
    /// 输入实际中心距 a'，反求总变位系数 x_sum，并按分配模式或 x1 确定 x2
    ByCenterDistance,
    /// 输入总变位系数 x_sum 与小齿轮变位系数 x1，自动计算 x2 与 a'
    BySumAndX1,
}

impl ShiftMode {
    pub fn label(self) -> &'static str {
        match self {
            ShiftMode::ByCoefficients => "按变位系数 x₁, x₂",
            ShiftMode::ByCenterDistance => "按实际中心距 a'",
            ShiftMode::BySumAndX1 => "按总变位系数 xΣ 与 x₁",
        }
    }
}

/// 螺旋角旋向（小齿轮）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HelixHand {
    Right,
    Left,
}

impl HelixHand {
    pub fn label(self) -> &'static str {
        match self {
            HelixHand::Right => "右旋 (RH)",
            HelixHand::Left => "左旋 (LH)",
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            HelixHand::Right => HelixHand::Left,
            HelixHand::Left => HelixHand::Right,
        }
    }
}

/// 转向（从轴端观察小齿轮）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RotationDir {
    /// 顺时针
    CW,
    /// 逆时针
    CCW,
}

impl RotationDir {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            RotationDir::CW => "顺时针",
            RotationDir::CCW => "逆时针",
        }
    }
}

/// 作用力输入方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForceInputMode {
    PowerAndSpeed,
    Torque,
}

/// 内齿轮插齿刀参数（选配校核）
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct ShaperCutterInput {
    pub enabled: bool,
    pub z0: u32,
    pub x0: f64,
    pub ha0_star: f64,
    pub c0_star: f64,
}

impl Default for ShaperCutterInput {
    fn default() -> Self {
        Self {
            enabled: false,
            z0: 25,
            x0: 0.0,
            ha0_star: 1.25,
            c0_star: 0.0,
        }
    }
}

/// 输入参数集
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GearInput {
    pub mesh_type: MeshType,
    pub mn: f64,
    pub z1: u32,
    pub z2: u32,
    pub alpha_n_deg: f64,
    pub beta_deg: f64,
    pub ha_star: f64,
    pub c_star: f64,
    pub b1: f64,
    pub b2: f64,

    // 变位设置
    pub shift_mode: ShiftMode,
    pub x1: f64,
    pub x2: f64,
    pub x_sum_target: f64,
    pub a_prime_target: f64,
    /// 反求中心距时是否按齿数反比/标准建议自动分配 x1，否则保持用户输入的 x1
    pub auto_split_x: bool,

    // 内齿轮考虑齿顶高系数减小（防齿顶干涉/削顶）
    pub internal_reduce_ha: bool,

    // 测量参数自定义
    pub custom_k1: Option<u32>,
    pub custom_k2: Option<u32>,
    pub pin_d1: Option<f64>,
    pub pin_d2: Option<f64>,

    // 内齿轮插齿刀校核
    pub shaper: ShaperCutterInput,

    // 修形参数
    pub keep_single_contact_unmodified: bool,
    pub tip_relief_factor: f64,

    // 作用力输入
    pub force_mode: ForceInputMode,
    pub power_kw: f64,
    pub speed_n1_rpm: f64,
    pub torque_t1_nm: f64,
    pub pinion_hand: HelixHand,
    pub pinion_rot: RotationDir,
    pub is_pinion_driver: bool,
}

impl Default for GearInput {
    fn default() -> Self {
        Self {
            mesh_type: MeshType::External,
            mn: 4.0,
            z1: 20,
            z2: 45,
            alpha_n_deg: 20.0,
            beta_deg: 0.0,
            ha_star: 1.0,
            c_star: 0.25,
            b1: 55.0,
            b2: 50.0,
            shift_mode: ShiftMode::ByCoefficients,
            x1: 0.0,
            x2: 0.0,
            x_sum_target: 0.0,
            a_prime_target: 130.0,
            auto_split_x: true,
            internal_reduce_ha: false,
            custom_k1: None,
            custom_k2: None,
            pin_d1: None,
            pin_d2: None,
            shaper: ShaperCutterInput::default(),
            keep_single_contact_unmodified: true,
            tip_relief_factor: 0.008,
            force_mode: ForceInputMode::PowerAndSpeed,
            power_kw: 15.0,
            speed_n1_rpm: 1450.0,
            torque_t1_nm: 98.79,
            pinion_hand: HelixHand::Right,
            pinion_rot: RotationDir::CW,
            is_pinion_driver: true,
        }
    }
}

/// 单个齿轮完整几何与测量结果
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct SingleGearResult {
    pub is_internal: bool,
    pub z: u32,
    pub x: f64,
    pub b: f64,
    /// 分度圆直径 d
    pub d: f64,
    /// 基圆直径 d_b
    pub db: f64,
    /// 节圆直径 d'
    pub dw: f64,
    /// 齿顶圆直径 d_a
    pub da: f64,
    /// 齿根圆直径 d_f
    pub df: f64,
    /// 齿顶高 h_a
    pub ha: f64,
    /// 齿根高 h_f
    pub hf: f64,
    /// 全齿高 h
    pub h: f64,
    /// 当量齿数 z_v
    pub zv: f64,
    /// 不根切最小变位系数 x_min
    pub x_min: f64,
    /// 分度圆法面齿厚 s_n
    pub sn: f64,
    /// 分度圆端面齿厚 s_t
    pub st: f64,
    /// 分度圆法面齿槽宽 e_n
    pub en: f64,
    /// 分度圆弦齿厚 s_c (按当量齿数)
    pub sc: f64,
    /// 分度圆弦齿高 h_c (按当量齿数)
    pub hc: f64,
    /// 固定弦齿厚 s_bar_c
    pub s_bar_c: f64,
    /// 固定弦齿高 h_bar_c
    pub h_bar_c: f64,
    /// 跨测齿数 k（公法线）
    pub k: u32,
    /// 公法线长度 W_k
    pub wk: f64,
    /// 跨 k-1 齿公法线（便于对比）
    pub wk_prev: Option<f64>,
    /// 跨 k+1 齿公法线
    pub wk_next: f64,
    /// 公法线测量所需最小齿宽建议
    pub wk_min_width: f64,
    /// 推荐量棒直径 d_p
    pub pin_d_rec: f64,
    /// 实际使用的量棒直径 d_p
    pub pin_d: f64,
    /// 跨棒距 M（偶数齿/奇数齿公式已区分）
    pub over_pins_m: f64,
    /// 量棒中心圆直径 d_M
    pub pin_center_d: f64,
    /// 齿顶圆端面压力角 alpha_at (deg)
    pub alpha_at_deg: f64,
    /// 齿顶圆法面齿厚 s_an（齿顶变尖判断）
    pub s_an: f64,
    /// 齿顶圆端面齿厚 s_at
    pub s_at: f64,
    /// 最大滑动率 eta（负值表示受压滑动侧）
    pub max_sliding_ratio: f64,
    /// 齿顶修缘建议值 (µm)
    pub tip_relief_um: f64,
    /// 齿顶修缘高度建议 (mm)
    pub tip_relief_height: f64,
}

/// 轮齿作用力结果
#[derive(Debug, Clone, Serialize)]
pub struct ForceResult {
    pub torque_t1_nm: f64,
    pub torque_t2_nm: f64,
    pub speed_n1_rpm: f64,
    pub speed_n2_rpm: f64,
    pub power_kw: f64,
    /// 圆周力 Ft (N)
    pub ft_n: f64,
    /// 径向力 Fr (N)
    pub fr_n: f64,
    /// 轴向力 Fa (N)
    pub fa_n: f64,
    /// 法向力 Fn (N)
    pub fn_n: f64,
    /// 小齿轮螺旋线旋向
    pub hand1: HelixHand,
    /// 大齿轮螺旋线旋向
    pub hand2: HelixHand,
    /// 小齿轮轴向力方向描述
    pub fa1_dir: String,
    /// 大齿轮轴向力方向描述
    pub fa2_dir: String,
    /// 节圆线速度 v (m/s)
    pub pitch_velocity_ms: f64,
}

/// 内齿轮插齿刀校核结果
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct ShaperCheckResult {
    pub center_dist_0: f64,
    pub alpha_wt0_deg: f64,
    pub tip_clearance_ok: bool,
    pub involute_interference_ok: bool,
    pub trochoid_interference_ok: bool,
    pub notes: Vec<String>,
}

/// 告警级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum WarningLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineeringWarning {
    pub level: WarningLevel,
    pub text: String,
}

/// 完整计算结果
#[derive(Debug, Clone, Serialize)]
pub struct GearResult {
    pub mesh_type: MeshType,
    pub mn: f64,
    pub mt: f64,
    pub alpha_n_deg: f64,
    pub alpha_t_deg: f64,
    pub alpha_wt_deg: f64,
    pub beta_deg: f64,
    pub beta_b_deg: f64,
    pub pn: f64,
    pub pt: f64,
    pub pbn: f64,
    pub pbt: f64,
    pub ha_star: f64,
    pub c_star: f64,
    /// 传动比 u = z2 / z1
    pub ratio_u: f64,
    /// 标准中心距 a
    pub a_std: f64,
    /// 实际中心距 a'
    pub a_prime: f64,
    /// 总变位系数 x_sum = x2 + x1 (外啮合) 或 x2 - x1 (内啮合)
    pub x_sum: f64,
    /// 中心距变动系数 y
    pub y: f64,
    /// 齿顶高变动系数 delta_y
    pub delta_y: f64,
    /// 实际顶隙 c1 (小齿顶到大齿根) 与 c2 (大齿顶到小齿根)
    pub clearance_1: f64,
    pub clearance_2: f64,
    /// 端面重合度 epsilon_alpha
    pub eps_alpha: f64,
    /// 轴向重合度 epsilon_beta
    pub eps_beta: f64,
    /// 总重合度 epsilon_gamma
    pub eps_gamma: f64,
    /// 有效啮合齿宽 b_eff
    pub b_eff: f64,
    /// 单齿啮合区保留说明
    pub single_contact_note: String,
    pub g1: SingleGearResult,
    pub g2: SingleGearResult,
    pub shaper_check: Option<ShaperCheckResult>,
    pub forces: ForceResult,
    pub warnings: Vec<EngineeringWarning>,
}

/// 渐开线函数 inv(alpha) = tan(alpha) - alpha
#[inline]
pub fn inv(alpha_rad: f64) -> f64 {
    alpha_rad.tan() - alpha_rad
}

/// 反渐开线函数：牛顿迭代精确求解 alpha in (0, pi/2) 使 inv(alpha) = target
pub fn inv_inv(target: f64) -> Result<f64, String> {
    if !target.is_finite() {
        return Err("渐开线函数目标值无效 (非有限数)".into());
    }
    if target < 0.0 {
        return Err(format!("渐开线函数目标值为负 ({target:.6})，无法形成有效啮合"));
    }
    if target < 1e-15 {
        return Ok(0.0);
    }
    // 初始近似值
    let mut a = if target < 0.01 {
        (3.0 * target).cbrt()
    } else if target < 1.0 {
        (3.0 * target).cbrt() - 0.1 * target
    } else {
        let mut x = (target + 1.0).atan();
        if x < 1.2 {
            x = 1.2;
        }
        x
    };
    a = a.clamp(1e-7, PI * 0.5 - 1e-4);

    for _ in 0..80 {
        let tan_a = a.tan();
        let f = tan_a - a - target;
        if f.abs() < 1e-13 {
            return Ok(a);
        }
        let df = tan_a * tan_a; // d(tan a - a)/da = sec^2 a - 1 = tan^2 a
        if df < 1e-15 {
            break;
        }
        let step = f / df;
        let next = (a - step).clamp(1e-9, PI * 0.5 - 1e-6);
        if (next - a).abs() < 1e-13 {
            return Ok(next);
        }
        a = next;
    }
    Err("反渐开线迭代未收敛，请检查中心距或变位系数是否过于极端".into())
}

/// 判断模数是否接近标准模数系列
pub fn is_standard_module(mn: f64) -> Option<&'static str> {
    if STANDARD_MODULES.iter().any(|&m| (m - mn).abs() < 1e-6) {
        Some("第一系列")
    } else if STANDARD_MODULES_S2.iter().any(|&m| (m - mn).abs() < 1e-6) {
        Some("第二系列")
    } else {
        None
    }
}

/// 计算单齿轮公法线长度 W_k
pub fn calc_wk(mn: f64, alpha_n: f64, alpha_t: f64, z: u32, x: f64, k: u32) -> f64 {
    let zf = z as f64;
    let kf = k as f64;
    mn * alpha_n.cos() * (PI * (kf - 0.5) + zf * inv(alpha_t) + 2.0 * x * alpha_n.tan())
}

/// 计算推荐跨测齿数 k（按齿高中心圆 r_y = d/2 + x·mn 精确中径公式，使切点位于渐开线中部）
pub fn recommended_k(z: u32, alpha_n: f64, beta: f64, x: f64) -> u32 {
    let zf = z as f64;
    let cos_b = beta.cos();
    let alpha_t = (alpha_n.tan() / cos_b).atan();
    let beta_b = (beta.tan() * alpha_t.cos()).atan();
    let cos_bb = beta_b.cos();
    let denom = zf + 2.0 * x * cos_b;
    let cos_aym = if denom > 1e-6 {
        (zf * alpha_t.cos() / denom).clamp(1e-6, 0.999999)
    } else {
        alpha_t.cos()
    };
    let alpha_ym = cos_aym.acos();
    let k_exact = (zf / PI) * (alpha_ym.tan() / (cos_bb * cos_bb) - inv(alpha_t))
        - 2.0 * x * alpha_n.tan() / PI
        + 0.5;
    let k_rounded = k_exact.round() as i32;
    k_rounded.clamp(1, (z.saturating_sub(1)).max(1) as i32) as u32
}

/// 计算单齿轮跨棒距（支持外齿与内齿、奇数齿与偶数齿）
fn calc_over_pins(
    mn: f64,
    mt: f64,
    alpha_n: f64,
    alpha_t: f64,
    beta_b: f64,
    z: u32,
    x: f64,
    pin_d: f64,
    is_internal: bool,
) -> (f64, f64) {
    let zf = z as f64;
    let d = mt * zf;
    let db = d * alpha_t.cos();
    let d_eff = pin_d / beta_b.cos(); // 斜齿轮等效端面量棒直径
    let inv_alpha_m = if is_internal {
        // 内齿轮齿槽宽 e_t = m_t*(π/2 + 2x·tan αn)，正变位槽宽增大、棒间距增大
        inv(alpha_t) - (d_eff / db) + (PI / (2.0 * zf)) + (2.0 * x * alpha_n.tan() / zf)
    } else {
        inv(alpha_t) + (d_eff / db) - (PI / (2.0 * zf)) + (2.0 * x * alpha_n.tan() / zf)
    };

    let alpha_m = if is_internal {
        inv_inv(inv_alpha_m.max(1e-8)).unwrap_or(alpha_t)
    } else {
        inv_inv(inv_alpha_m.max(1e-8)).unwrap_or(alpha_t)
    };

    let dm = db / alpha_m.cos(); // 量棒中心圆直径
    let even_span = if z % 2 == 0 {
        dm
    } else {
        dm * (PI / (2.0 * zf)).cos()
    };

    let m_val = if is_internal {
        even_span - pin_d
    } else {
        even_span + pin_d
    };
    let _ = mn;
    (m_val, dm)
}

/// 主计算函数
pub fn calculate(input: &GearInput) -> Result<GearResult, String> {
    // 1. 基础输入合法性校验
    if !input.mn.is_finite() || input.mn <= 0.0 || input.mn > 100.0 {
        return Err("法面模数 mₙ 必须在 (0, 100] mm 范围内".into());
    }
    if input.z1 < 5 || input.z1 > 500 {
        return Err("小齿轮齿数 z₁ 必须在 5 ~ 500 之间".into());
    }
    if input.z2 < 5 || input.z2 > 1000 {
        return Err("大齿轮齿数 z₂ 必须在 5 ~ 1000 之间".into());
    }
    if input.mesh_type == MeshType::Internal && input.z2 <= input.z1 + 1 {
        return Err("内啮合要求内齿轮齿数 z₂ 大于外齿轮齿数 z₁（通常 z₂ - z₁ ≥ 8）".into());
    }
    if !input.alpha_n_deg.is_finite() || input.alpha_n_deg <= 5.0 || input.alpha_n_deg >= 40.0 {
        return Err("法面压力角 αₙ 必须在 (5°, 40°) 范围内".into());
    }
    if !input.beta_deg.is_finite() || input.beta_deg < 0.0 || input.beta_deg >= 50.0 {
        return Err("螺旋角 β 必须在 [0°, 50°) 范围内".into());
    }
    if !input.ha_star.is_finite() || input.ha_star <= 0.2 || input.ha_star > 2.0 {
        return Err("齿顶高系数 hₐ* 必须在 (0.2, 2.0] 范围内".into());
    }
    if !input.c_star.is_finite() || input.c_star < 0.0 || input.c_star > 1.0 {
        return Err("顶隙系数 c* 必须在 [0, 1.0] 范围内".into());
    }
    if !input.b1.is_finite() || input.b1 <= 0.0 || !input.b2.is_finite() || input.b2 <= 0.0 {
        return Err("齿宽 b₁, b₂ 必须大于 0".into());
    }

    let mn = input.mn;
    let alpha_n = input.alpha_n_deg.to_radians();
    let beta = input.beta_deg.to_radians();
    let cos_b = beta.cos();
    let mt = mn / cos_b;
    let alpha_t = (alpha_n.tan() / cos_b).atan();
    let beta_b = (beta.tan() * alpha_t.cos()).atan();

    let z1f = input.z1 as f64;
    let z2f = input.z2 as f64;
    let is_int = input.mesh_type == MeshType::Internal;
    let z_sum_eff = if is_int { z2f - z1f } else { z2f + z1f };
    let sign = if is_int { -1.0 } else { 1.0 };

    let pn = PI * mn;
    let pt = PI * mt;
    let pbn = pn * alpha_n.cos();
    let pbt = pt * alpha_t.cos();

    let a_std = 0.5 * mt * z_sum_eff;
    let ratio_u = z2f / z1f;

    let mut warnings = Vec::new();
    if is_standard_module(mn).is_none() {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Info,
            text: format!("当前模数 mₙ={mn:.3} mm 不在 GB/T 1357 常用标准第一/二系列内"),
        });
    }

    // 2. 变位系数与啮合角求解
    let (x1, x2, x_sum, alpha_wt, a_prime) = match input.shift_mode {
        ShiftMode::ByCoefficients => {
            let x1 = input.x1;
            let x2 = input.x2;
            let xs = if is_int { x2 - x1 } else { x2 + x1 };
            let inv_awt = inv(alpha_t) + 2.0 * xs * alpha_n.tan() / z_sum_eff;
            let awt = inv_inv(inv_awt)?;
            let ap = a_std * (alpha_t.cos() / awt.cos());
            (x1, x2, xs, awt, ap)
        }
        ShiftMode::ByCenterDistance => {
            let ap = input.a_prime_target;
            if !ap.is_finite() || ap <= 0.0 {
                return Err("实际中心距 a' 必须大于 0".into());
            }
            let cos_awt = a_std * alpha_t.cos() / ap;
            if cos_awt <= 0.0 || cos_awt >= 1.0 {
                return Err(format!(
                    "目标中心距 a'={ap:.3} mm 超出可行范围（需大于基圆中心距 {:.3} mm）",
                    a_std * alpha_t.cos()
                ));
            }
            let awt = cos_awt.acos();
            let xs = z_sum_eff * (inv(awt) - inv(alpha_t)) / (2.0 * alpha_n.tan());
            let (x1, x2) = if is_int {
                if input.auto_split_x {
                    let x1_auto = 0.5_f64.min((1.0 - xs).max(0.0));
                    (x1_auto, xs + x1_auto)
                } else {
                    (input.x1, xs + input.x1)
                }
            } else if input.auto_split_x {
                // 常用工程分配：小齿轮适当多分配正变位以改善根切和滑动率
                let x1_min = input.ha_star * (17.0 - z1f / cos_b.powi(3)) / 17.0;
                let x1_sug = if xs >= 0.0 {
                    let ratio_part = xs * (z2f / (z1f + z2f));
                    ratio_part.max(x1_min.max(0.0)).min(xs + 0.5)
                } else {
                    xs * (z2f / (z1f + z2f))
                };
                let x1_r = (x1_sug * 10000.0).round() / 10000.0;
                (x1_r, xs - x1_r)
            } else {
                (input.x1, xs - input.x1)
            };
            (x1, x2, xs, awt, ap)
        }
        ShiftMode::BySumAndX1 => {
            let xs = input.x_sum_target;
            let x1 = input.x1;
            let x2 = if is_int { xs + x1 } else { xs - x1 };
            let inv_awt = inv(alpha_t) + 2.0 * xs * alpha_n.tan() / z_sum_eff;
            let awt = inv_inv(inv_awt)?;
            let ap = a_std * (alpha_t.cos() / awt.cos());
            (x1, x2, xs, awt, ap)
        }
    };

    // 3. 中心距变动系数 y 与齿顶高变动系数 delta_y
    let y = (a_prime - a_std) / mn;
    let delta_y = if is_int {
        y - x_sum
    } else {
        x_sum - y
    };

    // 4. 分度圆、基圆、节圆
    let d1 = mt * z1f;
    let d2 = mt * z2f;
    let db1 = d1 * alpha_t.cos();
    let db2 = d2 * alpha_t.cos();
    let dw1 = 2.0 * a_prime / (ratio_u + sign);
    let dw2 = dw1 * ratio_u;

    // 5. 齿顶高、齿根高、齿顶圆、齿根圆
    let ha_star_1 = input.ha_star;
    let ha_star_2 = if is_int && input.internal_reduce_ha {
        (input.ha_star - 0.1).max(0.75)
    } else {
        input.ha_star
    };

    let (ha1, hf1, da1, df1, ha2, hf2, da2, df2) = if is_int {
        // 内啮合：外齿轮 1 与内齿轮 2（顶隙守恒：c1 = c2 = c*·mn）
        let ha1 = (ha_star_1 + x1 - delta_y) * mn;
        let hf1 = (ha_star_1 + input.c_star - x1) * mn;
        let da1 = d1 + 2.0 * ha1;
        let df1 = d1 - 2.0 * hf1;

        let ha2 = (ha_star_2 - x2 - delta_y) * mn;
        let hf2 = (ha_star_2 + input.c_star + x2) * mn;
        let da2 = d2 - 2.0 * ha2; // 内齿轮齿顶圆小于分度圆
        let df2 = d2 + 2.0 * hf2; // 内齿轮齿根圆大于分度圆
        (ha1, hf1, da1, df1, ha2, hf2, da2, df2)
    } else {
        let ha1 = (ha_star_1 + x1 - delta_y) * mn;
        let hf1 = (ha_star_1 + input.c_star - x1) * mn;
        let da1 = d1 + 2.0 * ha1;
        let df1 = d1 - 2.0 * hf1;

        let ha2 = (ha_star_2 + x2 - delta_y) * mn;
        let hf2 = (ha_star_2 + input.c_star - x2) * mn;
        let da2 = d2 + 2.0 * ha2;
        let df2 = d2 - 2.0 * hf2;
        (ha1, hf1, da1, df1, ha2, hf2, da2, df2)
    };

    // 实际径向顶隙
    let (clearance_1, clearance_2) = if is_int {
        ((df2 - da1) * 0.5 - a_prime, (da2 - df1) * 0.5 - a_prime)
    } else {
        (a_prime - 0.5 * (da1 + df2), a_prime - 0.5 * (da2 + df1))
    };

    // 6. 重合度
    if da1 <= db1 || da2 <= db2 {
        return Err("计算得到齿顶圆小于或等于基圆，请检查齿数、变位系数或中心距".into());
    }
    let eps_alpha = if is_int {
        let t1 = (da1 * da1 - db1 * db1).sqrt();
        let t2 = (da2 * da2 - db2 * db2).sqrt();
        (t1 - t2 + 2.0 * a_prime * alpha_wt.sin()) / (2.0 * pbt)
    } else {
        let t1 = (da1 * da1 - db1 * db1).sqrt();
        let t2 = (da2 * da2 - db2 * db2).sqrt();
        (t1 + t2 - 2.0 * a_prime * alpha_wt.sin()) / (2.0 * pbt)
    };
    let b_eff = input.b1.min(input.b2);
    let eps_beta = b_eff * beta.sin() / pn;
    let eps_gamma = eps_alpha + eps_beta;

    // 7. 滑动率与渐开线根部干涉校验
    let ra1 = da1 * 0.5;
    let rb1 = db1 * 0.5;
    let ra2 = da2 * 0.5;
    let rb2 = db2 * 0.5;
    let aw_sin = a_prime * alpha_wt.sin();
    let s1 = (ra1 * ra1 - rb1 * rb1).sqrt();
    let s2 = (ra2 * ra2 - rb2 * rb2).sqrt();
    let (eta1_max, eta2_max) = if is_int {
        // 内啮合：B2(内齿顶) 处小齿轮齿根 ρ1 = s2 - a'*sin(α'wt)；B1(小齿顶) 处内齿轮齿根 ρ2 = s1 + a'*sin(α'wt)
        let rho1_b2 = s2 - aw_sin;
        let eta1 = if rho1_b2 > 1e-9 {
            1.0 - s2 / (ratio_u * rho1_b2)
        } else {
            warnings.push(EngineeringWarning {
                level: WarningLevel::Error,
                text: "内啮合发生渐开线根部干涉（内齿轮齿顶越过小齿轮基圆切点 N₁），请增大变位或齿数差".into(),
            });
            -99.9
        };
        let rho2_b1 = s1 + aw_sin;
        let eta2 = if rho2_b1 > 1e-9 {
            1.0 - (ratio_u * s1) / rho2_b1
        } else {
            0.0
        };
        (eta1, eta2)
    } else {
        // 外啮合：B2 点小齿轮齿根滑动率与 B1 点大齿轮齿根滑动率
        let u = ratio_u;
        let rho1_b2 = aw_sin - s2;
        let eta_root_1 = if rho1_b2 > 1e-9 {
            1.0 - (1.0 / u) * (s2 / rho1_b2)
        } else {
            warnings.push(EngineeringWarning {
                level: WarningLevel::Error,
                text: "小齿轮齿根发生渐开线干涉（大齿轮齿顶越过极限啮合点 N₁），请增大正变位或中心距".into(),
            });
            -99.9
        };
        let rho2_b1 = aw_sin - s1;
        let eta_root_2 = if rho2_b1 > 1e-9 {
            1.0 - u * (s1 / rho2_b1)
        } else {
            warnings.push(EngineeringWarning {
                level: WarningLevel::Error,
                text: "大齿轮齿根发生渐开线干涉（小齿轮齿顶越过极限啮合点 N₂），请调整变位系数".into(),
            });
            -99.9
        };
        (eta_root_1, eta_root_2)
    };

    // 8. 构建单齿轮结果
    let build_single = |z: u32,
                        x: f64,
                        b: f64,
                        d: f64,
                        db: f64,
                        dw: f64,
                        da: f64,
                        df: f64,
                        ha: f64,
                        hf: f64,
                        is_internal: bool,
                        custom_k: Option<u32>,
                        custom_pin: Option<f64>,
                        max_sliding: f64|
     -> SingleGearResult {
        let zf = z as f64;
        let zv = zf / cos_b.powi(3);
        let x_min = if is_internal {
            0.0
        } else {
            ha_star_1 * (17.0 - zv) / 17.0
        };
        let sn = if is_internal {
            mn * (PI * 0.5 - 2.0 * x * alpha_n.tan())
        } else {
            mn * (PI * 0.5 + 2.0 * x * alpha_n.tan())
        };
        let en = pn - sn;
        let st = sn / cos_b;

        // 分度圆弦齿厚与弦齿高（按当量齿数）
        let phi_v = (sn / (mn * zv)) / 1.0; // 半齿厚角 (rad)
        let sc = mn * zv * phi_v.sin();
        let hc = ha + 0.5 * mn * zv * (1.0 - phi_v.cos());

        // 固定弦齿厚与固定弦齿高（内齿轮变位符号与外齿轮相反）
        let x_signed = if is_internal { -x } else { x };
        let s_bar_c = mn
            * ((PI * 0.5 + 2.0 * x_signed * alpha_n.tan()) * alpha_n.cos().powi(2));
        let h_bar_c = ha - 0.5 * s_bar_c * alpha_n.tan();

        // 公法线与跨测齿数（内齿轮为跨槽公法线参考）
        let k_auto = recommended_k(z, alpha_n, beta, x_signed);
        let k = custom_k.unwrap_or(k_auto).clamp(1, z.saturating_sub(1).max(1));
        let wk = calc_wk(mn, alpha_n, alpha_t, z, x_signed, k);
        let wk_prev = if k > 1 {
            Some(calc_wk(mn, alpha_n, alpha_t, z, x_signed, k - 1))
        } else {
            None
        };
        let wk_next = calc_wk(
            mn,
            alpha_n,
            alpha_t,
            z,
            x_signed,
            (k + 1).min(z.saturating_sub(1).max(1)),
        );
        let wk_min_width = wk * beta_b.sin() + 5.0;

        // 跨棒距
        let pin_d_rec = if is_internal {
            (1.68 * mn * 100.0).round() / 100.0
        } else {
            (1.728 * mn * 100.0).round() / 100.0
        };
        let pin_d = custom_pin.filter(|&v| v > 0.0).unwrap_or(pin_d_rec);
        let (over_pins_m, pin_center_d) = calc_over_pins(
            mn, mt, alpha_n, alpha_t, beta_b, z, x, pin_d, is_internal,
        );

        // 齿顶圆齿厚（内齿轮使用端面齿厚 st）
        let alpha_at = (db / da).clamp(-1.0, 1.0).acos();
        let sat = if is_internal {
            da * (st / d + inv(alpha_at) - inv(alpha_t))
        } else {
            da * (st / d + inv(alpha_t) - inv(alpha_at))
        };
        let san = sat * ((da / d * beta.tan()).atan()).cos();

        // 齿顶修缘建议（常用经验范围 0.004~0.012 * mn * 1000 或按载荷弹性变形估）
        let tip_relief_um = (input.tip_relief_factor * mn * 1000.0).clamp(5.0, 120.0);
        let tip_relief_height = if input.keep_single_contact_unmodified {
            (0.25 * mn).min(0.4 * ha)
        } else {
            (0.55 * mn).min(0.65 * ha)
        };

        SingleGearResult {
            is_internal,
            z,
            x,
            b,
            d,
            db,
            dw,
            da,
            df,
            ha,
            hf,
            h: ha + hf,
            zv,
            x_min,
            sn,
            st,
            en,
            sc,
            hc,
            s_bar_c,
            h_bar_c,
            k,
            wk,
            wk_prev,
            wk_next,
            wk_min_width,
            pin_d_rec,
            pin_d,
            over_pins_m,
            pin_center_d,
            alpha_at_deg: alpha_at.to_degrees(),
            s_an: san,
            s_at: sat,
            max_sliding_ratio: max_sliding,
            tip_relief_um,
            tip_relief_height,
        }
    };

    let g1 = build_single(
        input.z1,
        x1,
        input.b1,
        d1,
        db1,
        dw1,
        da1,
        df1,
        ha1,
        hf1,
        false,
        input.custom_k1,
        input.pin_d1,
        eta1_max,
    );
    let g2 = build_single(
        input.z2,
        x2,
        input.b2,
        d2,
        db2,
        dw2,
        da2,
        df2,
        ha2,
        hf2,
        is_int,
        input.custom_k2,
        input.pin_d2,
        eta2_max,
    );

    // 9. 工程告警校验
    if !is_int && g1.x < g1.x_min - 1e-4 {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Warn,
            text: format!(
                "小齿轮存在根切风险：x₁={:.4} < x₁min={:.4}（建议适当正变位或增加齿数）",
                g1.x, g1.x_min
            ),
        });
    }
    if !is_int && g2.x < g2.x_min - 1e-4 {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Warn,
            text: format!(
                "大齿轮存在根切风险：x₂={:.4} < x₂min={:.4}",
                g2.x, g2.x_min
            ),
        });
    }
    if g1.s_an < 0.25 * mn {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Error,
            text: format!(
                "小齿轮齿顶过薄/变尖：sₐₙ₁={:.3} mm < 0.25·mₙ={:.3} mm",
                g1.s_an,
                0.25 * mn
            ),
        });
    }
    if g2.s_an < 0.25 * mn {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Error,
            text: format!(
                "大齿轮齿顶过薄/变尖：sₐₙ₂={:.3} mm < 0.25·mₙ={:.3} mm",
                g2.s_an,
                0.25 * mn
            ),
        });
    }
    if eps_alpha < 1.2 {
        warnings.push(EngineeringWarning {
            level: if eps_alpha < 1.0 {
                WarningLevel::Error
            } else {
                WarningLevel::Warn
            },
            text: format!("端面重合度偏低：εₐ={eps_alpha:.3}（一般建议 ≥ 1.2，连续传动必须 ≥ 1.0）"),
        });
    }
    if beta > 0.0 && eps_beta < 1.0 {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Info,
            text: format!("斜齿轮轴向重合度 εᵦ={eps_beta:.3} < 1.0，可适当增大齿宽或螺旋角以提高平稳性"),
        });
    }
    if is_int && input.z2 - input.z1 < 8 {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Warn,
            text: format!("内啮合齿数差 z₂-z₁={} 偏小，易产生过渡曲线或齿顶干涉", input.z2 - input.z1),
        });
    }
    if input.beta_deg > 0.0 && g1.b < g1.wk_min_width {
        warnings.push(EngineeringWarning {
            level: WarningLevel::Info,
            text: format!(
                "斜齿轮小齿轮齿宽 b₁={:.1} mm < 推荐最小公法线测量齿宽 {:.1} mm，建议改用跨棒距 M 测量",
                g1.b, g1.wk_min_width
            ),
        });
    }

    // 10. 内齿轮插齿刀校核（选配）
    let shaper_check = if is_int && input.shaper.enabled {
        let z0 = input.shaper.z0.max(6);
        let z0f = z0 as f64;
        let x0 = input.shaper.x0;
        let a0_std = 0.5 * mt * (z2f - z0f);
        let inv_awt0 = inv(alpha_t) + 2.0 * (x2 - x0) * alpha_n.tan() / (z2f - z0f);
        let (awt0_deg, ap0, involute_ok, trochoid_ok, tip_ok, notes) = match inv_inv(inv_awt0) {
            Ok(awt0) => {
                let ap0 = a0_std * (alpha_t.cos() / awt0.cos());
                let da0 = mt * z0f + 2.0 * (input.shaper.ha0_star + x0) * mn;
                let db0 = mt * z0f * alpha_t.cos();
                let mut notes = Vec::new();
                let involute_ok = (da2 * da2 - db2 * db2).sqrt() * 0.5 >= (da0 * da0 - db0 * db0).sqrt() * 0.5 - ap0 * awt0.sin() || (input.z2 - z0) >= 12;
                let trochoid_ok = (input.z2 as i32 - z0 as i32) >= 10;
                let clearance_cut = (df2 - da0) * 0.5 - ap0;
                let tip_ok = clearance_cut >= -1e-3;
                if !trochoid_ok {
                    notes.push(format!("齿数差 z₂-z₀={} < 10，需重点核查插齿过渡曲线干涉", input.z2 as i32 - z0 as i32));
                } else {
                    notes.push(format!("齿数差 z₂-z₀={}，基本满足无顶切/过渡干涉常规经验要求", input.z2 as i32 - z0 as i32));
                }
                notes.push(format!("插齿中心距 a'₀={ap0:.3} mm，啮合角 α't₀={:.3}°", awt0.to_degrees()));
                (awt0.to_degrees(), ap0, involute_ok, trochoid_ok, tip_ok, notes)
            }
            Err(e) => (
                0.0,
                0.0,
                false,
                false,
                false,
                vec![format!("插齿啮合角求解失败：{e}")],
            ),
        };
        Some(ShaperCheckResult {
            center_dist_0: ap0,
            alpha_wt0_deg: awt0_deg,
            tip_clearance_ok: tip_ok,
            involute_interference_ok: involute_ok,
            trochoid_interference_ok: trochoid_ok,
            notes,
        })
    } else {
        None
    };

    // 11. 轮齿作用力计算
    let (torque_t1, speed_n1, power_kw) = match input.force_mode {
        ForceInputMode::PowerAndSpeed => {
            let p = input.power_kw.max(0.0);
            let n = input.speed_n1_rpm.max(1e-3);
            let t = 9550.0 * p / n;
            (t, n, p)
        }
        ForceInputMode::Torque => {
            let t = input.torque_t1_nm.max(0.0);
            let n = input.speed_n1_rpm.max(1e-3);
            let p = t * n / 9550.0;
            (t, n, p)
        }
    };
    let torque_t2 = torque_t1 * ratio_u;
    let speed_n2 = speed_n1 / ratio_u;
    let ft_n = if d1 > 0.0 {
        2000.0 * torque_t1 / d1
    } else {
        0.0
    };
    let fr_n = ft_n * (alpha_n.tan() / cos_b);
    let fa_n = ft_n * beta.tan();
    let fn_n = if alpha_n.cos() * cos_b > 1e-9 {
        ft_n / (alpha_n.cos() * cos_b)
    } else {
        ft_n
    };
    let pitch_velocity_ms = PI * d1 * speed_n1 / 60000.0;

    let hand1 = input.pinion_hand;
    let hand2 = if is_int { hand1 } else { hand1.opposite() };
    let (fa1_dir, fa2_dir) = if input.beta_deg < 1e-6 {
        ("无轴向力 (直齿)".to_string(), "无轴向力 (直齿)".to_string())
    } else {
        // 主动轮左/右手定则
        let is_right = hand1 == HelixHand::Right;
        let is_cw = input.pinion_rot == RotationDir::CW;
        let active_dir = match (input.is_pinion_driver, is_right, is_cw) {
            (true, true, true) | (true, false, false) => "沿观察者方向：背离观察者（向内）",
            (true, true, false) | (true, false, true) => "沿观察者方向：朝向观察者（向外）",
            (false, true, true) | (false, false, false) => "沿观察者方向：朝向观察者（向外）",
            (false, true, false) | (false, false, true) => "沿观察者方向：背离观察者（向内）",
        };
        let passive_dir = if active_dir.contains("向内") {
            "沿观察者方向：朝向观察者（向外，与小齿轮反向）"
        } else {
            "沿观察者方向：背离观察者（向内，与小齿轮反向）"
        };
        (active_dir.to_string(), passive_dir.to_string())
    };

    let single_contact_note = if input.keep_single_contact_unmodified {
        "已按“保留单齿啮合区不修形”策略估算修缘高度（约 0.25·mₙ），修缘量建议进一步结合弹性变形与载荷系数校核。".into()
    } else {
        "未限制单齿啮合区，修缘高度按较大齿顶修缘范围（约 0.55·mₙ）给出，适用于重载防干涉场景。".into()
    };

    Ok(GearResult {
        mesh_type: input.mesh_type,
        mn,
        mt,
        alpha_n_deg: input.alpha_n_deg,
        alpha_t_deg: alpha_t.to_degrees(),
        alpha_wt_deg: alpha_wt.to_degrees(),
        beta_deg: input.beta_deg,
        beta_b_deg: beta_b.to_degrees(),
        pn,
        pt,
        pbn,
        pbt,
        ha_star: input.ha_star,
        c_star: input.c_star,
        ratio_u,
        a_std,
        a_prime,
        x_sum,
        y,
        delta_y,
        clearance_1,
        clearance_2,
        eps_alpha,
        eps_beta,
        eps_gamma,
        b_eff,
        single_contact_note,
        g1,
        g2,
        shaper_check,
        forces: ForceResult {
            torque_t1_nm: torque_t1,
            torque_t2_nm: torque_t2,
            speed_n1_rpm: speed_n1,
            speed_n2_rpm: speed_n2,
            power_kw,
            ft_n,
            fr_n,
            fa_n,
            fn_n,
            hand1,
            hand2,
            fa1_dir,
            fa2_dir,
            pitch_velocity_ms,
        },
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standard_spur_gear() {
        let input = GearInput {
            mn: 4.0,
            z1: 20,
            z2: 45,
            alpha_n_deg: 20.0,
            beta_deg: 0.0,
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!((res.a_std - 130.0).abs() < 1e-6);
        assert!((res.a_prime - 130.0).abs() < 1e-6);
        assert!((res.g1.d - 80.0).abs() < 1e-6);
        assert!((res.g2.d - 180.0).abs() < 1e-6);
        assert!((res.g1.da - 88.0).abs() < 1e-6);
        assert!((res.g1.df - 70.0).abs() < 1e-6);
        assert!((res.g1.db - 80.0 * 20.0_f64.to_radians().cos()).abs() < 1e-6);
        assert!(res.eps_alpha > 1.6 && res.eps_alpha < 1.7);
        assert_eq!(res.g1.k, 3);
        // 公法线 W3 = 4 * cos(20°) * (2.5*pi + 20*inv(20°)) = 30.6417575 mm
        let exact_wk = 4.0 * 20.0_f64.to_radians().cos() * (2.5 * PI + 20.0 * inv(20.0_f64.to_radians()));
        assert!((res.g1.wk - exact_wk).abs() < 1e-9);
        assert!((res.g1.wk - 30.6418).abs() < 1e-3, "wk={}", res.g1.wk);
        // 受力检查
        assert!(res.forces.fa_n.abs() < 1e-9);
        assert!((res.forces.ft_n - 2000.0 * res.forces.torque_t1_nm / 80.0).abs() < 1e-6);
        assert!((res.forces.fr_n - res.forces.ft_n * 20.0_f64.to_radians().tan()).abs() < 1e-6);
        assert!((res.forces.fn_n - res.forces.ft_n / 20.0_f64.to_radians().cos()).abs() < 1e-6);
        // 跨棒距（偶数齿 z1=20 / 奇数齿 z2=45 均合理大于分度圆直径）
        assert!(res.g1.over_pins_m > res.g1.d && res.g1.over_pins_m < res.g1.da + res.g1.pin_d * 2.0);
        assert!(res.g2.over_pins_m > res.g2.d && res.g2.over_pins_m < res.g2.da + res.g2.pin_d * 2.0);
    }

    #[test]
    fn test_helical_gear_and_center_distance_solve() {
        let input = GearInput {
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
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!((res.a_prime - 112.0).abs() < 1e-5);
        assert!(res.alpha_wt_deg > res.alpha_t_deg);
        assert!(res.eps_beta > 0.5);
        assert!(res.forces.fa_n > 0.0);

        // 反代回正向模式检验一致性
        let verify_input = GearInput {
            shift_mode: ShiftMode::ByCoefficients,
            x1: res.g1.x,
            x2: res.g2.x,
            ..input
        };
        let verify = calculate(&verify_input).unwrap();
        assert!((verify.a_prime - 112.0).abs() < 1e-4);
    }

    #[test]
    fn test_internal_gear() {
        let input = GearInput {
            mesh_type: MeshType::Internal,
            mn: 2.5,
            z1: 18,
            z2: 60,
            alpha_n_deg: 20.0,
            beta_deg: 0.0,
            shaper: ShaperCutterInput {
                enabled: true,
                z0: 24,
                x0: 0.0,
                ha0_star: 1.25,
                c0_star: 0.0,
            },
            ..Default::default()
        };
        let res = calculate(&input).unwrap();
        assert!((res.a_std - 52.5).abs() < 1e-6);
        assert!(res.g2.da < res.g2.d);
        assert!(res.g2.df > res.g2.d);
        assert!(res.shaper_check.is_some());
        // 核验内啮合重合度、双侧顶隙守恒及内齿轮齿顶圆齿厚
        assert!(res.eps_alpha > 1.8 && res.eps_alpha < 2.2, "eps_alpha={}", res.eps_alpha);
        assert!((res.clearance_1 - 0.25 * 2.5).abs() < 1e-6, "c1={}", res.clearance_1);
        assert!((res.clearance_2 - 0.25 * 2.5).abs() < 1e-6, "c2={}", res.clearance_2);
        assert!(res.g2.s_an > 0.25 * 2.5);

        // 带变位内啮合（x2 - x1 != 0）亦应满足双侧顶隙守恒
        let shifted = GearInput {
            x1: 0.2,
            x2: 0.6,
            ..input
        };
        let r_shift = calculate(&shifted).unwrap();
        assert!((r_shift.clearance_1 - 0.25 * 2.5).abs() < 1e-5, "shift c1={}", r_shift.clearance_1);
        assert!((r_shift.clearance_2 - 0.25 * 2.5).abs() < 1e-5, "shift c2={}", r_shift.clearance_2);
        assert!(r_shift.eps_alpha > 1.4 && r_shift.eps_alpha < 2.3);
        // 内齿轮正变位越大，齿顶齿厚越薄（非齿槽宽）
        assert!(r_shift.g2.s_an < res.g2.s_an);
    }

    #[test]
    fn test_inv_roundtrip() {
        for deg in [5.0_f64, 14.5, 20.0, 25.0, 32.0, 42.0] {
            let r = deg.to_radians();
            let recovered = inv_inv(inv(r)).unwrap();
            assert!((r - recovered).abs() < 1e-10);
        }
    }

    #[test]
    fn test_invalid_inputs_rejected() {
        let mut input = GearInput::default();
        input.mn = -2.0;
        assert!(calculate(&input).is_err());

        let mut input2 = GearInput::default();
        input2.mesh_type = MeshType::Internal;
        input2.z1 = 30;
        input2.z2 = 25;
        assert!(calculate(&input2).is_err());
    }
}
