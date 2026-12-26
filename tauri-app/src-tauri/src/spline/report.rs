//! 渐开线花键计算报告 (TXT) 与表格 (CSV) 导出生成。

use crate::spline::calc::{SplineInput, SplineResult};
use crate::ui_common::{fmt_banner, fmt_divider, fmt_kv, fmt_row3};

pub fn generate_text_report(input: &SplineInput, res: &SplineResult) -> String {
    let mut s = String::with_capacity(4096);
    const KV_W: usize = 28;
    s.push_str(&fmt_banner("渐开线花键几何、公差、量棒与强度计算报告", 72));

    s.push_str("【一、基本参数与标记】\n");
    s.push_str(&fmt_kv("采用标准:", KV_W, res.standard.label()));
    s.push_str(&fmt_kv("花键副标记:", KV_W, &res.designation_pair));
    s.push_str(&fmt_kv("内花键标记:", KV_W, &res.designation_int));
    s.push_str(&fmt_kv("外花键标记:", KV_W, &res.designation_ext));
    if !input.int_drawing_no.trim().is_empty() || !input.ext_drawing_no.trim().is_empty() {
        s.push_str(&fmt_kv(
            "图号 (内 / 外):",
            KV_W,
            &format!("{} / {}", input.int_drawing_no.trim(), input.ext_drawing_no.trim()),
        ));
    }
    s.push_str(&fmt_kv("模数 m:", KV_W, &format!("{:.4} mm", res.m)));
    s.push_str(&fmt_kv("齿数 z:", KV_W, &format!("{}", res.z)));
    s.push_str(&fmt_kv("压力角 α:", KV_W, &format!("{:.2}°", res.alpha_deg)));
    s.push_str(&fmt_kv("齿根形式:", KV_W, res.root_form.label()));
    s.push_str(&fmt_kv("变位系数 x:", KV_W, &format!("{:+.4}", res.x)));
    s.push_str(&fmt_kv("配合长度 L:", KV_W, &format!("{:.2} mm", input.fit_length)));
    s.push_str(&fmt_kv("分度圆直径 D:", KV_W, &format!("{:.4} mm", res.d)));
    s.push_str(&fmt_kv("基圆直径 Db:", KV_W, &format!("{:.4} mm", res.db)));
    s.push_str(&fmt_kv("分度圆齿距 p:", KV_W, &format!("{:.4} mm", res.p)));
    s.push('\n');

    s.push_str("【二、内 / 外花键主要尺寸与公差 (mm)】\n");
    const S_W1: usize = 30;
    const S_W2: usize = 18;
    const S_W3: usize = 18;
    s.push_str(&fmt_row3("尺寸项目", S_W1, "内花键", S_W2, "外花键", S_W3));
    s.push_str(&fmt_divider(S_W1 + 2 + S_W2 + 2 + S_W3));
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
        s.push_str(&fmt_row3(n, S_W1, &v1, S_W2, &v2, S_W3));
    }
    s.push('\n');
    s.push_str(&fmt_kv("最小作用齿隙:", KV_W, &format!("{:+.1} µm", res.cv_min_um)));
    s.push_str(&fmt_kv("最大实际齿隙:", KV_W, &format!("{:+.1} µm", res.cv_max_um)));
    s.push_str(&fmt_kv("含附加系数最小齿隙:", KV_W, &format!("{:+.1} µm", res.c_eff_min_um)));
    s.push('\n');

    s.push_str("【三、测量尺寸（量棒距与公法线）】\n");
    s.push_str(&fmt_kv(
        "内花键量棒直径 d_re:",
        KV_W,
        &format!("{:.3} mm (推荐 {:.3} mm)", res.pin_int, res.pin_int_rec),
    ));
    s.push_str(&fmt_kv(
        "内花键棒间距 Mi:",
        KV_W,
        &format!("基本 {:.4} | 最小 {:.4} | 最大 {:.4} mm", res.mi_basic, res.mi_min, res.mi_max),
    ));
    s.push_str(&fmt_kv(
        "外花键量棒直径 d_re:",
        KV_W,
        &format!("{:.3} mm (推荐 {:.3} mm)", res.pin_ext, res.pin_ext_rec),
    ));
    s.push_str(&fmt_kv(
        "外花键跨棒距 Me:",
        KV_W,
        &format!("基本 {:.4} | 最小 {:.4} | 最大 {:.4} mm", res.me_basic, res.me_min, res.me_max),
    ));
    s.push_str(&fmt_kv("外花键跨测齿数 k:", KV_W, &format!("{}", res.k_span)));
    s.push_str(&fmt_kv(
        "外花键公法线 Wk:",
        KV_W,
        &format!("基本 {:.4} | 最小 {:.4} | 最大 {:.4} mm", res.wk_basic, res.wk_min, res.wk_max),
    ));

    if let Some(row) = res.jaso_row {
        s.push_str("\n【JASO 原始数据库查表结果 (datahj.xdb)】\n");
        s.push_str(&fmt_kv("内花键棒间距偏差 Emm:", KV_W, row.emm));
        s.push_str(&fmt_kv(
            "外花键跨棒距偏差 Em:",
            KV_W,
            &format!("a={} | b={} | c={} | d={}", row.ema, row.emb, row.emc, row.emd),
        ));
        s.push_str(&fmt_kv(
            "外花键公法线偏差 Ew:",
            KV_W,
            &format!("a={} | b={} | c={} | d={}", row.ewa, row.ewb, row.ewc, row.ewd),
        ));
    }

    s.push_str("\n【四、花键承载能力与强度校核】\n");
    let st = &res.strength;
    s.push_str(&fmt_kv(
        "扭矩 T / 功率 P / 转速 n:",
        KV_W,
        &format!("{:.2} N·m / {:.2} kW / {:.1} r/min", st.torque_nm, st.power_kw, st.speed_rpm),
    ));
    s.push_str(&fmt_kv("有效接触齿高 hw:", KV_W, &format!("{:.3} mm", st.contact_height_mm)));
    s.push_str(&fmt_kv(
        "齿面挤压应力 σp / [σp]:",
        KV_W,
        &format!(
            "{:.2} / {:.2} MPa (SF={:.2}, {})",
            st.crush_stress_mpa,
            st.allow_crush_mpa,
            st.crush_sf,
            if st.crush_ok { "合格" } else { "超限" }
        ),
    ));
    s.push_str(&fmt_kv(
        "齿根剪切应力 τ / [τ]:",
        KV_W,
        &format!(
            "{:.2} / {:.2} MPa (SF={:.2}, {})",
            st.shear_stress_mpa,
            st.allow_shear_mpa,
            st.shear_sf,
            if st.shear_ok { "合格" } else { "超限" }
        ),
    ));
    s.push_str(&fmt_kv("轴心扭转切应力参考 τt:", KV_W, &format!("{:.2} MPa", st.torsion_stress_mpa)));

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
