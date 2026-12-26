//! DIN 5480-1:2006-03 花键计算报告 (TXT / CSV) 生成。

use crate::din5480::calc::{Din5480Result, DinPartType};
use crate::ui_common::{fmt_banner, fmt_kv};

pub fn generate_text_report(res: &Din5480Result) -> String {
    let mut s = String::with_capacity(2560);
    const KV_W: usize = 26;
    s.push_str(&fmt_banner("DIN 5480-1:2006-03 渐开线花键精密计算报告", 66));

    s.push_str("【基本信息】\n");
    s.push_str(&fmt_kv("标准标记:", KV_W, &res.designation));
    s.push_str(&fmt_kv("类型 / 工艺:", KV_W, &format!("{} / {}", res.part_type.label(), res.process.label())));
    s.push_str(&fmt_kv("公差带:", KV_W, &res.tol_zone_str));
    s.push_str(&fmt_kv("模数 m / 端面 mt:", KV_W, &format!("{:.4} / {:.4} mm", res.m, res.mt)));
    s.push_str(&fmt_kv("齿数 z:", KV_W, &format!("{}", res.z)));
    s.push_str(&fmt_kv("压力角 α / 端面 αt:", KV_W, &format!("{:.2}° / {:.4}°", res.alpha_deg, res.alpha_t_deg)));
    s.push_str(&fmt_kv("参考圆 dB:", KV_W, &format!("{:.3} mm", res.d_ref)));
    s.push_str(&fmt_kv("变位系数 x / x·m:", KV_W, &format!("{:+.5} / {:+.4} mm", res.x, res.xm)));
    s.push('\n');

    s.push_str("【一、主要几何尺寸（表 3 & 表 4，严格含变位量）】\n");
    s.push_str(&fmt_kv("分度圆直径 d:", KV_W, &format!("{:.4} mm", res.d)));
    s.push_str(&fmt_kv("基圆直径 db:", KV_W, &format!("{:.4} mm", res.db)));
    s.push_str(&fmt_kv("齿顶圆直径 da:", KV_W, &format!("{:.4} mm", res.da)));
    s.push_str(&fmt_kv("当前工艺齿根圆 df:", KV_W, &format!("{:.4} mm", res.df)));
    s.push_str(&fmt_kv(
        "理论齿根圆 / 表5偏差:",
        KV_W,
        &format!("{:.4} mm / {:+.2} mm (hfP=0.55m)", res.df_theo, res.adf_mm),
    ));
    s.push_str(&fmt_kv(
        "渐开线终止圆 dFf:",
        KV_W,
        &format!("{:.4} mm (最小齿形间隙 cFmin={:.0} µm)", res.dff, res.cf_min_um),
    ));
    s.push_str(&fmt_kv("齿顶高 ha / 齿根高 hf:", KV_W, &format!("{:.4} / {:.4} mm", res.ha, res.hf)));
    s.push_str(&fmt_kv("全齿高 h:", KV_W, &format!("{:.4} mm", res.h)));
    s.push_str(&fmt_kv(
        "齿根圆角 ρF / 裕度 cFP:",
        KV_W,
        &format!("{:.2} / {:.3} mm", res.rho_f_mm, res.c_fp_mm),
    ));
    s.push_str(&fmt_kv("推荐径向跳动 Fr:", KV_W, &format!("{:.0} µm", res.fr_rec_um)));
    s.push('\n');

    s.push_str("【二、公差与齿厚/槽宽极限（表 6 & 表 7 官方查表）】\n");
    let dev_label = if res.part_type == DinPartType::Internal {
        "基本偏差 Ae:"
    } else {
        "基本偏差 As:"
    };
    s.push_str(&fmt_kv(dev_label, KV_W, &format!("{:+.1} µm", res.es_basic_um)));
    s.push_str(&fmt_kv(
        "TG / Tact / Teff:",
        KV_W,
        &format!("{:.1} / {:.1} / {:.1} µm", res.tg_um, res.t_act_um, res.t_eff_um),
    ));
    if res.part_type == DinPartType::Internal {
        s.push_str(&fmt_kv("作用最小 evmin:", KV_W, &format!("{:.4} mm", res.v_limit)));
        s.push_str(&fmt_kv("实际基准 emin:", KV_W, &format!("{:.4} mm", res.act_ref)));
        s.push_str(&fmt_kv("实际最大 emax:", KV_W, &format!("{:.4} mm", res.act_extreme)));
    } else {
        s.push_str(&fmt_kv("作用最大 svmax:", KV_W, &format!("{:.4} mm", res.v_limit)));
        s.push_str(&fmt_kv("实际基准 smax:", KV_W, &format!("{:.4} mm", res.act_ref)));
        s.push_str(&fmt_kv("实际最小 smin:", KV_W, &format!("{:.4} mm", res.act_extreme)));
    }
    s.push_str(&fmt_kv(
        "单项偏差推荐 (µm):",
        KV_W,
        &format!("fP={:.1} | FP={:.1} | Fα={:.1} | Fβ(L)={:.1}", res.fp_single_um, res.fp_cum_um, res.f_alpha_um, res.f_beta_um),
    ));
    s.push('\n');

    s.push_str("【三、公法线与量棒距测量（精确两端重算）】\n");
    s.push_str(&fmt_kv("跨测齿数 k:", KV_W, &format!("{}", res.k)));
    s.push_str(&fmt_kv(
        "公法线长度 Wk:",
        KV_W,
        &format!("基本 {:.4} | 极限 {:.4} ~ {:.4} mm ({:+.4} / {:+.4})", res.wk_basic, res.wk_min, res.wk_max, res.ewi_mm, res.ews_mm),
    ));
    let dm_src = if res.pin_d_is_official { "DIN 5480-2 官方" } else { "经验倍数" };
    s.push_str(&fmt_kv("量棒直径 DM:", KV_W, &format!("{:.3} mm (推荐 {:.3} mm, {dm_src})", res.pin_d, res.pin_d_rec)));
    if res.part_type == DinPartType::Internal {
        s.push_str(&fmt_kv(
            "棒间距 M2:",
            KV_W,
            &format!("M2minRef={:.4} | M2max={:.4} mm (基本 {:.4})", res.m_min, res.m_max, res.m_basic),
        ));
    } else {
        s.push_str(&fmt_kv(
            "跨棒距 M1:",
            KV_W,
            &format!("M1min={:.4} | M1maxRef={:.4} mm (基本 {:.4})", res.m_min, res.m_max, res.m_basic),
        ));
    }
    s.push_str(&fmt_kv(
        "量棒中心圆 / 切点圆:",
        KV_W,
        &format!("dM={:.4} mm | dc={:.4} mm | αM={:.3}°", res.pin_center_d, res.contact_d, res.alpha_m_deg),
    ));
    s.push_str(&fmt_kv(
        "偏差换算系数 A*M / A*Wk:",
        KV_W,
        &format!("A*M={:.2} | A*Wk=0.866 (DIN 5480-2)", res.a_star_m),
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
    s.push_str(&format!("当前工艺齿根圆 df,{:.4},mm\n", res.df));
    s.push_str(&format!("理论齿根圆 df(0.55m),{:.4},mm\n", res.df_theo));
    s.push_str(&format!("表5齿根圆偏差 Adf,{:+.3},mm\n", res.adf_mm));
    s.push_str(&format!("齿根圆角半径 ρF,{:.2},mm\n", res.rho_f_mm));
    s.push_str(&format!("渐开线终止圆 dFf,{:.4},mm\n", res.dff));
    s.push_str(&format!("TG,{:.1},µm\n", res.tg_um));
    s.push_str(&format!("Tact,{:.1},µm\n", res.t_act_um));
    s.push_str(&format!("Teff,{:.1},µm\n", res.t_eff_um));
    s.push_str(&format!("量棒直径 DM,{:.3},mm\n", res.pin_d));
    s.push_str(&format!("量棒距最小 M_min,{:.4},mm\n", res.m_min));
    s.push_str(&format!("量棒距最大 M_max,{:.4},mm\n", res.m_max));
    s.push_str(&format!("量棒距偏差系数 A*M,{:.2},\n", res.a_star_m));
    s
}
