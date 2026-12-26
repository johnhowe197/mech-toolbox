//! 计算结果文本报告 (TXT) 与结构化表格 (CSV) 导出生成。

use crate::gear::calc::{GearInput, GearResult};
use crate::gear::gb10095::{AccuracyResult, AccuracyStandard};
use crate::ui_common::{fmt_banner, fmt_divider, fmt_kv, fmt_row3};

pub fn generate_text_report(input: &GearInput, res: &GearResult, acc: &AccuracyResult) -> String {
    let mut s = String::with_capacity(4096);
    const KV_W: usize = 24;
    s.push_str(&fmt_banner("渐开线圆柱齿轮几何、精度与作用力计算报告", 66));

    s.push_str("【一、基本与啮合参数】\n");
    s.push_str(&fmt_kv("啮合类型:", KV_W, res.mesh_type.label()));
    s.push_str(&fmt_kv("法面模数 mn:", KV_W, &format!("{:.4} mm", res.mn)));
    s.push_str(&fmt_kv("端面模数 mt:", KV_W, &format!("{:.4} mm", res.mt)));
    s.push_str(&fmt_kv("齿数 z1 / z2:", KV_W, &format!("{} / {}", res.g1.z, res.g2.z)));
    s.push_str(&fmt_kv("传动比 u:", KV_W, &format!("{:.4}", res.ratio_u)));
    s.push_str(&fmt_kv("法面压力角 αn:", KV_W, &format!("{:.3}°", res.alpha_n_deg)));
    s.push_str(&fmt_kv("端面压力角 αt:", KV_W, &format!("{:.4}°", res.alpha_t_deg)));
    s.push_str(&fmt_kv("端面啮合角 α't:", KV_W, &format!("{:.4}°", res.alpha_wt_deg)));
    s.push_str(&fmt_kv("分度圆螺旋角 β:", KV_W, &format!("{:.3}°", res.beta_deg)));
    s.push_str(&fmt_kv("基圆螺旋角 βb:", KV_W, &format!("{:.4}°", res.beta_b_deg)));
    s.push_str(&fmt_kv("齿顶高系数 ha*:", KV_W, &format!("{:.3}", res.ha_star)));
    s.push_str(&fmt_kv("顶隙系数 c*:", KV_W, &format!("{:.3}", res.c_star)));
    s.push_str(&fmt_kv("标准中心距 a:", KV_W, &format!("{:.4} mm", res.a_std)));
    s.push_str(&fmt_kv("实际中心距 a':", KV_W, &format!("{:.4} mm", res.a_prime)));
    s.push_str(&fmt_kv("总变位系数 xΣ:", KV_W, &format!("{:+.4}", res.x_sum)));
    s.push_str(&fmt_kv("中心距变动系数 y:", KV_W, &format!("{:+.4}", res.y)));
    s.push_str(&fmt_kv("齿顶高变动系数 Δy:", KV_W, &format!("{:+.4}", res.delta_y)));
    s.push_str(&fmt_kv("端面重合度 εα:", KV_W, &format!("{:.4}", res.eps_alpha)));
    s.push_str(&fmt_kv("轴向重合度 εβ:", KV_W, &format!("{:.4}", res.eps_beta)));
    s.push_str(&fmt_kv("总重合度 εγ:", KV_W, &format!("{:.4}", res.eps_gamma)));
    s.push_str(&fmt_kv("精度等级代号:", KV_W, &acc.designation));
    s.push('\n');

    s.push_str("【二、小齿轮 / 大齿轮几何与测量参数对照】\n");
    const G_W1: usize = 30;
    const G_W2: usize = 15;
    const G_W3: usize = 15;
    s.push_str(&fmt_row3("参数项目", G_W1, "小齿轮 (z1)", G_W2, "大齿轮 (z2)", G_W3));
    s.push_str(&fmt_divider(G_W1 + 2 + G_W2 + 2 + G_W3));
    let rows: Vec<(&str, String, String)> = vec![
        ("齿数 z", format!("{}", res.g1.z), format!("{}", res.g2.z)),
        ("变位系数 x", format!("{:+.4}", res.g1.x), format!("{:+.4}", res.g2.x)),
        ("齿宽 b (mm)", format!("{:.2}", res.g1.b), format!("{:.2}", res.g2.b)),
        ("分度圆直径 d (mm)", format!("{:.4}", res.g1.d), format!("{:.4}", res.g2.d)),
        ("基圆直径 db (mm)", format!("{:.4}", res.g1.db), format!("{:.4}", res.g2.db)),
        ("节圆直径 d' (mm)", format!("{:.4}", res.g1.dw), format!("{:.4}", res.g2.dw)),
        ("齿顶圆直径 da (mm)", format!("{:.4}", res.g1.da), format!("{:.4}", res.g2.da)),
        ("齿根圆直径 df (mm)", format!("{:.4}", res.g1.df), format!("{:.4}", res.g2.df)),
        ("齿顶高 ha (mm)", format!("{:.4}", res.g1.ha), format!("{:.4}", res.g2.ha)),
        ("齿根高 hf (mm)", format!("{:.4}", res.g1.hf), format!("{:.4}", res.g2.hf)),
        ("全齿高 h (mm)", format!("{:.4}", res.g1.h), format!("{:.4}", res.g2.h)),
        ("当量齿数 zv", format!("{:.3}", res.g1.zv), format!("{:.3}", res.g2.zv)),
        ("最小不根切变位 xmin", format!("{:+.4}", res.g1.x_min), format!("{:+.4}", res.g2.x_min)),
        ("分度圆法面齿厚 sn (mm)", format!("{:.4}", res.g1.sn), format!("{:.4}", res.g2.sn)),
        ("分度圆弦齿厚 sc (mm)", format!("{:.4}", res.g1.sc), format!("{:.4}", res.g2.sc)),
        ("分度圆弦齿高 hc (mm)", format!("{:.4}", res.g1.hc), format!("{:.4}", res.g2.hc)),
        ("固定弦齿厚 s_bar_c (mm)", format!("{:.4}", res.g1.s_bar_c), format!("{:.4}", res.g2.s_bar_c)),
        ("固定弦齿高 h_bar_c (mm)", format!("{:.4}", res.g1.h_bar_c), format!("{:.4}", res.g2.h_bar_c)),
        ("跨测齿数 k", format!("{}", res.g1.k), format!("{}", res.g2.k)),
        ("公法线长度 Wk (mm)", format!("{:.4}", res.g1.wk), format!("{:.4}", res.g2.wk)),
        ("量棒直径 dp (mm)", format!("{:.3}", res.g1.pin_d), format!("{:.3}", res.g2.pin_d)),
        ("跨棒距 M (mm)", format!("{:.4}", res.g1.over_pins_m), format!("{:.4}", res.g2.over_pins_m)),
        ("齿顶圆法面齿厚 san (mm)", format!("{:.4}", res.g1.s_an), format!("{:.4}", res.g2.s_an)),
        ("建议齿顶修缘量 (µm)", format!("{:.1}", res.g1.tip_relief_um), format!("{:.1}", res.g2.tip_relief_um)),
        ("建议修缘高度 (mm)", format!("{:.3}", res.g1.tip_relief_height), format!("{:.3}", res.g2.tip_relief_height)),
    ];
    for (name, v1, v2) in rows {
        s.push_str(&fmt_row3(name, G_W1, &v1, G_W2, &v2, G_W3));
    }

    let std_title = match acc.standard {
        AccuracyStandard::Gb10095_2022 => "GB/T 10095.1-2022 (ISO 1328-1:2013)",
        AccuracyStandard::Gb10095_1988 => "GB 10095-88",
    };
    s.push_str(&format!("\n【三、{std_title} 精度公差与偏差 (单位: µm)】\n"));
    let trows: Vec<(&str, String, String)> = match acc.standard {
        AccuracyStandard::Gb10095_1988 => {
            s.push_str(&fmt_kv("精度代号:", KV_W, &acc.designation));
            s.push_str(&fmt_kv("中心距极限偏差 ±fa:", KV_W, &format!("±{:.1} µm", acc.fa_center_um)));
            vec![
                ("Fp 齿距累积总公差 [I]", format!("{:.1}", acc.g1.fp_cum_um), format!("{:.1}", acc.g2.fp_cum_um)),
                ("Fi' 切向综合总公差 [I]", format!("{:.1}", acc.g1.fi_prime_tot), format!("{:.1}", acc.g2.fi_prime_tot)),
                ("Fr 齿圈径向跳动公差 [I]", format!("{:.1}", acc.g1.fr_um), format!("{:.1}", acc.g2.fr_um)),
                ("Fw 公法线长度变动公差 [I]", format!("{:.1}", acc.g1.fw_um), format!("{:.1}", acc.g2.fw_um)),
                ("Fi'' 径向综合总公差 [I]", format!("{:.1}", acc.g1.fi_dprime_tot), format!("{:.1}", acc.g2.fi_dprime_tot)),
                ("±fpt 齿距极限偏差 [II]", format!("±{:.1}", acc.g1.fpt_um), format!("±{:.1}", acc.g2.fpt_um)),
                ("±fpb 基节极限偏差 [II]", format!("±{:.1}", acc.g1.fpb_um), format!("±{:.1}", acc.g2.fpb_um)),
                ("ff 齿形公差 [II]", format!("{:.1}", acc.g1.ff_um), format!("{:.1}", acc.g2.ff_um)),
                ("fi' 一齿切向综合公差 [II]", format!("{:.1}", acc.g1.fi_prime_one), format!("{:.1}", acc.g2.fi_prime_one)),
                ("fi'' 一齿径向综合公差 [II]", format!("{:.1}", acc.g1.fi_dprime_one), format!("{:.1}", acc.g2.fi_dprime_one)),
                ("Fβ 齿向公差 [III]", format!("{:.1}", acc.g1.f_beta_um), format!("{:.1}", acc.g2.f_beta_um)),
                ("Ess 齿厚上偏差", format!("{:+.1}", acc.g1.ess_um), format!("{:+.1}", acc.g2.ess_um)),
                ("Esi 齿厚下偏差", format!("{:+.1}", acc.g1.esi_um), format!("{:+.1}", acc.g2.esi_um)),
                ("Ewms 公法线平均上偏差", format!("{:+.1}", acc.g1.ews_um), format!("{:+.1}", acc.g2.ews_um)),
                ("Ewmi 公法线平均下偏差", format!("{:+.1}", acc.g1.ewi_um), format!("{:+.1}", acc.g2.ewi_um)),
            ]
        }
        AccuracyStandard::Gb10095_2022 => {
            s.push_str(&fmt_kv("精度标记:", KV_W, &acc.designation));
            vec![
                ("±fpT 单个齿距公差", format!("±{:.1}", acc.g1.fpt_um), format!("±{:.1}", acc.g2.fpt_um)),
                ("FpT 齿距累积总公差", format!("{:.1}", acc.g1.fp_cum_um), format!("{:.1}", acc.g2.fp_cum_um)),
                ("fuT 相邻齿距差公差 [附录G]", format!("{:.1}", acc.g1.fu_um), format!("{:.1}", acc.g2.fu_um)),
                ("±fHαT 齿廓倾斜公差", format!("±{:.1}", acc.g1.fh_alpha_um), format!("±{:.1}", acc.g2.fh_alpha_um)),
                ("ffαT 齿廓形状公差", format!("{:.1}", acc.g1.ff_alpha_um), format!("{:.1}", acc.g2.ff_alpha_um)),
                ("FαT 齿廓总公差", format!("{:.1}", acc.g1.ff_um), format!("{:.1}", acc.g2.ff_um)),
                ("±fHβT 螺旋线倾斜公差", format!("±{:.1}", acc.g1.fh_beta_um), format!("±{:.1}", acc.g2.fh_beta_um)),
                ("ffβT 螺旋线形状公差", format!("{:.1}", acc.g1.ff_beta_um), format!("{:.1}", acc.g2.ff_beta_um)),
                ("FβT 螺旋线总公差", format!("{:.1}", acc.g1.f_beta_um), format!("{:.1}", acc.g2.f_beta_um)),
                ("FrT 齿圈径向跳动公差 [附录E]", format!("{:.1}", acc.g1.fr_um), format!("{:.1}", acc.g2.fr_um)),
                ("fisT 一齿切向综合公差 [附录F]", format!("{:.1}", acc.g1.fi_prime_one), format!("{:.1}", acc.g2.fi_prime_one)),
                ("FisT 切向综合总公差 [附录F]", format!("{:.1}", acc.g1.fi_prime_tot), format!("{:.1}", acc.g2.fi_prime_tot)),
                ("Ess 齿厚上偏差 [设计给定]", format!("{:+.1}", acc.g1.ess_um), format!("{:+.1}", acc.g2.ess_um)),
                ("Esi 齿厚下偏差 [设计给定]", format!("{:+.1}", acc.g1.esi_um), format!("{:+.1}", acc.g2.esi_um)),
                ("Ews 公法线上偏差 [Ess·cosαn]", format!("{:+.1}", acc.g1.ews_um), format!("{:+.1}", acc.g2.ews_um)),
                ("Ewi 公法线下偏差 [Esi·cosαn]", format!("{:+.1}", acc.g1.ewi_um), format!("{:+.1}", acc.g2.ewi_um)),
            ]
        }
    };
    const T_W1: usize = 34;
    const T_W2: usize = 13;
    const T_W3: usize = 13;
    s.push_str(&fmt_row3("公差/偏差项目", T_W1, "小齿轮", T_W2, "大齿轮", T_W3));
    s.push_str(&fmt_divider(T_W1 + 2 + T_W2 + 2 + T_W3));
    for (n, a, b) in trows {
        s.push_str(&fmt_row3(n, T_W1, &a, T_W2, &b, T_W3));
    }

    s.push_str("\n【四、轮齿作用力】\n");
    s.push_str(&fmt_kv("传递功率 P:", KV_W, &format!("{:.3} kW", res.forces.power_kw)));
    s.push_str(&fmt_kv(
        "转速 n1 / n2:",
        KV_W,
        &format!("{:.1} / {:.1} r/min", res.forces.speed_n1_rpm, res.forces.speed_n2_rpm),
    ));
    s.push_str(&fmt_kv(
        "扭矩 T1 / T2:",
        KV_W,
        &format!("{:.3} / {:.3} N·m", res.forces.torque_t1_nm, res.forces.torque_t2_nm),
    ));
    s.push_str(&fmt_kv("圆周力 Ft:", KV_W, &format!("{:.2} N", res.forces.ft_n)));
    s.push_str(&fmt_kv("径向力 Fr:", KV_W, &format!("{:.2} N", res.forces.fr_n)));
    s.push_str(&fmt_kv("轴向力 Fa:", KV_W, &format!("{:.2} N", res.forces.fa_n)));
    s.push_str(&fmt_kv("法向力 Fn:", KV_W, &format!("{:.2} N", res.forces.fn_n)));
    s.push_str(&fmt_kv("节圆线速度 v:", KV_W, &format!("{:.3} m/s", res.forces.pitch_velocity_ms)));
    s.push_str(&fmt_kv(
        "旋向 (小 / 大):",
        KV_W,
        &format!("{} / {}", res.forces.hand1.label(), res.forces.hand2.label()),
    ));
    s.push_str(&fmt_kv("小齿轮轴向力方向:", KV_W, &res.forces.fa1_dir));

    if let Some(sc) = &res.shaper_check {
        s.push_str("\n【内齿轮插齿刀校核】\n");
        s.push_str(&fmt_kv("插齿中心距 a'0:", KV_W, &format!("{:.4} mm", sc.center_dist_0)));
        s.push_str(&fmt_kv("插齿啮合角 α't0:", KV_W, &format!("{:.4}°", sc.alpha_wt0_deg)));
        s.push_str(&fmt_kv(
            "校核结论:",
            KV_W,
            &format!(
                "齿顶间隙={} | 渐开线干涉={} | 过渡曲线干涉={}",
                if sc.tip_clearance_ok { "合格" } else { "异常" },
                if sc.involute_interference_ok { "合格" } else { "风险" },
                if sc.trochoid_interference_ok { "合格" } else { "风险" }
            ),
        ));
        for note in &sc.notes {
            s.push_str(&format!("  - {note}\n"));
        }
    }

    if !res.warnings.is_empty() {
        s.push_str("\n【五、工程提示与校验】\n");
        for w in &res.warnings {
            s.push_str(&format!("  - {}\n", w.text));
        }
    }

    let _ = input;
    s.push('\n');
    s.push_str(&format!("{}\n", acc.note));
    s
}

pub fn generate_csv_report(res: &GearResult, acc: &AccuracyResult) -> String {
    let mut s = String::from("\u{FEFF}类别,项目,小齿轮(z1),大齿轮(z2),单位\n");
    let push_pair = |buf: &mut String, cat: &str, name: &str, v1: String, v2: String, unit: &str| {
        buf.push_str(&format!("{cat},{name},{v1},{v2},{unit}\n"));
    };
    push_pair(&mut s, "基本", "啮合类型", res.mesh_type.label().into(), "".into(), "");
    push_pair(&mut s, "基本", "法面模数 mn", format!("{:.4}", res.mn), format!("{:.4}", res.mn), "mm");
    push_pair(&mut s, "基本", "端面模数 mt", format!("{:.4}", res.mt), format!("{:.4}", res.mt), "mm");
    push_pair(&mut s, "基本", "标准中心距 a", format!("{:.4}", res.a_std), "".into(), "mm");
    push_pair(&mut s, "基本", "实际中心距 a'", format!("{:.4}", res.a_prime), "".into(), "mm");
    push_pair(&mut s, "基本", "啮合角 α't", format!("{:.4}", res.alpha_wt_deg), "".into(), "°");
    push_pair(&mut s, "基本", "端面重合度 εα", format!("{:.4}", res.eps_alpha), "".into(), "");
    push_pair(&mut s, "基本", "轴向重合度 εβ", format!("{:.4}", res.eps_beta), "".into(), "");
    push_pair(&mut s, "基本", "总重合度 εγ", format!("{:.4}", res.eps_gamma), "".into(), "");

    push_pair(&mut s, "几何", "齿数 z", format!("{}", res.g1.z), format!("{}", res.g2.z), "");
    push_pair(&mut s, "几何", "变位系数 x", format!("{:+.4}", res.g1.x), format!("{:+.4}", res.g2.x), "");
    push_pair(&mut s, "几何", "齿宽 b", format!("{:.2}", res.g1.b), format!("{:.2}", res.g2.b), "mm");
    push_pair(&mut s, "几何", "分度圆直径 d", format!("{:.4}", res.g1.d), format!("{:.4}", res.g2.d), "mm");
    push_pair(&mut s, "几何", "基圆直径 db", format!("{:.4}", res.g1.db), format!("{:.4}", res.g2.db), "mm");
    push_pair(&mut s, "几何", "节圆直径 d'", format!("{:.4}", res.g1.dw), format!("{:.4}", res.g2.dw), "mm");
    push_pair(&mut s, "几何", "齿顶圆直径 da", format!("{:.4}", res.g1.da), format!("{:.4}", res.g2.da), "mm");
    push_pair(&mut s, "几何", "齿根圆直径 df", format!("{:.4}", res.g1.df), format!("{:.4}", res.g2.df), "mm");
    push_pair(&mut s, "测量", "跨测齿数 k", format!("{}", res.g1.k), format!("{}", res.g2.k), "");
    push_pair(&mut s, "测量", "公法线长度 Wk", format!("{:.4}", res.g1.wk), format!("{:.4}", res.g2.wk), "mm");
    push_pair(&mut s, "测量", "跨棒距 M", format!("{:.4}", res.g1.over_pins_m), format!("{:.4}", res.g2.over_pins_m), "mm");
    push_pair(&mut s, "测量", "齿顶圆法面齿厚 san", format!("{:.4}", res.g1.s_an), format!("{:.4}", res.g2.s_an), "mm");

    match acc.standard {
        AccuracyStandard::Gb10095_1988 => {
            push_pair(&mut s, "精度(88)", "Fp 齿距累积总公差", format!("{:.1}", acc.g1.fp_cum_um), format!("{:.1}", acc.g2.fp_cum_um), "µm");
            push_pair(&mut s, "精度(88)", "Fr 齿圈径向跳动公差", format!("{:.1}", acc.g1.fr_um), format!("{:.1}", acc.g2.fr_um), "µm");
            push_pair(&mut s, "精度(88)", "Fw 公法线长度变动公差", format!("{:.1}", acc.g1.fw_um), format!("{:.1}", acc.g2.fw_um), "µm");
            push_pair(&mut s, "精度(88)", "±fpt 齿距极限偏差", format!("{:.1}", acc.g1.fpt_um), format!("{:.1}", acc.g2.fpt_um), "µm");
            push_pair(&mut s, "精度(88)", "±fpb 基节极限偏差", format!("{:.1}", acc.g1.fpb_um), format!("{:.1}", acc.g2.fpb_um), "µm");
            push_pair(&mut s, "精度(88)", "ff 齿形公差", format!("{:.1}", acc.g1.ff_um), format!("{:.1}", acc.g2.ff_um), "µm");
            push_pair(&mut s, "精度(88)", "Fβ 齿向公差", format!("{:.1}", acc.g1.f_beta_um), format!("{:.1}", acc.g2.f_beta_um), "µm");
            push_pair(&mut s, "精度(88)", "Ess 齿厚上偏差", format!("{:.1}", acc.g1.ess_um), format!("{:.1}", acc.g2.ess_um), "µm");
            push_pair(&mut s, "精度(88)", "Esi 齿厚下偏差", format!("{:.1}", acc.g1.esi_um), format!("{:.1}", acc.g2.esi_um), "µm");
            push_pair(&mut s, "精度(88)", "Ewms 公法线平均上偏差", format!("{:.1}", acc.g1.ews_um), format!("{:.1}", acc.g2.ews_um), "µm");
            push_pair(&mut s, "精度(88)", "Ewmi 公法线平均下偏差", format!("{:.1}", acc.g1.ewi_um), format!("{:.1}", acc.g2.ewi_um), "µm");
            push_pair(&mut s, "精度(88)", "±fa 中心距极限偏差", format!("{:.1}", acc.fa_center_um), "".into(), "µm");
        }
        AccuracyStandard::Gb10095_2022 => {
            push_pair(&mut s, "精度(2022)", "±fpT 单个齿距公差", format!("{:.1}", acc.g1.fpt_um), format!("{:.1}", acc.g2.fpt_um), "µm");
            push_pair(&mut s, "精度(2022)", "FpT 齿距累积总公差", format!("{:.1}", acc.g1.fp_cum_um), format!("{:.1}", acc.g2.fp_cum_um), "µm");
            push_pair(&mut s, "精度(2022)", "fuT 相邻齿距差公差", format!("{:.1}", acc.g1.fu_um), format!("{:.1}", acc.g2.fu_um), "µm");
            push_pair(&mut s, "精度(2022)", "±fHαT 齿廓倾斜公差", format!("{:.1}", acc.g1.fh_alpha_um), format!("{:.1}", acc.g2.fh_alpha_um), "µm");
            push_pair(&mut s, "精度(2022)", "ffαT 齿廓形状公差", format!("{:.1}", acc.g1.ff_alpha_um), format!("{:.1}", acc.g2.ff_alpha_um), "µm");
            push_pair(&mut s, "精度(2022)", "FαT 齿廓总公差", format!("{:.1}", acc.g1.ff_um), format!("{:.1}", acc.g2.ff_um), "µm");
            push_pair(&mut s, "精度(2022)", "±fHβT 螺旋线倾斜公差", format!("{:.1}", acc.g1.fh_beta_um), format!("{:.1}", acc.g2.fh_beta_um), "µm");
            push_pair(&mut s, "精度(2022)", "ffβT 螺旋线形状公差", format!("{:.1}", acc.g1.ff_beta_um), format!("{:.1}", acc.g2.ff_beta_um), "µm");
            push_pair(&mut s, "精度(2022)", "FβT 螺旋线总公差", format!("{:.1}", acc.g1.f_beta_um), format!("{:.1}", acc.g2.f_beta_um), "µm");
            push_pair(&mut s, "精度(2022)", "FrT 齿圈径向跳动公差", format!("{:.1}", acc.g1.fr_um), format!("{:.1}", acc.g2.fr_um), "µm");
            push_pair(&mut s, "精度(2022)", "Ess 齿厚上偏差", format!("{:.1}", acc.g1.ess_um), format!("{:.1}", acc.g2.ess_um), "µm");
            push_pair(&mut s, "精度(2022)", "Esi 齿厚下偏差", format!("{:.1}", acc.g1.esi_um), format!("{:.1}", acc.g2.esi_um), "µm");
            push_pair(&mut s, "精度(2022)", "Ews 公法线上偏差", format!("{:.1}", acc.g1.ews_um), format!("{:.1}", acc.g2.ews_um), "µm");
            push_pair(&mut s, "精度(2022)", "Ewi 公法线下偏差", format!("{:.1}", acc.g1.ewi_um), format!("{:.1}", acc.g2.ewi_um), "µm");
        }
    }

    push_pair(&mut s, "作用力", "扭矩 T", format!("{:.3}", res.forces.torque_t1_nm), format!("{:.3}", res.forces.torque_t2_nm), "N·m");
    push_pair(&mut s, "作用力", "圆周力 Ft", format!("{:.2}", res.forces.ft_n), format!("{:.2}", res.forces.ft_n), "N");
    push_pair(&mut s, "作用力", "径向力 Fr", format!("{:.2}", res.forces.fr_n), format!("{:.2}", res.forces.fr_n), "N");
    push_pair(&mut s, "作用力", "轴向力 Fa", format!("{:.2}", res.forces.fa_n), format!("{:.2}", res.forces.fa_n), "N");
    push_pair(&mut s, "作用力", "法向力 Fn", format!("{:.2}", res.forces.fn_n), format!("{:.2}", res.forces.fn_n), "N");
    s
}
