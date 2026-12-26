//! 公法线与量棒距偏差报告导出。

use crate::span_pin::calc::SpanPinResult;
use crate::ui_common::{fmt_banner, fmt_kv};

pub fn generate_text_report(res: &SpanPinResult) -> String {
    let mut s = String::with_capacity(2048);
    const KV_W: usize = 26;
    s.push_str(&fmt_banner("公法线长度、量棒距及上下偏差计算报告", 66));

    s.push_str("【基本与偏差参数】\n");
    s.push_str(&fmt_kv("类型:", KV_W, res.kind.label()));
    s.push_str(&fmt_kv("法面模数 mn:", KV_W, &format!("{:.4} mm (端面 mt={:.4} mm)", res.mn, res.mt)));
    s.push_str(&fmt_kv("齿数 z:", KV_W, &format!("{}", res.z)));
    s.push_str(&fmt_kv("法面压力角 αn:", KV_W, &format!("{:.2}° (端面 αt={:.4}°)", res.alpha_n_deg, res.alpha_t_deg)));
    s.push_str(&fmt_kv("螺旋角 β:", KV_W, &format!("{:.2}° (基圆 βb={:.4}°)", res.beta_deg, res.beta_b_deg)));
    s.push_str(&fmt_kv("变位系数 x:", KV_W, &format!("{:+.4}", res.x)));
    s.push_str(&fmt_kv("分度圆 d / 基圆 db:", KV_W, &format!("{:.4} / {:.4} mm", res.d, res.db)));
    s.push_str(&fmt_kv("齿顶圆 da / 齿根圆 df:", KV_W, &format!("{:.4} / {:.4} mm", res.da, res.df)));
    s.push_str(&fmt_kv(
        "齿厚偏差 Ess / Esi:",
        KV_W,
        &format!("{:+.4} / {:+.4} mm (Ts={:.1} µm)", res.ess_mm, res.esi_mm, res.ts_um),
    ));
    s.push_str(&fmt_kv(
        "单项公差参考 (µm):",
        KV_W,
        &format!("±fpt={:.1} | Fr={:.1} | Fw={:.1}", res.fpt_um, res.fr_um, res.fw_um),
    ));
    s.push('\n');

    s.push_str("【公法线测量】\n");
    s.push_str(&fmt_kv("跨测齿数 k:", KV_W, &format!("{}", res.k)));
    s.push_str(&fmt_kv("理论公法线 Wk:", KV_W, &format!("{:.4} mm", res.wk_basic)));
    if res.include_fr_in_wk {
        s.push_str(&fmt_kv(
            "平均偏差 Ewms / Ewmi:",
            KV_W,
            &format!(
                "{:+.4} / {:+.4} mm (含 ±0.72·Fr·sin αn；纯齿厚 {:+.4} / {:+.4})",
                res.ews_mm, res.ewi_mm, res.ews_geom_mm, res.ewi_geom_mm
            ),
        ));
    } else {
        s.push_str(&fmt_kv("上/下偏差 Ews / Ewi:", KV_W, &format!("{:+.4} / {:+.4} mm", res.ews_mm, res.ewi_mm)));
    }
    s.push_str(&fmt_kv("极限尺寸 Wk_min~Wk_max:", KV_W, &format!("{:.4} ~ {:.4} mm", res.wk_min, res.wk_max)));
    s.push_str(&fmt_kv("公法线切点圆 dcw:", KV_W, &format!("{:.4} mm", res.wk_contact_d)));
    s.push_str(&fmt_kv("最小推荐齿宽:", KV_W, &format!("{:.1} mm", res.wk_min_width)));
    s.push('\n');

    s.push_str("【量棒距测量】\n");
    s.push_str(&fmt_kv("量棒直径 dp:", KV_W, &format!("{:.3} mm (推荐 {:.3} mm)", res.pin_d, res.pin_d_rec)));
    s.push_str(&fmt_kv("理论量棒距 M:", KV_W, &format!("{:.4} mm", res.m_basic)));
    s.push_str(&fmt_kv("上/下偏差 EMs / EMi:", KV_W, &format!("{:+.4} / {:+.4} mm", res.ems_mm, res.emi_mm)));
    s.push_str(&fmt_kv("极限尺寸 M_min~M_max:", KV_W, &format!("{:.4} ~ {:.4} mm", res.m_min, res.m_max)));
    s.push_str(&fmt_kv(
        "中心圆 dM / 切点圆 dc:",
        KV_W,
        &format!("{:.4} / {:.4} mm (αM={:.3}°)", res.pin_center_d, res.contact_d, res.alpha_m_deg),
    ));
    s.push_str(&fmt_kv("敏感系数 dM / dsn:", KV_W, &format!("{:.4}", res.sens_k)));

    if let Some(rw) = &res.rev_wk {
        s.push('\n');
        s.push_str(&fmt_kv(
            "实测公法线反算:",
            KV_W,
            &format!("实测={:.4} mm | Δsn={:+.4} mm | {}", rw.measured, rw.delta_sn_mm, rw.status_text),
        ));
    }
    if let Some(rm) = &res.rev_m {
        if res.rev_wk.is_none() {
            s.push('\n');
        }
        s.push_str(&fmt_kv(
            "实测量棒距反算:",
            KV_W,
            &format!("实测={:.4} mm | Δsn={:+.4} mm | {}", rm.measured, rm.delta_sn_mm, rm.status_text),
        ));
    }
    if !res.warnings.is_empty() {
        s.push_str("\n【提示】\n");
        for w in &res.warnings {
            s.push_str(&format!("  - {w}\n"));
        }
    }
    s
}

pub fn generate_csv_report(res: &SpanPinResult) -> String {
    let mut s = String::from("\u{FEFF}项目,数值,单位\n");
    s.push_str(&format!("类型,{},\n", res.kind.label()));
    s.push_str(&format!("法面模数 mn,{:.4},mm\n", res.mn));
    s.push_str(&format!("齿数 z,{},\n", res.z));
    s.push_str(&format!("压力角 αn,{:.2},°\n", res.alpha_n_deg));
    s.push_str(&format!("螺旋角 β,{:.2},°\n", res.beta_deg));
    s.push_str(&format!("变位系数 x,{:+.4},\n", res.x));
    s.push_str(&format!("Ess,{:+.4},mm\n", res.ess_mm));
    s.push_str(&format!("Esi,{:+.4},mm\n", res.esi_mm));
    s.push_str(&format!("跨测齿数 k,{},\n", res.k));
    s.push_str(&format!("公法线基本 Wk,{:.4},mm\n", res.wk_basic));
    s.push_str(&format!("公法线最小 Wk_min,{:.4},mm\n", res.wk_min));
    s.push_str(&format!("公法线最大 Wk_max,{:.4},mm\n", res.wk_max));
    s.push_str(&format!("量棒直径 dp,{:.3},mm\n", res.pin_d));
    s.push_str(&format!("量棒距基本 M,{:.4},mm\n", res.m_basic));
    s.push_str(&format!("量棒距最小 M_min,{:.4},mm\n", res.m_min));
    s.push_str(&format!("量棒距最大 M_max,{:.4},mm\n", res.m_max));
    s.push_str(&format!("接触切点圆 dc,{:.4},mm\n", res.contact_d));
    s
}
