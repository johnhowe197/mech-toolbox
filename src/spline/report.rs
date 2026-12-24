//! 渐开线花键计算报告 (TXT) 与表格 (CSV) 导出生成。

use crate::spline::calc::{SplineInput, SplineResult};

pub fn generate_text_report(input: &SplineInput, res: &SplineResult) -> String {
    let mut s = String::with_capacity(4096);
    s.push_str("============================================================\n");
    s.push_str("          渐开线花键几何、公差、量棒与强度计算报告\n");
    s.push_str("============================================================\n\n");

    s.push_str("【一、基本参数与标记】\n");
    s.push_str(&format!("  采用标准:         {}\n", res.standard.label()));
    s.push_str(&format!("  花键副标记:       {}\n", res.designation_pair));
    s.push_str(&format!("  内花键标记:       {}\n", res.designation_int));
    s.push_str(&format!("  外花键标记:       {}\n", res.designation_ext));
    if !input.int_drawing_no.trim().is_empty() || !input.ext_drawing_no.trim().is_empty() {
        s.push_str(&format!(
            "  图号 (内 / 外):   {} / {}\n",
            input.int_drawing_no.trim(),
            input.ext_drawing_no.trim()
        ));
    }
    s.push_str(&format!("  模数 m:           {:.4} mm\n", res.m));
    s.push_str(&format!("  齿数 z:           {}\n", res.z));
    s.push_str(&format!("  压力角 α:         {:.2}°\n", res.alpha_deg));
    s.push_str(&format!("  齿根形式:         {}\n", res.root_form.label()));
    s.push_str(&format!("  变位系数 x:       {:+.4}\n", res.x));
    s.push_str(&format!("  配合长度 L:       {:.2} mm\n", input.fit_length));
    s.push_str(&format!("  分度圆直径 D:     {:.4} mm\n", res.d));
    s.push_str(&format!("  基圆直径 Db:      {:.4} mm\n", res.db));
    s.push_str(&format!("  分度圆齿距 p:     {:.4} mm\n\n", res.p));

    s.push_str("【二、内 / 外花键主要尺寸与公差 (mm)】\n");
    s.push_str(&format!("  {:<24} {:>14} {:>14}\n", "尺寸项目", "内花键", "外花键"));
    s.push_str("  ------------------------------------------------------\n");
    let rows: Vec<(&str, String, String)> = vec![
        ("大径 Dei / Dee", format!("{:.3} ~ {:.3}", res.dei, res.dei_max), format!("{:.3} ~ {:.3}", res.dee_min, res.dee)),
        ("小径 Dii / Die", format!("{:.3} ~ {:.3}", res.dii, res.dii_max), format!("{:.3} ~ {:.3}", res.die_min, res.die)),
        ("渐开线边界圆", format!("{:.3}", res.dfei_max), format!("{:.3}", res.dfee_min)),
        ("齿根最小圆弧半径", format!("{:.3}", res.ri_min_mm), format!("{:.3}", res.re_min_mm)),
        ("基本齿槽宽 E / 齿厚 S", format!("{:.4}", res.e_basic), format!("{:.4}", res.s_basic)),
        ("作用极限 Ev min / Sv max", format!("{:.4}", res.ev_min), format!("{:.4}", res.sv_max)),
        ("作用极限 Ev max / Sv min", format!("{:.4}", res.ev_max), format!("{:.4}", res.sv_min)),
        ("实际最小 E min / 最大 S max", format!("{:.4}", res.e_min), format!("{:.4}", res.s_max)),
        ("实际最大 E max / 最小 S min", format!("{:.4}", res.e_max), format!("{:.4}", res.s_min)),
        ("综合偏差 λ (0.6√Σ²)", format!("{:.4}", res.lambda_mm), format!("{:.4}", res.lambda_mm)),
        ("加工公差 T / 总公差 T+λ", format!("{:.4} / {:.4}", res.mach_tol_mm, res.total_tol_mm), format!("{:.4} / {:.4}", res.mach_tol_mm, res.total_tol_mm)),
        ("外花键基本偏差 esv (µm)", "-".into(), format!("{:+.0}", res.esv_um)),
        ("表 B.1 Fr 跳动公差 (µm)", format!("{}", res.fr_b1_um), format!("{}", res.fr_b1_um)),
    ];
    for (n, v1, v2) in rows {
        s.push_str(&format!("  {:<24} {:>14} {:>14}\n", n, v1, v2));
    }
    s.push_str(&format!(
        "\n  齿隙参考: 最小作用齿隙 = {:+.1} µm | 最大实际齿隙 = {:+.1} µm | 含附加系数最小齿隙 = {:+.1} µm\n\n",
        res.cv_min_um, res.cv_max_um, res.c_eff_min_um
    ));

    s.push_str("【三、测量尺寸（量棒距与公法线）】\n");
    s.push_str(&format!("  内花键量棒直径 d_re:   {:.3} mm (推荐 {:.3} mm)\n", res.pin_int, res.pin_int_rec));
    s.push_str(&format!("  内花键棒间距 Mi:       基本 {:.4} | 最小 {:.4} | 最大 {:.4} mm\n", res.mi_basic, res.mi_min, res.mi_max));
    s.push_str(&format!("  外花键量棒直径 d_re:   {:.3} mm (推荐 {:.3} mm)\n", res.pin_ext, res.pin_ext_rec));
    s.push_str(&format!("  外花键跨棒距 Me:       基本 {:.4} | 最小 {:.4} | 最大 {:.4} mm\n", res.me_basic, res.me_min, res.me_max));
    s.push_str(&format!("  外花键跨测齿数 k:      {}\n", res.k_span));
    s.push_str(&format!("  外花键公法线 Wk:       基本 {:.4} | 最小 {:.4} | 最大 {:.4} mm\n", res.wk_basic, res.wk_min, res.wk_max));

    if let Some(row) = res.jaso_row {
        s.push_str("\n【JASO 原始数据库查表结果 (datahj.xdb)】\n");
        s.push_str(&format!("  内花键棒间距偏差 Emm:  {}\n", row.emm));
        s.push_str(&format!("  外花键跨棒距偏差 Em:   a={} | b={} | c={} | d={}\n", row.ema, row.emb, row.emc, row.emd));
        s.push_str(&format!("  外花键公法线偏差 Ew:   a={} | b={} | c={} | d={}\n", row.ewa, row.ewb, row.ewc, row.ewd));
    }

    s.push_str("\n【四、花键承载能力与强度校核】\n");
    let st = &res.strength;
    s.push_str(&format!("  扭矩 T / 功率 P / 转速 n: {:.2} N·m / {:.2} kW / {:.1} r/min\n", st.torque_nm, st.power_kw, st.speed_rpm));
    s.push_str(&format!("  有效接触齿高 hw:          {:.3} mm\n", st.contact_height_mm));
    s.push_str(&format!(
        "  齿面挤压应力 σp / [σp]:   {:.2} / {:.2} MPa (SF={:.2}, {})\n",
        st.crush_stress_mpa,
        st.allow_crush_mpa,
        st.crush_sf,
        if st.crush_ok { "合格" } else { "超限" }
    ));
    s.push_str(&format!(
        "  齿根剪切应力 τ / [τ]:     {:.2} / {:.2} MPa (SF={:.2}, {})\n",
        st.shear_stress_mpa,
        st.allow_shear_mpa,
        st.shear_sf,
        if st.shear_ok { "合格" } else { "超限" }
    ));
    s.push_str(&format!("  轴心扭转切应力参考 τt:    {:.2} MPa\n", st.torsion_stress_mpa));

    if !res.warnings.is_empty() {
        s.push_str("\n【五、工程提示】\n");
        for w in &res.warnings {
            s.push_str(&format!("  - {w}\n"));
        }
    }

    if res.standard == crate::spline::calc::SplineStandard::Gb3478_2008 {
        s.push_str("\n说明：本报告按现行国标 GB/T 3478.1—2008（ISO 4156-1:2005, MOD）官方公式与表 22~26、表 B.1 生成。\n");
    } else {
        s.push_str("\n说明：本报告按旧版兼容库 datahj.xdb (GB/T 3478.1-1995 & JASO) 生成，正式图纸定稿建议切换至 GB/T 3478.1—2008 复核。\n");
    }
    s
}

pub fn generate_csv_report(res: &SplineResult) -> String {
    let mut s = String::from("\u{FEFF}类别,项目,内花键,外花键,单位\n");
    let push = |buf: &mut String, c: &str, n: &str, v1: String, v2: String, u: &str| {
        buf.push_str(&format!("{c},{n},{v1},{v2},{u}\n"));
    };
    push(&mut s, "基本", "标准", res.standard.label().into(), res.standard.label().into(), "");
    push(&mut s, "基本", "模数 m", format!("{:.4}", res.m), format!("{:.4}", res.m), "mm");
    push(&mut s, "基本", "齿数 z", format!("{}", res.z), format!("{}", res.z), "");
    push(&mut s, "基本", "压力角 α", format!("{:.2}", res.alpha_deg), format!("{:.2}", res.alpha_deg), "°");
    push(&mut s, "几何", "分度圆直径 D", format!("{:.4}", res.d), format!("{:.4}", res.d), "mm");
    push(&mut s, "几何", "基圆直径 Db", format!("{:.4}", res.db), format!("{:.4}", res.db), "mm");
    push(&mut s, "几何", "大径 Dei/Dee", format!("{:.4}", res.dei), format!("{:.4}", res.dee), "mm");
    push(&mut s, "几何", "小径 Dii/Die", format!("{:.4}", res.dii), format!("{:.4}", res.die), "mm");
    push(&mut s, "几何", "基本齿槽宽/齿厚", format!("{:.4}", res.e_basic), format!("{:.4}", res.s_basic), "mm");
    push(&mut s, "公差", "作用极限 Ev_min/Sv_max", format!("{:.4}", res.ev_min), format!("{:.4}", res.sv_max), "mm");
    push(&mut s, "公差", "实际基准 E_min/S_max", format!("{:.4}", res.e_min), format!("{:.4}", res.s_max), "mm");
    push(&mut s, "公差", "实际极限 E_max/S_min", format!("{:.4}", res.e_max), format!("{:.4}", res.s_min), "mm");
    push(&mut s, "公差", "加工公差 T", format!("{:.4}", res.mach_tol_mm), format!("{:.4}", res.mach_tol_mm), "mm");
    push(&mut s, "公差", "综合公差 λ", format!("{:.4}", res.lambda_mm), format!("{:.4}", res.lambda_mm), "mm");
    push(&mut s, "公差", "总公差 T+λ", format!("{:.4}", res.total_tol_mm), format!("{:.4}", res.total_tol_mm), "mm");
    push(&mut s, "公差", "径向跳动 Fr (表B.1)", format!("{}", res.fr_b1_um), format!("{}", res.fr_b1_um), "µm");
    push(&mut s, "测量", "量棒直径 d_re", format!("{:.3}", res.pin_int), format!("{:.3}", res.pin_ext), "mm");
    push(&mut s, "测量", "棒距基本值 Mi/Me", format!("{:.4}", res.mi_basic), format!("{:.4}", res.me_basic), "mm");
    push(&mut s, "测量", "棒距最小 Mi_min/Me_min", format!("{:.4}", res.mi_min), format!("{:.4}", res.me_min), "mm");
    push(&mut s, "测量", "棒距最大 Mi_max/Me_max", format!("{:.4}", res.mi_max), format!("{:.4}", res.me_max), "mm");
    push(&mut s, "测量", "公法线 Wk (基本)", "".into(), format!("{:.4}", res.wk_basic), "mm");
    push(&mut s, "测量", "公法线最小 Wk_min", "".into(), format!("{:.4}", res.wk_min), "mm");
    push(&mut s, "测量", "公法线最大 Wk_max", "".into(), format!("{:.4}", res.wk_max), "mm");
    push(&mut s, "强度", "挤压应力 σp", format!("{:.2}", res.strength.crush_stress_mpa), format!("{:.2}", res.strength.crush_stress_mpa), "MPa");
    push(&mut s, "强度", "剪切应力 τ", format!("{:.2}", res.strength.shear_stress_mpa), format!("{:.2}", res.strength.shear_stress_mpa), "MPa");
    s
}
