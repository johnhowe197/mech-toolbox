//! 公法线与量棒距偏差报告导出。

use crate::span_pin::calc::SpanPinResult;

pub fn generate_text_report(res: &SpanPinResult) -> String {
    let mut s = String::with_capacity(2048);
    s.push_str("============================================================\n");
    s.push_str("            公法线长度、量棒距及上下偏差计算报告\n");
    s.push_str("============================================================\n\n");
    s.push_str(&format!("  类型:           {}\n", res.kind.label()));
    s.push_str(&format!("  法面模数 mn:    {:.4} mm (端面 mt={:.4} mm)\n", res.mn, res.mt));
    s.push_str(&format!("  齿数 z:         {}\n", res.z));
    s.push_str(&format!("  法面压力角 αn:  {:.2}° (端面 αt={:.4}°)\n", res.alpha_n_deg, res.alpha_t_deg));
    s.push_str(&format!("  螺旋角 β:       {:.2}° (基圆 βb={:.4}°)\n", res.beta_deg, res.beta_b_deg));
    s.push_str(&format!("  变位系数 x:     {:+.4}\n", res.x));
    s.push_str(&format!("  分度圆 d / 基圆 db / 齿顶 da / 齿根 df: {:.3} / {:.3} / {:.3} / {:.3} mm\n", res.d, res.db, res.da, res.df));
    s.push_str(&format!("  齿厚/槽宽偏差 Ess / Esi: {:+.4} / {:+.4} mm (公差 {:.1} µm, Fw={:.1} µm)\n\n", res.ess_mm, res.esi_mm, res.ts_um, res.fw_um));

    s.push_str("【公法线测量】\n");
    s.push_str(&format!("  跨测齿数 k:       {}\n", res.k));
    s.push_str(&format!("  理论公法线 Wk:    {:.4} mm\n", res.wk_basic));
    s.push_str(&format!("  上/下偏差 Ews/Ewi:{:+.4} / {:+.4} mm\n", res.ews_mm, res.ewi_mm));
    s.push_str(&format!("  极限尺寸:         {:.4} ~ {:.4} mm\n", res.wk_min, res.wk_max));
    s.push_str(&format!("  最小推荐齿宽:     {:.1} mm\n\n", res.wk_min_width));

    s.push_str("【量棒距测量】\n");
    s.push_str(&format!("  量棒直径 dp:      {:.3} mm (推荐 {:.3} mm)\n", res.pin_d, res.pin_d_rec));
    s.push_str(&format!("  理论量棒距 M:     {:.4} mm\n", res.m_basic));
    s.push_str(&format!("  上/下偏差 EMs/EMi:{:+.4} / {:+.4} mm\n", res.ems_mm, res.emi_mm));
    s.push_str(&format!("  极限尺寸:         {:.4} ~ {:.4} mm\n", res.m_min, res.m_max));
    s.push_str(&format!("  中心圆 dM:        {:.4} mm | 切点圆 dc: {:.4} mm | αM: {:.3}°\n", res.pin_center_d, res.contact_d, res.alpha_m_deg));
    s.push_str(&format!("  敏感系数 dM/dsn:  {:.4}\n", res.sens_k));

    if let Some(rw) = &res.rev_wk {
        s.push_str(&format!("\n【实测公法线反算】 实测={:.4} mm | Δsn={:+.4} mm | {}\n", rw.measured, rw.delta_sn_mm, rw.status_text));
    }
    if let Some(rm) = &res.rev_m {
        s.push_str(&format!("【实测量棒距反算】 实测={:.4} mm | Δsn={:+.4} mm | {}\n", rm.measured, rm.delta_sn_mm, rm.status_text));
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
