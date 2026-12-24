//! DIN 5480-1:2006-03 花键计算报告 (TXT / CSV) 生成。

use crate::din5480::calc::{Din5480Result, DinPartType};

pub fn generate_text_report(res: &Din5480Result) -> String {
    let mut s = String::with_capacity(2560);
    s.push_str("============================================================\n");
    s.push_str("         DIN 5480-1:2006-03 渐开线花键精密计算报告\n");
    s.push_str("============================================================\n\n");
    s.push_str(&format!("  标准标记:         {}\n", res.designation));
    s.push_str(&format!("  类型 / 工艺:      {} / {}\n", res.part_type.label(), res.process.label()));
    s.push_str(&format!("  公差带:           {}\n", res.tol_zone_str));
    s.push_str(&format!("  模数 m / 端面 mt: {:.4} / {:.4} mm\n", res.m, res.mt));
    s.push_str(&format!("  齿数 z:           {}\n", res.z));
    s.push_str(&format!("  压力角 α / 端面:  {:.2}° / {:.4}°\n", res.alpha_deg, res.alpha_t_deg));
    s.push_str(&format!("  参考圆 dB:        {:.3} mm\n", res.d_ref));
    s.push_str(&format!("  变位系数 x / x·m: {:+.5} / {:+.4} mm\n\n", res.x, res.xm));

    s.push_str("【一、主要几何尺寸（表 3 & 表 4，严格含变位量）】\n");
    s.push_str(&format!("  分度圆直径 d:     {:.4} mm\n", res.d));
    s.push_str(&format!("  基圆直径 db:      {:.4} mm\n", res.db));
    s.push_str(&format!("  齿顶圆直径 da:    {:.4} mm\n", res.da));
    s.push_str(&format!("  齿根圆直径 df:    {:.4} mm\n", res.df));
    s.push_str(&format!("  渐开线终止圆 dFf: {:.4} mm (最小齿形间隙 cFmin={:.0} µm)\n", res.dff, res.cf_min_um));
    s.push_str(&format!("  齿顶高 ha / 齿根高 hf / 全齿高 h: {:.4} / {:.4} / {:.4} mm\n", res.ha, res.hf, res.h));
    s.push_str(&format!("  基本齿廓齿形裕度 cFP: {:.3} mm | 推荐径向跳动 Fr: {:.0} µm\n\n", res.c_fp_mm, res.fr_rec_um));

    s.push_str("【二、公差与齿厚/槽宽极限（表 6 & 表 7 官方查表）】\n");
    s.push_str(&format!(
        "  基本偏差 {}: {:+.1} µm | TG={:.1} µm | Tact={:.1} µm | Teff={:.1} µm\n",
        if res.part_type == DinPartType::Internal { "Ae" } else { "As" },
        res.es_basic_um, res.tg_um, res.t_act_um, res.t_eff_um
    ));
    if res.part_type == DinPartType::Internal {
        s.push_str(&format!("  作用最小 evmin:   {:.4} mm\n", res.v_limit));
        s.push_str(&format!("  实际基准 emin:    {:.4} mm\n", res.act_ref));
        s.push_str(&format!("  实际最大 emax:    {:.4} mm\n", res.act_extreme));
    } else {
        s.push_str(&format!("  作用最大 svmax:   {:.4} mm\n", res.v_limit));
        s.push_str(&format!("  实际基准 smax:    {:.4} mm\n", res.act_ref));
        s.push_str(&format!("  实际最小 smin:    {:.4} mm\n", res.act_extreme));
    }
    s.push_str(&format!(
        "  单项偏差推荐 (µm): fP={:.1} | FP={:.1} | Fα={:.1} | Fβ(L)={:.1}\n\n",
        res.fp_single_um, res.fp_cum_um, res.f_alpha_um, res.f_beta_um
    ));

    s.push_str("【三、公法线与量棒距测量（精确两端重算）】\n");
    s.push_str(&format!("  跨测齿数 k:       {}\n", res.k));
    s.push_str(&format!(
        "  公法线长度 Wk:    基本 {:.4} | 极限 {:.4} ~ {:.4} mm ({:+.4} / {:+.4})\n",
        res.wk_basic, res.wk_min, res.wk_max, res.ewi_mm, res.ews_mm
    ));
    s.push_str(&format!("  量棒直径 DM:      {:.3} mm (推荐 {:.3} mm)\n", res.pin_d, res.pin_d_rec));
    if res.part_type == DinPartType::Internal {
        s.push_str(&format!(
            "  棒间距 M2:        M2minRef={:.4} | M2max={:.4} mm (基本 {:.4})\n",
            res.m_min, res.m_max, res.m_basic
        ));
    } else {
        s.push_str(&format!(
            "  跨棒距 M1:        M1min={:.4} | M1maxRef={:.4} mm (基本 {:.4})\n",
            res.m_min, res.m_max, res.m_basic
        ));
    }
    s.push_str(&format!(
        "  量棒中心圆 dM:    {:.4} mm | 切点圆 dc: {:.4} mm | αM: {:.3}°\n",
        res.pin_center_d, res.contact_d, res.alpha_m_deg
    ));

    if !res.warnings.is_empty() {
        s.push_str("\n【提示】\n");
        for w in &res.warnings {
            s.push_str(&format!("  - {w}\n"));
        }
    }
    s
}

pub fn generate_csv_report(res: &Din5480Result) -> String {
    let mut s = String::from("\u{FEFF}项目,数值,单位\n");
    s.push_str(&format!("标准标记,{},\n", res.designation));
    s.push_str(&format!("加工工艺,{},\n", res.process.label()));
    s.push_str(&format!("模数 m,{:.4},mm\n", res.m));
    s.push_str(&format!("齿数 z,{},\n", res.z));
    s.push_str(&format!("变位系数 x,{:+.5},\n", res.x));
    s.push_str(&format!("分度圆 d,{:.4},mm\n", res.d));
    s.push_str(&format!("基圆 db,{:.4},mm\n", res.db));
    s.push_str(&format!("齿顶圆 da,{:.4},mm\n", res.da));
    s.push_str(&format!("齿根圆 df,{:.4},mm\n", res.df));
    s.push_str(&format!("渐开线终止圆 dFf,{:.4},mm\n", res.dff));
    s.push_str(&format!("TG,{:.1},µm\n", res.tg_um));
    s.push_str(&format!("Tact,{:.1},µm\n", res.t_act_um));
    s.push_str(&format!("Teff,{:.1},µm\n", res.t_eff_um));
    s.push_str(&format!("量棒直径 DM,{:.3},mm\n", res.pin_d));
    s.push_str(&format!("量棒距最小 M_min,{:.4},mm\n", res.m_min));
    s.push_str(&format!("量棒距最大 M_max,{:.4},mm\n", res.m_max));
    s
}
