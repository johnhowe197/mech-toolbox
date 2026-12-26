import React, { useState } from "react";
import { ArrowRight } from "lucide-react";
import type {
  AccuracyInput,
  AccuracyStandard,
  ForceInputMode,
  GearCalcResponse,
  GearInput,
  HelixHand,
  MeshType,
  RotationDir,
  ShiftMode,
  ToothThicknessCode,
  ToothToleranceCode,
} from "../types";
import {
  AlertList,
  DataTable,
  FieldRow,
  KpiGrid,
  NumInput,
  ParamGroup,
  RangeField,
  ReportPanel,
  RequiredLegend,
  ResizableSplit,
  SectionCard,
  SegmentedControl,
  SelectInput,
  StatusPill,
  SubTabBar,
} from "../components/UiKit";
import { GearMeshDiagram } from "../components/Diagrams";

type GearTab = "all" | "geom" | "meas" | "acc" | "force" | "report";

const STD_MODS = [0.5, 0.75, 1, 1.25, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10, 12, 16, 20];
const ES_CODES: { value: ToothThicknessCode; label: string }[] = [
  { value: "C", label: "C (+1·fpt)" }, { value: "D", label: "D (0)" },
  { value: "E", label: "E (-2·fpt)" }, { value: "F", label: "F (-4·fpt)" },
  { value: "G", label: "G (-6·fpt)" }, { value: "H", label: "H (-8·fpt)" },
  { value: "J", label: "J (-10·fpt)" }, { value: "K", label: "K (-12·fpt)" },
  { value: "L", label: "L (-16·fpt)" }, { value: "M", label: "M (-20·fpt)" },
  { value: "N", label: "N (-25·fpt)" }, { value: "P", label: "P (-32·fpt)" },
  { value: "R", label: "R (-40·fpt)" }, { value: "S", label: "S (-50·fpt)" },
];

export function GearView({
  input,
  accInput,
  onChangeInput,
  onChangeAcc,
  calc,
  error,
  dark,
  onForwardPinion,
  onForwardGear,
  onSaveFile,
  onToast,
}: {
  input: GearInput;
  accInput: AccuracyInput;
  onChangeInput: (v: GearInput) => void;
  onChangeAcc: (v: AccuracyInput) => void;
  calc: GearCalcResponse | null;
  error: string | null;
  dark: boolean;
  onForwardPinion: () => void;
  onForwardGear: () => void;
  onSaveFile: (name: string, ext: string, content: string) => void;
  onToast: (msg: string) => void;
}) {
  const [tab, setTab] = useState<GearTab>("all");
  const accent = dark ? "#60a5fa" : "#2563eb";
  const is88 = accInput.standard === "Gb10095_1988";

  const setIn = <K extends keyof GearInput>(k: K, v: GearInput[K]) =>
    onChangeInput({ ...input, [k]: v });
  const setAcc = <K extends keyof AccuracyInput>(k: K, v: AccuracyInput[K]) =>
    onChangeAcc({ ...accInput, [k]: v });

  const tabs: { id: GearTab; label: string }[] = [
    { id: "all", label: "全部总览" },
    { id: "geom", label: "几何总览" },
    { id: "meas", label: "测量与修形" },
    { id: "acc", label: is88 ? "精度公差 (GB 10095-88)" : "精度公差 (GB/T 10095.1-2022)" },
    { id: "force", label: "作用力与啮合图" },
    { id: "report", label: "计算报告与导出" },
  ];

  const renderGeom = (c: GearCalcResponse) => {
    const r = c.result;
    return (
      <div className="space-y-4">
        <KpiGrid
          accentColor={accent}
          items={[
            { label: "实际中心距 a'", value: `${r.a_prime.toFixed(3)} mm`, sub: `标准 a = ${r.a_std.toFixed(3)} mm` },
            { label: "传动比 u", value: r.ratio_u.toFixed(4), sub: `${r.g1.z} / ${r.g2.z} 齿` },
            { label: "端面啮合角 α't", value: `${r.alpha_wt_deg.toFixed(3)}°`, sub: `αt = ${r.alpha_t_deg.toFixed(3)}°` },
            { label: "总重合度 εγ", value: r.eps_gamma.toFixed(3), sub: `εα=${r.eps_alpha.toFixed(2)}  εβ=${r.eps_beta.toFixed(2)}` },
            { label: is88 ? "精度代号 (88版)" : "精度代号 (2022版)", value: c.acc.designation.split(" ")[0], sub: `±fa = ±${c.acc.fa_center_um.toFixed(0)} µm` },
          ]}
        />
        <AlertList items={r.warnings} />
        <SectionCard title="齿轮副啮合与齿距参数" accentColor={accent}>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-x-8 gap-y-1.5 text-[12.5px]">
            {[
              ["端面模数 mt", `${r.mt.toFixed(4)} mm`, "基圆螺旋角 βb", `${r.beta_b_deg.toFixed(4)}°`],
              ["法面齿距 pn", `${r.pn.toFixed(4)} mm`, "端面齿距 pt", `${r.pt.toFixed(4)} mm`],
              ["法面基节 pbn", `${r.pbn.toFixed(4)} mm`, "端面基节 pbt", `${r.pbt.toFixed(4)} mm`],
              ["总变位系数 xΣ", `${r.x_sum >= 0 ? "+" : ""}${r.x_sum.toFixed(4)}`, "中心距变动系数 y", `${r.y >= 0 ? "+" : ""}${r.y.toFixed(4)}`],
              ["齿顶高变动系数 Δy", `${r.delta_y >= 0 ? "+" : ""}${r.delta_y.toFixed(4)}`, "有效啮合齿宽 b_eff", `${r.b_eff.toFixed(2)} mm`],
              ["顶隙 c1 (小顶-大根)", `${r.clearance_1.toFixed(4)} mm`, "顶隙 c2 (大顶-小根)", `${r.clearance_2.toFixed(4)} mm`],
            ].map(([k1, v1, k2, v2], i) => (
              <React.Fragment key={i}>
                <div className="flex justify-between py-1 border-b border-[var(--border-hairline)]/60">
                  <span className="text-[var(--ink-secondary)]">{k1}</span>
                  <span className="num font-mono font-medium">{v1}</span>
                </div>
                <div className="flex justify-between py-1 border-b border-[var(--border-hairline)]/60">
                  <span className="text-[var(--ink-secondary)]">{k2}</span>
                  <span className="num font-mono font-medium">{v2}</span>
                </div>
              </React.Fragment>
            ))}
          </div>
        </SectionCard>

        <SectionCard title="小齿轮 / 大齿轮几何尺寸对照" accentColor={accent}>
          <DataTable
            headers={["参数名称", `小齿轮 (z1=${r.g1.z})`, `大齿轮 (z2=${r.g2.z})`, "单位 / 说明"]}
            rows={[
              ["变位系数 x", `${r.g1.x >= 0 ? "+" : ""}${r.g1.x.toFixed(4)}`, `${r.g2.x >= 0 ? "+" : ""}${r.g2.x.toFixed(4)}`, "无量纲"],
              ["齿宽 b", r.g1.b.toFixed(2), r.g2.b.toFixed(2), "mm"],
              ["分度圆直径 d", r.g1.d.toFixed(4), r.g2.d.toFixed(4), "mm"],
              ["基圆直径 db", r.g1.db.toFixed(4), r.g2.db.toFixed(4), "mm"],
              ["节圆直径 d'", r.g1.dw.toFixed(4), r.g2.dw.toFixed(4), "mm"],
              ["齿顶圆直径 da", r.g1.da.toFixed(4), r.g2.da.toFixed(4), "mm"],
              ["齿根圆直径 df", r.g1.df.toFixed(4), r.g2.df.toFixed(4), "mm"],
              ["齿顶高 ha / 齿根高 hf", `${r.g1.ha.toFixed(3)} / ${r.g1.hf.toFixed(3)}`, `${r.g2.ha.toFixed(3)} / ${r.g2.hf.toFixed(3)}`, "mm"],
              ["全齿高 h", r.g1.h.toFixed(4), r.g2.h.toFixed(4), "mm"],
              ["当量齿数 zv", r.g1.zv.toFixed(2), r.g2.zv.toFixed(2), "斜齿按 cos³β 折算"],
              ["不根切最小变位 xmin", r.g1.x_min.toFixed(4), r.g2.x_min.toFixed(4), "x < xmin 易根切"],
              ["分度圆法面齿厚 sn", r.g1.sn.toFixed(4), r.g2.sn.toFixed(4), "mm"],
              ["齿顶圆法面齿厚 san", r.g1.s_an.toFixed(4), r.g2.s_an.toFixed(4), "mm（建议 ≥ 0.25·mn）"],
              ["最大滑动率 η", r.g1.max_sliding_ratio.toFixed(3), r.g2.max_sliding_ratio.toFixed(3), "负值受压侧"],
            ]}
          />
        </SectionCard>
      </div>
    );
  };

  const renderMeas = (c: GearCalcResponse) => {
    const r = c.result;
    return (
      <div className="space-y-4">
        <SectionCard title="自定义测量跨测齿数 k 与量棒直径 dp" accentColor={accent}>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3 text-[12.5px]">
            <div className="flex flex-wrap items-center gap-3">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={input.custom_k1 !== null}
                  onChange={(e) => setIn("custom_k1", e.target.checked ? r.g1.k : null)}
                />
                <span>自定义 k1</span>
              </label>
              {input.custom_k1 !== null && (
                <NumInput value={input.custom_k1} min={1} max={input.z1 - 1} step={1} integer width="w-16" onChange={(v) => setIn("custom_k1", v)} />
              )}
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={input.custom_pin_d1 !== null}
                  onChange={(e) => setIn("custom_pin_d1", e.target.checked ? r.g1.pin_d_rec : null)}
                />
                <span>自定义 dp1</span>
              </label>
              {input.custom_pin_d1 !== null && (
                <NumInput value={input.custom_pin_d1} min={0.5} max={80} step={0.05} width="w-20" onChange={(v) => setIn("custom_pin_d1", v)} />
              )}
            </div>
            <div className="flex flex-wrap items-center gap-3">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={input.custom_k2 !== null}
                  onChange={(e) => setIn("custom_k2", e.target.checked ? r.g2.k : null)}
                />
                <span>自定义 k2</span>
              </label>
              {input.custom_k2 !== null && (
                <NumInput value={input.custom_k2} min={1} max={input.z2 - 1} step={1} integer width="w-16" onChange={(v) => setIn("custom_k2", v)} />
              )}
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={input.custom_pin_d2 !== null}
                  onChange={(e) => setIn("custom_pin_d2", e.target.checked ? r.g2.pin_d_rec : null)}
                />
                <span>自定义 dp2</span>
              </label>
              {input.custom_pin_d2 !== null && (
                <NumInput value={input.custom_pin_d2} min={0.5} max={80} step={0.05} width="w-20" onChange={(v) => setIn("custom_pin_d2", v)} />
              )}
            </div>
          </div>
        </SectionCard>

        <SectionCard title="公法线、弦齿厚、量棒距与修形参考" accentColor={accent}>
          <DataTable
            headers={["测量项目", `小齿轮 (z1=${r.g1.z})`, `大齿轮 (z2=${r.g2.z})`, "单位 / 说明"]}
            rows={[
              ["跨测齿数 k", String(r.g1.k), String(r.g2.k), "齿"],
              ["公法线理论值 Wk", r.g1.wk.toFixed(4), r.g2.wk.toFixed(4), "mm"],
              ["公法线参考 (k-1 / k+1)", `${r.g1.wk_prev?.toFixed(3) ?? "—"} / ${r.g1.wk_next.toFixed(3)}`, `${r.g2.wk_prev?.toFixed(3) ?? "—"} / ${r.g2.wk_next.toFixed(3)}`, "mm"],
              ["推荐量棒直径 dp (实际)", `${r.g1.pin_d.toFixed(3)} (推 ${r.g1.pin_d_rec.toFixed(3)})`, `${r.g2.pin_d.toFixed(3)} (推 ${r.g2.pin_d_rec.toFixed(3)})`, "mm"],
              ["跨棒距 / 棒间距 M", r.g1.over_pins_m.toFixed(4), r.g2.over_pins_m.toFixed(4), "mm（奇偶齿已区分）"],
              ["量棒中心圆直径 dM", r.g1.pin_center_d.toFixed(4), r.g2.pin_center_d.toFixed(4), "mm"],
              ["分度圆弦齿厚 sc / 弦齿高 hc", `${r.g1.sc.toFixed(4)} / ${r.g1.hc.toFixed(4)}`, `${r.g2.sc.toFixed(4)} / ${r.g2.hc.toFixed(4)}`, "mm"],
              ["固定弦齿厚 s̄c / 弦齿高 h̄c", `${r.g1.s_bar_c.toFixed(4)} / ${r.g1.h_bar_c.toFixed(4)}`, `${r.g2.s_bar_c.toFixed(4)} / ${r.g2.h_bar_c.toFixed(4)}`, "mm"],
              ["齿顶修缘量 / 修缘高度", `${r.g1.tip_relief_um.toFixed(1)} µm / ${r.g1.tip_relief_height.toFixed(2)} mm`, `${r.g2.tip_relief_um.toFixed(1)} µm / ${r.g2.tip_relief_height.toFixed(2)} mm`, "经验参考"],
            ]}
          />
        </SectionCard>
      </div>
    );
  };

  const renderAcc = (c: GearCalcResponse) => {
    const a = c.acc;
    const rows = is88
      ? [
          ["齿距累积总公差 Fp (第I组)", a.g1.fp_cum_um.toFixed(1), a.g2.fp_cum_um.toFixed(1), "µm（GB 10095-88 表1）"],
          ["齿圈径向跳动公差 Fr (第I组)", a.g1.fr_um.toFixed(1), a.g2.fr_um.toFixed(1), "µm（表2）"],
          ["公法线长度变动公差 Fw (第I组)", a.g1.fw_um.toFixed(1), a.g2.fw_um.toFixed(1), "µm（表C1）"],
          ["齿距极限偏差 ±fpt (第II组)", `±${a.g1.fpt_um.toFixed(1)}`, `±${a.g2.fpt_um.toFixed(1)}`, "µm（表5）"],
          ["基节极限偏差 ±fpb (第II组)", `±${a.g1.fpb_um.toFixed(1)}`, `±${a.g2.fpb_um.toFixed(1)}`, "µm（表6）"],
          ["齿形公差 ff (第II组)", a.g1.ff_um.toFixed(1), a.g2.ff_um.toFixed(1), "µm（表4）"],
          ["齿向公差 Fβ (第III组)", a.g1.f_beta_um.toFixed(1), a.g2.f_beta_um.toFixed(1), "µm（表7）"],
          ["中心距极限偏差 ±fa", `±${a.fa_center_um.toFixed(1)}`, `±${a.fa_center_um.toFixed(1)}`, "µm（表10）"],
          ["齿厚极限偏差 Ess / Esi", `${a.g1.ess_um.toFixed(1)} / ${a.g1.esi_um.toFixed(1)}`, `${a.g2.ess_um.toFixed(1)} / ${a.g2.esi_um.toFixed(1)}`, "µm（表11）"],
          ["公法线偏差 Ews / Ewi", `${a.g1.ews_um.toFixed(1)} / ${a.g1.ewi_um.toFixed(1)}`, `${a.g2.ews_um.toFixed(1)} / ${a.g2.ewi_um.toFixed(1)}`, "µm（含 cos αn）"],
        ]
      : [
          ["单个齿距偏差 ±fpT", `±${a.g1.fpt_um.toFixed(1)}`, `±${a.g2.fpt_um.toFixed(1)}`, "µm（ISO 1328-1）"],
          ["齿距累积总偏差 FpT", a.g1.fp_cum_um.toFixed(1), a.g2.fp_cum_um.toFixed(1), "µm"],
          ["相邻齿距差 fuT", a.g1.fu_um.toFixed(1), a.g2.fu_um.toFixed(1), "µm（附录 G）"],
          ["齿廓总偏差 FαT", a.g1.ff_um.toFixed(1), a.g2.ff_um.toFixed(1), "µm"],
          ["齿廓形状 / 倾斜 ffαT / ±fHαT", `${a.g1.ff_alpha_um.toFixed(1)} / ±${a.g1.fh_alpha_um.toFixed(1)}`, `${a.g2.ff_alpha_um.toFixed(1)} / ±${a.g2.fh_alpha_um.toFixed(1)}`, "µm"],
          ["螺旋线总偏差 FβT", a.g1.f_beta_um.toFixed(1), a.g2.f_beta_um.toFixed(1), "µm"],
          ["螺旋线形状 / 倾斜 ffβT / ±fHβT", `${a.g1.ff_beta_um.toFixed(1)} / ±${a.g1.fh_beta_um.toFixed(1)}`, `${a.g2.ff_beta_um.toFixed(1)} / ±${a.g2.fh_beta_um.toFixed(1)}`, "µm"],
          ["径向跳动 FrT (附录 B)", a.g1.fr_um.toFixed(1), a.g2.fr_um.toFixed(1), "µm（仅参考）"],
          ["齿厚偏差 Ess / Esi", `${a.g1.ess_um.toFixed(1)} / ${a.g1.esi_um.toFixed(1)}`, `${a.g2.ess_um.toFixed(1)} / ${a.g2.esi_um.toFixed(1)}`, "µm（直输侧隙）"],
          ["公法线偏差 Ews / Ewi", `${a.g1.ews_um.toFixed(1)} / ${a.g1.ewi_um.toFixed(1)}`, `${a.g2.ews_um.toFixed(1)} / ${a.g2.ewi_um.toFixed(1)}`, "µm"],
        ];

    return (
      <SectionCard
        title={is88 ? "齿轮精度公差（GB 10095-88）" : "齿轮精度公差（GB/T 10095.1—2022）"}
        subtitle={a.designation}
        accentColor={accent}
      >
        <p className="text-[12px] text-[var(--ink-muted)] mb-3">{a.note}</p>
        <DataTable headers={["公差项目", "小齿轮", "大齿轮", "单位 / 标准依据"]} rows={rows} />
      </SectionCard>
    );
  };

  const renderForceAndPlot = (c: GearCalcResponse) => {
    const f = c.result.forces;
    return (
      <div className="space-y-4">
        <SectionCard title="轮齿受力分析" accentColor={accent}>
          <DataTable
            headers={["受力参数", "数值", "单位 / 方向说明"]}
            rows={[
              ["传递功率 P", f.power_kw.toFixed(2), "kW"],
              ["转速 n1 / n2", `${f.speed_n1_rpm.toFixed(1)} / ${f.speed_n2_rpm.toFixed(1)}`, "r/min"],
              ["扭矩 T1 / T2", `${f.torque_t1_nm.toFixed(2)} / ${f.torque_t2_nm.toFixed(2)}`, "N·m"],
              ["节圆线速度 v", f.pitch_velocity_ms.toFixed(2), "m/s"],
              ["圆周力 Ft", f.ft_n.toFixed(1), "N"],
              ["径向力 Fr", f.fr_n.toFixed(1), "N"],
              ["轴向力 Fa", f.fa_n.toFixed(1), `N（小轮：${f.fa1_dir} / 大轮：${f.fa2_dir}）`],
              ["法向力 Fn", f.fn_n.toFixed(1), "N"],
            ]}
          />
        </SectionCard>
        {c.result.shaper_check && (
          <SectionCard
            title="内齿轮插齿刀校核结果"
            accentColor={accent}
            right={
              <div className="flex gap-1.5">
                <StatusPill label="顶隙" ok={c.result.shaper_check.tip_clearance_ok} />
                <StatusPill label="渐开线" ok={c.result.shaper_check.involute_interference_ok} />
                <StatusPill label="过渡曲线" ok={c.result.shaper_check.trochoid_interference_ok} />
              </div>
            }
          >
            <ul className="list-disc pl-5 text-[12.5px] space-y-1 text-[var(--ink-secondary)]">
              {c.result.shaper_check.notes.map((n, i) => (
                <li key={i}>{n}</li>
              ))}
            </ul>
          </SectionCard>
        )}
        <SectionCard title="齿轮副啮合简图（按真实比例）" accentColor={accent}>
          <GearMeshDiagram res={c.result} dark={dark} />
        </SectionCard>
      </div>
    );
  };

  return (
    <ResizableSplit
      sidebar={
        <>
        <RequiredLegend />

        <ParamGroup title="基本几何参数" accentClass="bg-blue-600">
          <SegmentedControl<MeshType>
            required
            value={input.mesh_type}
            onChange={(v) => setIn("mesh_type", v)}
            options={[
              { value: "External", label: "外啮合" },
              { value: "Internal", label: "内啮合" },
            ]}
          />
          <FieldRow label="法面模数 mn (mm)" required>
            <NumInput value={input.mn} min={0.2} max={50} step={0.25} required width="w-24" onChange={(v) => setIn("mn", v)} />
            <SelectInput
              value={String(input.mn)}
              width="w-20"
              onChange={(v) => setIn("mn", parseFloat(v))}
              options={[
                ...(STD_MODS.includes(input.mn) ? [] : [{ value: String(input.mn), label: "自定" }]),
                ...STD_MODS.map((m) => ({ value: String(m), label: String(m) })),
              ]}
            />
          </FieldRow>
          <FieldRow label="小齿轮齿数 z1" required>
            <NumInput value={input.z1} min={5} max={500} step={1} integer required onChange={(v) => setIn("z1", v)} />
          </FieldRow>
          <FieldRow label="大齿轮齿数 z2" required>
            <NumInput value={input.z2} min={5} max={1000} step={1} integer required onChange={(v) => setIn("z2", v)} />
          </FieldRow>
          <FieldRow label="法面压力角 αn (°)">
            <NumInput value={input.alpha_n_deg} min={10} max={35} step={0.5} onChange={(v) => setIn("alpha_n_deg", v)} />
          </FieldRow>
          <FieldRow label="螺旋角 β (°)" required>
            <NumInput value={input.beta_deg} min={0} max={45} step={0.5} required onChange={(v) => setIn("beta_deg", v)} />
          </FieldRow>
          <FieldRow label="齿顶高系数 ha*">
            <NumInput value={input.ha_star} min={0.4} max={1.5} step={0.05} onChange={(v) => setIn("ha_star", v)} />
          </FieldRow>
          <FieldRow label="顶隙系数 c*">
            <NumInput value={input.c_star} min={0.1} max={0.5} step={0.05} onChange={(v) => setIn("c_star", v)} />
          </FieldRow>
          <FieldRow label="小齿轮齿宽 b1 (mm)" required>
            <NumInput value={input.b1} min={1} max={1000} step={1} required onChange={(v) => setIn("b1", v)} />
          </FieldRow>
          <FieldRow label="大齿轮齿宽 b2 (mm)" required>
            <NumInput value={input.b2} min={1} max={1000} step={1} required onChange={(v) => setIn("b2", v)} />
          </FieldRow>
        </ParamGroup>

        <ParamGroup title="变位与中心距模式" accentClass="bg-blue-600">
          <SegmentedControl<ShiftMode>
            value={input.shift_mode}
            onChange={(v) => setIn("shift_mode", v)}
            options={[
              { value: "ByShift", label: "按变位系数 x1, x2" },
              { value: "ByCenterDist", label: "按目标中心距 a'" },
            ]}
          />
          <FieldRow label="小齿轮变位 x1">
            <NumInput value={input.x1} min={-1} max={2} step={0.05} onChange={(v) => setIn("x1", v)} />
          </FieldRow>
          {input.shift_mode === "ByShift" ? (
            <FieldRow label="大齿轮变位 x2">
              <NumInput value={input.x2} min={-1} max={2} step={0.05} onChange={(v) => setIn("x2", v)} />
            </FieldRow>
          ) : (
            <FieldRow label="目标中心距 a' (mm)" required>
              <NumInput value={input.target_center_dist} min={5} max={5000} step={0.5} required onChange={(v) => setIn("target_center_dist", v)} />
            </FieldRow>
          )}
        </ParamGroup>

        <ParamGroup title="精度标准与等级" accentClass="bg-blue-600">
          <SegmentedControl<AccuracyStandard>
            required
            value={accInput.standard}
            onChange={(v) => setAcc("standard", v)}
            options={[
              { value: "Gb10095_1988", label: "GB 10095-88" },
              { value: "Gb10095_2022", label: "GB/T 10095.1-2022" },
            ]}
          />
          <RangeField label="第 I 组 (运动准确性)" value={accInput.grade_g1} min={1} max={12} required onChange={(v) => setAcc("grade_g1", v)} />
          <RangeField label="第 II 组 (传动平稳性)" value={accInput.grade_g2} min={1} max={12} required onChange={(v) => setAcc("grade_g2", v)} />
          <RangeField label="第 III 组 (载荷均匀性)" value={accInput.grade_g3} min={1} max={12} required onChange={(v) => setAcc("grade_g3", v)} />
          {is88 && (
            <>
              <RangeField label="中心距偏差 ±fa 等级" value={accInput.grade_fa} min={1} max={12} onChange={(v) => setAcc("grade_fa", v)} />
              <FieldRow label="齿厚上偏差代号" required>
                <SelectInput<ToothThicknessCode> value={accInput.tooth_thickness_code} required width="w-44" options={ES_CODES} onChange={(v) => setAcc("tooth_thickness_code", v)} />
              </FieldRow>
              <FieldRow label="齿厚下偏差代号" required>
                <SelectInput<ToothToleranceCode> value={accInput.tooth_tol_code} required width="w-44" options={ES_CODES} onChange={(v) => setAcc("tooth_tol_code", v)} />
              </FieldRow>
            </>
          )}
          <label className="flex items-center gap-2 text-[12px] pt-1 cursor-pointer text-[var(--ink-secondary)]">
            <input
              type="checkbox"
              checked={accInput.manual_tooth_es || !is88}
              disabled={!is88}
              onChange={(e) => setAcc("manual_tooth_es", e.target.checked)}
            />
            <span>{is88 ? "手动指定齿厚偏差 (µm)" : "2022 新标直输齿厚偏差 (µm)"}</span>
          </label>
          {(accInput.manual_tooth_es || !is88) && (
            <div className="grid grid-cols-2 gap-2 pt-1">
              <FieldRow label="Ess1"><NumInput value={accInput.manual_ess1_um} step={5} width="w-20" onChange={(v) => setAcc("manual_ess1_um", v)} /></FieldRow>
              <FieldRow label="Esi1"><NumInput value={accInput.manual_esi1_um} step={5} width="w-20" onChange={(v) => setAcc("manual_esi1_um", v)} /></FieldRow>
              <FieldRow label="Ess2"><NumInput value={accInput.manual_ess2_um} step={5} width="w-20" onChange={(v) => setAcc("manual_ess2_um", v)} /></FieldRow>
              <FieldRow label="Esi2"><NumInput value={accInput.manual_esi2_um} step={5} width="w-20" onChange={(v) => setAcc("manual_esi2_um", v)} /></FieldRow>
            </div>
          )}
        </ParamGroup>

        <ParamGroup title="工况与轮齿作用力" accentClass="bg-blue-600">
          <SegmentedControl<ForceInputMode>
            value={input.force_mode}
            onChange={(v) => setIn("force_mode", v)}
            options={[
              { value: "PowerSpeed", label: "功率 / 转速" },
              { value: "TorqueSpeed", label: "扭矩 / 转速" },
            ]}
          />
          {input.force_mode === "PowerSpeed" ? (
            <FieldRow label="传递功率 P (kW)">
              <NumInput value={input.power_kw} min={0} max={100000} step={1} onChange={(v) => setIn("power_kw", v)} />
            </FieldRow>
          ) : (
            <FieldRow label="小轮扭矩 T1 (N·m)">
              <NumInput value={input.torque_t1_nm} min={0} max={1000000} step={10} onChange={(v) => setIn("torque_t1_nm", v)} />
            </FieldRow>
          )}
          <FieldRow label="小轮转速 n1 (rpm)">
            <NumInput value={input.speed_n1_rpm} min={1} max={100000} step={50} onChange={(v) => setIn("speed_n1_rpm", v)} />
          </FieldRow>
          <FieldRow label="小轮旋向 / 转向">
            <SelectInput<HelixHand> value={input.helix_hand_1} width="w-20" options={[{ value: "Right", label: "右旋" }, { value: "Left", label: "左旋" }]} onChange={(v) => setIn("helix_hand_1", v)} />
            <SelectInput<RotationDir> value={input.rotation_1} width="w-22" options={[{ value: "CW", label: "顺时针" }, { value: "CCW", label: "逆时针" }]} onChange={(v) => setIn("rotation_1", v)} />
          </FieldRow>
        </ParamGroup>

        {input.mesh_type === "Internal" && (
          <ParamGroup title="内齿轮插齿刀校核" accentClass="bg-blue-600">
            <label className="flex items-center gap-2 text-[12.5px] cursor-pointer">
              <input
                type="checkbox"
                checked={input.shaper.enabled}
                onChange={(e) => setIn("shaper", { ...input.shaper, enabled: e.target.checked })}
              />
              <span>启用插齿刀干涉校核</span>
            </label>
            {input.shaper.enabled && (
              <>
                <FieldRow label="插齿刀齿数 z0"><NumInput value={input.shaper.z0} min={8} max={200} step={1} integer onChange={(v) => setIn("shaper", { ...input.shaper, z0: v })} /></FieldRow>
                <FieldRow label="插齿刀变位 x0"><NumInput value={input.shaper.x0} min={-0.5} max={1} step={0.05} onChange={(v) => setIn("shaper", { ...input.shaper, x0: v })} /></FieldRow>
              </>
            )}
          </ParamGroup>
        )}
        </>
      }
    >
        <SubTabBar
          tabs={tabs}
          active={tab}
          onChange={setTab}
          accentColor={accent}
          rightActions={
            <>
              <button
                type="button"
                onClick={onForwardPinion}
                className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-[12px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] border border-[var(--border-hairline)] text-[var(--ink-primary)] cursor-pointer transition-colors"
              >
                <ArrowRight className="w-3.5 h-3.5 text-blue-500" />
                小齿轮带入公法线
              </button>
              <button
                type="button"
                onClick={onForwardGear}
                className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-[12px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] border border-[var(--border-hairline)] text-[var(--ink-primary)] cursor-pointer transition-colors"
              >
                <ArrowRight className="w-3.5 h-3.5 text-blue-500" />
                大齿轮带入公法线
              </button>
            </>
          }
        />

        {error && (
          <div className="p-4 rounded-xl border border-rose-200 bg-rose-50 text-rose-800 text-[13px] mb-4">
            计算参数错误：{error}
          </div>
        )}

        {calc && (
          <div className="space-y-5">
            {tab === "all" && (
              <>
                {renderGeom(calc)}
                {renderMeas(calc)}
                {renderAcc(calc)}
                {renderForceAndPlot(calc)}
                <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="渐开线圆柱齿轮计算报告" onSaveFile={onSaveFile} onToast={onToast} />
              </>
            )}
            {tab === "geom" && renderGeom(calc)}
            {tab === "meas" && renderMeas(calc)}
            {tab === "acc" && renderAcc(calc)}
            {tab === "force" && renderForceAndPlot(calc)}
            {tab === "report" && (
              <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="渐开线圆柱齿轮计算报告" onSaveFile={onSaveFile} onToast={onToast} />
            )}
          </div>
        )}
    </ResizableSplit>
  );
}
