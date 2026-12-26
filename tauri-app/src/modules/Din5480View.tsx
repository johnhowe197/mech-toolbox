import React, { useState } from "react";
import { ArrowRight } from "lucide-react";
import type {
  Din5480CalcResponse,
  Din5480Input,
  DinExtZone,
  DinIntZone,
  DinPartType,
  DinProcess,
  DinShiftMode,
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
  SubTabBar,
} from "../components/UiKit";
import { SplineFitAnalysis, SplineSectionDiagram } from "../components/Diagrams";

type DinTab = "all" | "geom" | "meas" | "fit" | "report";
const DIN_MODS = [0.5, 0.6, 0.75, 0.8, 1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5, 6, 8, 10];
const EXT_ZONES: { value: DinExtZone; label: string }[] = [
  { value: "V", label: "v (+极大过盈)" }, { value: "U", label: "u (+大过盈)" },
  { value: "T", label: "t (+中过盈)" }, { value: "S", label: "s (+过盈)" },
  { value: "R", label: "r (+轻过盈)" }, { value: "P", label: "p (+微过盈)" },
  { value: "N", label: "n (+紧过渡)" }, { value: "M", label: "m (+过渡)" },
  { value: "K", label: "k (+小正偏)" }, { value: "J", label: "j (+微正偏)" },
  { value: "H", label: "h (0 基准)" }, { value: "G", label: "g (-微间隙)" },
  { value: "F", label: "f (-精密间隙)" }, { value: "E", label: "e (-常规间隙)" },
  { value: "D", label: "d (-较大间隙)" }, { value: "C", label: "c (-大间隙)" },
  { value: "B", label: "b (-极大间隙)" }, { value: "A", label: "a (-最大间隙)" },
];
const INT_ZONES: { value: DinIntZone; label: string }[] = [
  { value: "F", label: "F (较大正偏差)" }, { value: "G", label: "G (小正偏差)" },
  { value: "H", label: "H (标准零偏差)" }, { value: "J", label: "J (小负偏差)" },
  { value: "K", label: "K (负偏差)" }, { value: "M", label: "M (紧负偏差)" },
];

export function Din5480View({
  input,
  onChange,
  calc,
  error,
  dark,
  onForwardSpanPin,
  onOpenPart2Table,
  onSaveFile,
  onToast,
}: {
  input: Din5480Input;
  onChange: (v: Din5480Input) => void;
  calc: Din5480CalcResponse | null;
  error: string | null;
  dark: boolean;
  onForwardSpanPin: () => void;
  onOpenPart2Table: () => void;
  onSaveFile: (name: string, ext: string, content: string) => void;
  onToast: (msg: string) => void;
}) {
  const [tab, setTab] = useState<DinTab>("all");
  const accent = dark ? "#60a5fa" : "#2563eb";
  const setIn = <K extends keyof Din5480Input>(k: K, v: Din5480Input[K]) =>
    onChange({ ...input, [k]: v });

  const tabs: { id: DinTab; label: string }[] = [
    { id: "all", label: "全部总览" },
    { id: "geom", label: "几何与公差" },
    { id: "meas", label: "量棒与公法线" },
    { id: "fit", label: "配合分析与截面图" },
    { id: "report", label: "计算报告与导出" },
  ];

  const renderGeom = (c: Din5480CalcResponse) => {
    const r = c.result;
    const isInt = r.part_type === "Internal";
    return (
      <div className="space-y-4">
        <KpiGrid
          accentColor={accent}
          items={[
            { label: "分度圆 d / 基准圆 dB", value: `${r.d.toFixed(2)} / ${r.d_ref.toFixed(0)}`, sub: `x = ${r.x >= 0 ? "+" : ""}${r.x.toFixed(4)}` },
            { label: "齿顶 da / 工艺齿根 df", value: `${r.da.toFixed(2)} / ${r.df.toFixed(2)}`, sub: `理论 df=${r.df_theo.toFixed(2)} (${r.adf_mm >= 0 ? "+" : ""}${r.adf_mm.toFixed(2)})` },
            { label: "TG / Tact / Teff (µm)", value: `${r.tg_um.toFixed(0)}/${r.t_act_um.toFixed(0)}/${r.t_eff_um.toFixed(0)}`, sub: `${isInt ? "Ae" : "As"} = ${r.es_basic_um >= 0 ? "+" : ""}${r.es_basic_um.toFixed(0)} µm` },
            { label: isInt ? "棒间距 M2 (mm)" : "跨棒距 M1 (mm)", value: `${r.m_min.toFixed(3)}~${r.m_max.toFixed(3)}`, sub: `DM = ${r.pin_d.toFixed(3)} mm` },
            { label: "公法线 Wk (mm)", value: `${r.wk_min.toFixed(3)}~${r.wk_max.toFixed(3)}`, sub: `k = ${r.k} 齿` },
          ]}
        />
        <AlertList items={r.warnings.map((text) => ({ level: "Warn" as const, text }))} />

        <SectionCard
          title="DIN 5480-1:2006-03 官方标准标记"
          accentColor={accent}
          right={
            <button
              type="button"
              onClick={onOpenPart2Table}
              className="px-2.5 py-1 rounded-md text-[12px] font-medium bg-blue-50 text-blue-700 border border-blue-200 hover:bg-blue-100 dark:bg-blue-950/40 dark:text-blue-300 dark:border-blue-800 cursor-pointer transition-colors"
            >
              翻查 DIN 5480-2 全部 721 组规格
            </button>
          }
        >
          <div className="font-mono text-[16px] font-bold tracking-tight" style={{ color: accent }}>
            {r.designation}
          </div>
          <p className="text-[12px] text-[var(--ink-muted)] mt-1">
            严格按《DIN 5480-1:2006-03》表 3 / 4 / 5 / 6 / 7 / 8 与《DIN 5480-2:2005-11》全部 16 档模数 721 组官方规格核验。
          </p>
        </SectionCard>

        <SectionCard title="主要几何尺寸与官方公差极限" accentColor={accent}>
          <DataTable
            headers={["项目名称", "计算值", "单位", "标准来源 / 说明"]}
            rows={[
              ["变位系数 x / 变位量 x·m", `${r.x >= 0 ? "+" : ""}${r.x.toFixed(5)} / ${r.xm >= 0 ? "+" : ""}${r.xm.toFixed(4)}`, "mm", "表 3"],
              ["分度圆 d / 基圆 db", `${r.d.toFixed(4)} / ${r.db.toFixed(4)}`, "mm", "表 3"],
              ["齿顶圆 da / 当前工艺齿根圆 df", `${r.da.toFixed(4)} / ${r.df.toFixed(4)}`, "mm", "含变位及工艺 hfP"],
              [isInt ? "理论齿根圆 df2 (0.55m) / 偏差 Adf2" : "理论齿根圆 df1 (0.55m) / 偏差 Adf1", `${r.df_theo.toFixed(3)} / ${r.adf_mm >= 0 ? "+" : ""}${r.adf_mm.toFixed(2)}`, "mm", "DIN 5480-1 表 5 & 5480-2"],
              ["渐开线终止圆 dFf / cFmin", `${r.dff.toFixed(3)} / ${r.cf_min_um.toFixed(0)} µm`, "mm", "表 3 & 表 4"],
              ["齿顶高 ha / 齿根高 hf / 全齿高 h", `${r.ha.toFixed(3)} / ${r.hf.toFixed(3)} / ${r.h.toFixed(3)}`, "mm", "ha + hf = h"],
              ["齿根圆角 ρF / 齿形裕度 cFP / 跳动 Fr", `${r.rho_f_mm.toFixed(2)} / ${r.c_fp_mm.toFixed(3)} mm / ${r.fr_rec_um.toFixed(0)} µm`, "-", "表 3、表 8 & 5480-2 表 1"],
              ["基本齿厚/槽宽 (s1 = e2)", r.s_or_e_basic.toFixed(4), "mm", "表 3"],
              [isInt ? "基本偏差 Ae / 公差带" : "基本偏差 As / 公差带", `${r.es_basic_um >= 0 ? "+" : ""}${r.es_basic_um.toFixed(1)} µm (${r.tol_zone_str})`, "µm", input.manual_tol ? "手动覆盖" : "表 7 官方原表"],
              ["TG / Tact / Teff", `${r.tg_um.toFixed(1)} / ${r.t_act_um.toFixed(1)} / ${r.t_eff_um.toFixed(1)}`, "µm", "表 7 官方原表"],
              [isInt ? "作用最小 evmin" : "作用最大 svmax", r.v_limit.toFixed(4), "mm", "表 6（通端量规）"],
              [isInt ? "实际基准 emin" : "实际基准 smax", r.act_ref.toFixed(4), "mm", "表 6（基准极限）"],
              [isInt ? "实际最大 emax" : "实际最小 smin", r.act_extreme.toFixed(4), "mm", "表 6（止端/极限）"],
              ["单项推荐 fP / FP / Fα / Fβ(L)", `${r.fp_single_um.toFixed(1)} / ${r.fp_cum_um.toFixed(1)} / ${r.f_alpha_um.toFixed(1)} / ${r.f_beta_um.toFixed(1)}`, "µm", "表 7 追溯参考"],
            ]}
          />
        </SectionCard>
      </div>
    );
  };

  const renderMeas = (c: Din5480CalcResponse) => {
    const r = c.result;
    const isInt = r.part_type === "Internal";
    return (
      <SectionCard title="公法线与量棒距测量（精确两端反渐开线重算）" accentColor={accent}>
        <DataTable
          headers={["测量项目", "计算值", "单位", "说明"]}
          rows={[
            ["跨测齿数 k / 公法线基本 Wk", `${r.k} / ${r.wk_basic.toFixed(4)}`, "mm", "按 DIN 5480-2 V 圆选定 k"],
            ["公法线极限 (偏差)", `${r.wk_min.toFixed(4)} ~ ${r.wk_max.toFixed(4)} (${r.ewi_mm >= 0 ? "+" : ""}${r.ewi_mm.toFixed(4)} / ${r.ews_mm >= 0 ? "+" : ""}${r.ews_mm.toFixed(4)})`, "mm", "两端精确重算"],
            ["量棒直径 DM (推荐值)", `${r.pin_d.toFixed(3)} (${r.pin_d_rec.toFixed(3)})`, "mm", r.pin_d_is_official ? "DIN 5480-2 官方推荐" : "经验倍数推荐"],
            [isInt ? "棒间距 M2minRef ~ M2max" : "跨棒距 M1min ~ M1maxRef", `${r.m_min.toFixed(4)} ~ ${r.m_max.toFixed(4)} (基本 ${r.m_basic.toFixed(4)})`, "mm", "两端精确反渐开线重算"],
            ["中心圆 dM / 切点圆 dc", `${r.pin_center_d.toFixed(4)} / ${r.contact_d.toFixed(4)}`, "mm", r.contact_ok ? "切点有效" : "注意干涉"],
            ["量棒压力角 αM / 偏差系数 A*M", `${r.alpha_m_deg.toFixed(3)}° / ${r.a_star_m.toFixed(2)} (A*Wk=0.866)`, "-", "DIN 5480-2 换算系数"],
          ]}
        />
      </SectionCard>
    );
  };

  const renderFitAndPlot = (c: Din5480CalcResponse) => {
    const r = c.result;
    const isInt = r.part_type === "Internal";
    const fitData = isInt
      ? {
          nominal: r.s_or_e_basic,
          eVmin: r.v_limit,
          eMin: r.act_ref,
          eMax: r.act_extreme,
          sMin: r.mate_act_extreme,
          sMax: r.mate_act_ref,
          sVmax: r.mate_v_limit,
          intLabel: `内花键 ${r.tol_zone_str}`,
          extLabel: `外花键 ${r.mate_zone_str}`,
          actName: "T_act",
          effName: "T_eff",
        }
      : {
          nominal: r.s_or_e_basic,
          eVmin: r.mate_v_limit,
          eMin: r.mate_act_ref,
          eMax: r.mate_act_extreme,
          sMin: r.act_extreme,
          sMax: r.act_ref,
          sVmax: r.v_limit,
          intLabel: `内花键 ${r.mate_zone_str}`,
          extLabel: `外花键 ${r.tol_zone_str}`,
          actName: "T_act",
          effName: "T_eff",
        };
    return (
      <div className="space-y-4">
        <SectionCard
          title="配合分析：内外花键公差带与理论配合间隙"
          accentColor={accent}
          right={
            <div className="flex items-center gap-2 text-[12px]">
              <span className="text-[var(--ink-muted)]">
                {isInt ? "配对外花键(W)：" : "配对内花键(N)："}
              </span>
              <SelectInput
                width="w-18"
                value={String(input.mate_tol_grade)}
                onChange={(v) => setIn("mate_tol_grade", parseInt(v, 10))}
                options={[5, 6, 7, 8, 9, 10, 11, 12].map((g) => ({ value: String(g), label: `${g} 级` }))}
              />
              {isInt ? (
                <SelectInput<DinExtZone> width="w-28" value={input.mate_ext_zone} options={EXT_ZONES} onChange={(v) => setIn("mate_ext_zone", v)} />
              ) : (
                <SelectInput<DinIntZone> width="w-28" value={input.mate_int_zone} options={INT_ZONES} onChange={(v) => setIn("mate_int_zone", v)} />
              )}
            </div>
          }
        >
          <SplineFitAnalysis data={fitData} dark={dark} />
        </SectionCard>
        <SectionCard title="DIN 5480 单件齿廓截面简图（按真实比例）" accentColor={accent}>
          <div className="max-w-lg mx-auto">
            <SplineSectionDiagram
              title={`${r.designation} | d=${r.d.toFixed(2)} da=${r.da.toFixed(2)} df=${r.df.toFixed(2)}`}
              z={r.z}
              d={r.d}
              db={r.db}
              rOut={(isInt ? r.df : r.da) * 0.5}
              rIn={(isInt ? r.da : r.df) * 0.5}
              accent={accent}
              dark={dark}
            />
          </div>
        </SectionCard>
      </div>
    );
  };

  return (
    <ResizableSplit
      sidebar={
        <>
        <RequiredLegend />

        <ParamGroup title="DIN 5480-1:2006 基本参数" accentClass="bg-blue-600">
          <SegmentedControl<DinPartType>
            required
            value={input.part_type}
            onChange={(v) => setIn("part_type", v)}
            options={[
              { value: "External", label: "外花键 (W)" },
              { value: "Internal", label: "内花键 (N)" },
            ]}
          />
          <FieldRow label="加工工艺 (表 3)">
            <SelectInput<DinProcess>
              width="w-48"
              value={input.process}
              onChange={(v) => setIn("process", v)}
              options={[
                { value: "Broach", label: "拉刀 (hfP=0.55m)" },
                { value: "Hob", label: "滚刀 (hfP=0.60m)" },
                { value: "Shaper", label: "插齿刀 (hfP=0.65m)" },
                { value: "ColdRoll", label: "冷轧 (hfP=0.84m)" },
              ]}
            />
          </FieldRow>
          <FieldRow label="模数 m (mm)" required>
            <NumInput value={input.m} min={0.5} max={25} step={0.25} required width="w-24" onChange={(v) => setIn("m", v)} />
            <SelectInput
              value={String(input.m)}
              width="w-20"
              onChange={(v) => setIn("m", parseFloat(v))}
              options={[
                ...(DIN_MODS.includes(input.m) ? [] : [{ value: String(input.m), label: "自定" }]),
                ...DIN_MODS.map((m) => ({ value: String(m), label: String(m) })),
              ]}
            />
          </FieldRow>
          <FieldRow label="齿数 z" required>
            <NumInput value={input.z} min={6} max={200} step={1} integer required onChange={(v) => setIn("z", v)} />
          </FieldRow>
          <FieldRow label="压力角 α (°)"><NumInput value={input.alpha_deg} min={15} max={45} step={0.5} onChange={(v) => setIn("alpha_deg", v)} /></FieldRow>
          <FieldRow label="螺旋角 β (°)"><NumInput value={input.beta_deg} min={0} max={44} step={0.5} onChange={(v) => setIn("beta_deg", v)} /></FieldRow>
          <FieldRow label="齿顶高系数 ha*"><NumInput value={input.ha_star} min={0.25} max={1.2} step={0.05} onChange={(v) => setIn("ha_star", v)} /></FieldRow>
          <FieldRow label="配合长度 L (mm)"><NumInput value={input.fit_length} min={1} max={1000} step={5} onChange={(v) => setIn("fit_length", v)} /></FieldRow>
        </ParamGroup>

        <ParamGroup title="基准直径 dB 与变位系数" accentClass="bg-blue-600">
          <SegmentedControl<DinShiftMode>
            value={input.shift_mode}
            onChange={(v) => setIn("shift_mode", v)}
            options={[
              { value: "ByRefDiameter", label: "按基准圆 dB 反求" },
              { value: "ByShiftCoeff", label: "直接输入 x" },
            ]}
          />
          {input.shift_mode === "ByRefDiameter" ? (
            <FieldRow label="基准直径 dB (mm)" required>
              <NumInput value={input.d_ref} min={4} max={2000} step={1} required onChange={(v) => setIn("d_ref", v)} />
            </FieldRow>
          ) : (
            <FieldRow label="变位系数 x" required>
              <NumInput value={input.x_input} min={-0.5} max={1} step={0.05} required onChange={(v) => setIn("x_input", v)} />
            </FieldRow>
          )}
        </ParamGroup>

        <ParamGroup title="官方公差带与等级 (表 7)" accentClass="bg-blue-600">
          <RangeField label="公差等级 (5~12)" value={input.tol_grade} min={5} max={12} required onChange={(v) => setIn("tol_grade", v)} />
          {input.part_type === "External" ? (
            <FieldRow label="外花键偏差 (a~v)" required>
              <SelectInput<DinExtZone> required width="w-48" value={input.ext_zone} options={EXT_ZONES} onChange={(v) => setIn("ext_zone", v)} />
            </FieldRow>
          ) : (
            <FieldRow label="内花键偏差 (F~M)" required>
              <SelectInput<DinIntZone> required width="w-48" value={input.int_zone} options={INT_ZONES} onChange={(v) => setIn("int_zone", v)} />
            </FieldRow>
          )}
          <label className="flex items-center gap-2 text-[12px] cursor-pointer text-[var(--ink-secondary)]">
            <input type="checkbox" checked={input.manual_tol} onChange={(e) => setIn("manual_tol", e.target.checked)} />
            <span>手动覆盖基本偏差与 TG (µm)</span>
          </label>
          {input.manual_tol && (
            <div className="grid grid-cols-2 gap-2">
              <FieldRow label={input.part_type === "Internal" ? "Ae" : "As"}>
                <NumInput value={input.manual_es_um} step={2} width="w-16" onChange={(v) => setIn("manual_es_um", v)} />
              </FieldRow>
              <FieldRow label="TG">
                <NumInput value={input.manual_total_tol_um} min={0} step={5} width="w-16" onChange={(v) => setIn("manual_total_tol_um", v)} />
              </FieldRow>
            </div>
          )}
        </ParamGroup>

        <ParamGroup title="自定义测量参数" accentClass="bg-blue-600">
          <div className="space-y-2 text-[12px]">
            <div className="flex items-center justify-between">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input type="checkbox" checked={input.custom_k !== null} onChange={(e) => setIn("custom_k", e.target.checked ? calc?.result.k ?? 6 : null)} />
                <span>自定义跨测齿数 k</span>
              </label>
              {input.custom_k !== null && <NumInput value={input.custom_k} min={1} max={input.z - 1} step={1} integer width="w-20" onChange={(v) => setIn("custom_k", v)} />}
            </div>
            <div className="flex items-center justify-between">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input type="checkbox" checked={input.custom_pin_d !== null} onChange={(e) => setIn("custom_pin_d", e.target.checked ? calc?.result.pin_d_rec ?? 6.0 : null)} />
                <span>自定义量棒 DM (mm)</span>
              </label>
              {input.custom_pin_d !== null && <NumInput value={input.custom_pin_d} min={0.3} max={80} step={0.05} width="w-24" onChange={(v) => setIn("custom_pin_d", v)} />}
            </div>
          </div>
        </ParamGroup>
        </>
      }
    >
        <SubTabBar
          tabs={tabs}
          active={tab}
          onChange={setTab}
          accentColor={accent}
          rightActions={
            <button
              type="button"
              onClick={onForwardSpanPin}
              className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-[12px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] border border-[var(--border-hairline)] text-[var(--ink-primary)] cursor-pointer transition-colors"
            >
              <ArrowRight className="w-3.5 h-3.5 text-blue-500" />
              带入公法线与量棒距
            </button>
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
                {renderFitAndPlot(calc)}
                <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="DIN5480花键计算报告" onSaveFile={onSaveFile} onToast={onToast} />
              </>
            )}
            {tab === "geom" && renderGeom(calc)}
            {tab === "meas" && renderMeas(calc)}
            {tab === "fit" && renderFitAndPlot(calc)}
            {tab === "report" && (
              <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="DIN5480花键计算报告" onSaveFile={onSaveFile} onToast={onToast} />
            )}
          </div>
        )}
    </ResizableSplit>
  );
}
