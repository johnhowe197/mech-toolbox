import React, { useState } from "react";
import type {
  DeviationMode,
  GearKind,
  SpanPinCalcResponse,
  SpanPinInput,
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

type SpTab = "all" | "meas" | "rev" | "report";
const ES_CODES: ToothThicknessCode[] = ["C", "D", "E", "F", "G", "H", "J", "K", "L", "M", "N", "P", "R", "S"];

export function SpanPinView({
  input,
  onChange,
  calc,
  error,
  dark,
  onSaveFile,
  onToast,
}: {
  input: SpanPinInput;
  onChange: (v: SpanPinInput) => void;
  calc: SpanPinCalcResponse | null;
  error: string | null;
  dark: boolean;
  onSaveFile: (name: string, ext: string, content: string) => void;
  onToast: (msg: string) => void;
}) {
  const [tab, setTab] = useState<SpTab>("all");
  const accent = dark ? "#60a5fa" : "#2563eb";
  const setIn = <K extends keyof SpanPinInput>(k: K, v: SpanPinInput[K]) =>
    onChange({ ...input, [k]: v });

  const tabs: { id: SpTab; label: string }[] = [
    { id: "all", label: "全部总览" },
    { id: "meas", label: "公法线与量棒距" },
    { id: "rev", label: "实测反算" },
    { id: "report", label: "计算报告与导出" },
  ];

  const renderMeas = (c: SpanPinCalcResponse) => {
    const r = c.result;
    const isInt = r.kind === "Internal";
    return (
      <div className="space-y-4">
        <KpiGrid
          accentColor={accent}
          items={[
            { label: "跨测齿数 k / 理论 Wk", value: `${r.k} 齿 / ${r.wk_basic.toFixed(3)}`, sub: `d=${r.d.toFixed(2)} db=${r.db.toFixed(2)}` },
            { label: "公法线极限 Wk (mm)", value: `${r.wk_min.toFixed(3)}~${r.wk_max.toFixed(3)}`, sub: `Ewi=${r.ewi_mm >= 0 ? "+" : ""}${r.ewi_mm.toFixed(4)} / Ews=${r.ews_mm >= 0 ? "+" : ""}${r.ews_mm.toFixed(4)}` },
            { label: isInt ? "棒间距极限 M (mm)" : "跨棒距极限 M (mm)", value: `${r.m_min.toFixed(3)}~${r.m_max.toFixed(3)}`, sub: `理论 ${r.m_basic.toFixed(4)} | dp=${r.pin_d.toFixed(3)}` },
            { label: "齿厚极限偏差 (mm)", value: `${r.esi_mm >= 0 ? "+" : ""}${r.esi_mm.toFixed(4)}~${r.ess_mm >= 0 ? "+" : ""}${r.ess_mm.toFixed(4)}`, sub: `Ts = ${r.ts_um.toFixed(1)} µm` },
            { label: "量棒灵敏度 dM/ds", value: r.sens_k.toFixed(3), sub: `αM = ${r.alpha_m_deg.toFixed(2)}°` },
          ]}
        />
        {input.source_note && (
          <div className="px-3.5 py-2 rounded-lg bg-blue-50 border border-blue-200 text-blue-800 dark:bg-blue-950/40 dark:border-blue-800 dark:text-blue-200 text-[12px]">
            参数来源：{input.source_note}
          </div>
        )}
        <AlertList items={r.warnings.map((text) => ({ level: "Warn" as const, text }))} />

        <SectionCard title="公法线长度与上下偏差（精确两端重算）" accentColor={accent}>
          <DataTable
            headers={["检测项", "数值", "单位", "说明"]}
            rows={[
              ["跨测齿数 k", String(r.k), "齿", `所需最小齿宽 ≥ ${r.wk_min_width.toFixed(2)} mm`],
              ["公法线理论值 Wk", r.wk_basic.toFixed(4), "mm", `k-1=${r.wk_prev?.toFixed(3) ?? "—"} | k+1=${r.wk_next.toFixed(3)}`],
              ["公法线上偏差 Ews / 下偏差 Ewi", `${r.ews_mm >= 0 ? "+" : ""}${r.ews_mm.toFixed(4)} / ${r.ewi_mm >= 0 ? "+" : ""}${r.ewi_mm.toFixed(4)}`, "mm", r.include_fr_in_wk ? `含径向跳动修正 Fr=${r.fr_um.toFixed(1)} µm` : "纯几何齿厚折算"],
              ["公法线最小 / 最大极限", `${r.wk_min.toFixed(4)} ~ ${r.wk_max.toFixed(4)}`, "mm", "直接用于车间检具判读"],
              ["切点圆直径 dc_wk", r.wk_contact_d.toFixed(3), "mm", r.wk_contact_ok ? "切点位于有效渐开线区间" : "注意接近齿顶或齿根"],
            ]}
          />
        </SectionCard>

        <SectionCard title={isInt ? "棒间距 M 与上下偏差" : "跨棒距 M 与上下偏差"} accentColor={accent}>
          <DataTable
            headers={["检测项", "数值", "单位", "说明"]}
            rows={[
              ["量棒直径 dp (推荐)", `${r.pin_d.toFixed(3)} (推 ${r.pin_d_rec.toFixed(3)})`, "mm", ""],
              ["理论量棒距 M", r.m_basic.toFixed(4), "mm", "奇偶齿自动区分"],
              ["量棒距上偏差 EMs / 下偏差 EMi", `${r.ems_mm >= 0 ? "+" : ""}${r.ems_mm.toFixed(4)} / ${r.emi_mm >= 0 ? "+" : ""}${r.emi_mm.toFixed(4)}`, "mm", "精确反渐开线重算"],
              ["量棒距最小 / 最大极限", `${r.m_min.toFixed(4)} ~ ${r.m_max.toFixed(4)}`, "mm", ""],
              ["量棒中心圆 dM / 切点圆 dc", `${r.pin_center_d.toFixed(4)} / ${r.contact_d.toFixed(4)}`, "mm", r.contact_ok ? "切点有效" : "建议更换 dp"],
              ["量棒压力角 αM / 灵敏度 dM/ds", `${r.alpha_m_deg.toFixed(3)}° / ${r.sens_k.toFixed(3)}`, "-", ""],
            ]}
          />
        </SectionCard>
      </div>
    );
  };

  const renderRev = (c: SpanPinCalcResponse) => {
    const r = c.result;
    if (!r.rev_wk && !r.rev_m) {
      return (
        <SectionCard title="实测反算齿厚偏差" accentColor={accent}>
          <p className="text-[13px] text-[var(--ink-muted)]">
            请在左侧「实测值反算校核」中勾选并填入车间实测的公法线 Wk 或量棒距 M，系统将自动反算出实际法面齿厚偏差并判定是否合格。
          </p>
        </SectionCard>
      );
    }
    return (
      <SectionCard title="实测反算齿厚偏差判定" accentColor={accent}>
        <div className="space-y-3">
          {r.rev_wk && (
            <div className="p-3.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-subtle)]/50 flex flex-wrap items-center justify-between gap-2">
              <div>
                <div className="text-[13px] font-semibold">公法线实测 Wk = {r.rev_wk.measured.toFixed(4)} mm</div>
                <div className="text-[12px] text-[var(--ink-muted)] num mt-0.5">
                  合格范围 [{r.rev_wk.min_limit.toFixed(4)}, {r.rev_wk.max_limit.toFixed(4)}] | 反算齿厚偏差 Δsn = {r.rev_wk.delta_sn_mm >= 0 ? "+" : ""}{r.rev_wk.delta_sn_mm.toFixed(4)} mm
                </div>
              </div>
              <StatusPill ok={r.rev_wk.in_tolerance} okText="合格" badText={r.rev_wk.status_text} />
            </div>
          )}
          {r.rev_m && (
            <div className="p-3.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-subtle)]/50 flex flex-wrap items-center justify-between gap-2">
              <div>
                <div className="text-[13px] font-semibold">量棒距实测 M = {r.rev_m.measured.toFixed(4)} mm</div>
                <div className="text-[12px] text-[var(--ink-muted)] num mt-0.5">
                  合格范围 [{r.rev_m.min_limit.toFixed(4)}, {r.rev_m.max_limit.toFixed(4)}] | 反算齿厚偏差 Δsn = {r.rev_m.delta_sn_mm >= 0 ? "+" : ""}{r.rev_m.delta_sn_mm.toFixed(4)} mm
                </div>
              </div>
              <StatusPill ok={r.rev_m.in_tolerance} okText="合格" badText={r.rev_m.status_text} />
            </div>
          )}
        </div>
      </SectionCard>
    );
  };

  return (
    <ResizableSplit
      sidebar={
        <>
        <RequiredLegend />

        <ParamGroup title="单件齿廓基本参数" accentClass="bg-blue-600">
          <SegmentedControl<GearKind>
            required
            value={input.kind}
            onChange={(v) => setIn("kind", v)}
            options={[
              { value: "External", label: "外齿轮 / 外花键" },
              { value: "Internal", label: "内齿轮 / 内花键" },
            ]}
          />
          <FieldRow label="法面模数 mn (mm)" required><NumInput value={input.mn} min={0.2} max={50} step={0.25} required onChange={(v) => setIn("mn", v)} /></FieldRow>
          <FieldRow label="齿数 z" required><NumInput value={input.z} min={5} max={1000} step={1} integer required onChange={(v) => setIn("z", v)} /></FieldRow>
          <FieldRow label="压力角 αn (°)" required><NumInput value={input.alpha_n_deg} min={10} max={45} step={0.5} required onChange={(v) => setIn("alpha_n_deg", v)} /></FieldRow>
          <FieldRow label="螺旋角 β (°)"><NumInput value={input.beta_deg} min={0} max={45} step={0.5} onChange={(v) => setIn("beta_deg", v)} /></FieldRow>
          <FieldRow label="变位系数 x" required><NumInput value={input.x} min={-1} max={2} step={0.05} required onChange={(v) => setIn("x", v)} /></FieldRow>
          <FieldRow label="齿宽 b (mm)"><NumInput value={input.b} min={1} max={1000} step={1} onChange={(v) => setIn("b", v)} /></FieldRow>
          <FieldRow label="ha* / c*">
            <NumInput value={input.ha_star} min={0.25} max={1.5} step={0.05} width="w-20" onChange={(v) => setIn("ha_star", v)} />
            <NumInput value={input.c_star} min={0.05} max={0.5} step={0.05} width="w-20" onChange={(v) => setIn("c_star", v)} />
          </FieldRow>
        </ParamGroup>

        <ParamGroup title="齿厚上下偏差来源" accentClass="bg-blue-600">
          <SegmentedControl<DeviationMode>
            required
            value={input.dev_mode}
            onChange={(v) => setIn("dev_mode", v)}
            options={[
              { value: "DirectThickness", label: "直输 Ess/Esi" },
              { value: "ByCode", label: "88表11代号" },
              { value: "ByBacklash", label: "按侧隙 jn" },
            ]}
          />
          {input.dev_mode === "DirectThickness" && (
            <>
              <FieldRow label="上偏差 Ess (mm)" required><NumInput value={input.direct_ess_mm} step={0.005} required onChange={(v) => setIn("direct_ess_mm", v)} /></FieldRow>
              <FieldRow label="下偏差 Esi (mm)" required><NumInput value={input.direct_esi_mm} step={0.005} required onChange={(v) => setIn("direct_esi_mm", v)} /></FieldRow>
            </>
          )}
          {input.dev_mode === "ByCode" && (
            <>
              <RangeField label="公差等级 (1~12)" value={input.tol_grade} min={1} max={12} required onChange={(v) => { onChange({ ...input, tol_grade: v, grade_g1: v, grade_g2: v }); }} />
              <FieldRow label="上 / 下偏差代号" required>
                <SelectInput<ToothThicknessCode> required width="w-20" value={input.es_code} options={ES_CODES.map((c) => ({ value: c, label: c }))} onChange={(v) => setIn("es_code", v)} />
                <SelectInput<ToothToleranceCode> required width="w-20" value={input.ei_code} options={ES_CODES.map((c) => ({ value: c, label: c }))} onChange={(v) => setIn("ei_code", v)} />
              </FieldRow>
              <label className="flex items-center gap-2 text-[12px] cursor-pointer text-[var(--ink-secondary)]">
                <input type="checkbox" checked={input.include_fr_in_wk} onChange={(e) => setIn("include_fr_in_wk", e.target.checked)} />
                <span>公法线偏差含径向跳动 Fr 折算</span>
              </label>
            </>
          )}
          {input.dev_mode === "ByBacklash" && (
            <>
              <FieldRow label="最小法向侧隙 jn_min"><NumInput value={input.jn_min_mm} min={0} step={0.01} required onChange={(v) => setIn("jn_min_mm", v)} /></FieldRow>
              <FieldRow label="最大法向侧隙 jn_max"><NumInput value={input.jn_max_mm} min={0} step={0.01} required onChange={(v) => setIn("jn_max_mm", v)} /></FieldRow>
            </>
          )}
        </ParamGroup>

        <ParamGroup title="自定义测量与实测反算" accentClass="bg-blue-600">
          <div className="space-y-2 text-[12px]">
            <div className="flex items-center justify-between">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input type="checkbox" checked={input.custom_k !== null} onChange={(e) => setIn("custom_k", e.target.checked ? calc?.result.k ?? 3 : null)} />
                <span>自定义跨测齿数 k</span>
              </label>
              {input.custom_k !== null && <NumInput value={input.custom_k} min={1} max={input.z - 1} step={1} integer width="w-20" onChange={(v) => setIn("custom_k", v)} />}
            </div>
            <div className="flex items-center justify-between">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input type="checkbox" checked={input.custom_pin_d !== null} onChange={(e) => setIn("custom_pin_d", e.target.checked ? calc?.result.pin_d_rec ?? 6.0 : null)} />
                <span>自定义量棒 dp (mm)</span>
              </label>
              {input.custom_pin_d !== null && <NumInput value={input.custom_pin_d} min={0.3} max={80} step={0.05} width="w-20" onChange={(v) => setIn("custom_pin_d", v)} />}
            </div>
            <div className="pt-2 border-t border-[var(--border-hairline)] space-y-2">
              <div className="flex items-center justify-between">
                <label className="inline-flex items-center gap-1.5 cursor-pointer">
                  <input type="checkbox" checked={input.measured_wk !== null} onChange={(e) => setIn("measured_wk", e.target.checked ? Number((calc?.result.wk_basic ?? 20).toFixed(3)) : null)} />
                  <span>实测公法线 Wk</span>
                </label>
                {input.measured_wk !== null && <NumInput value={input.measured_wk} step={0.005} width="w-20" onChange={(v) => setIn("measured_wk", v)} />}
              </div>
              <div className="flex items-center justify-between">
                <label className="inline-flex items-center gap-1.5 cursor-pointer">
                  <input type="checkbox" checked={input.measured_m !== null} onChange={(e) => setIn("measured_m", e.target.checked ? Number((calc?.result.m_basic ?? 60).toFixed(3)) : null)} />
                  <span>实测量棒距 M</span>
                </label>
                {input.measured_m !== null && <NumInput value={input.measured_m} step={0.005} width="w-24" onChange={(v) => setIn("measured_m", v)} />}
              </div>
            </div>
          </div>
        </ParamGroup>
        </>
      }
    >
        <SubTabBar tabs={tabs} active={tab} onChange={setTab} accentColor={accent} />

        {error && (
          <div className="p-4 rounded-xl border border-rose-200 bg-rose-50 text-rose-800 text-[13px] mb-4">
            计算参数错误：{error}
          </div>
        )}

        {calc && (
          <div className="space-y-5">
            {tab === "all" && (
              <>
                {renderMeas(calc)}
                {(calc.result.rev_wk || calc.result.rev_m) && renderRev(calc)}
                <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="公法线与量棒距偏差报告" onSaveFile={onSaveFile} onToast={onToast} />
              </>
            )}
            {tab === "meas" && renderMeas(calc)}
            {tab === "rev" && renderRev(calc)}
            {tab === "report" && (
              <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="公法线与量棒距偏差报告" onSaveFile={onSaveFile} onToast={onToast} />
            )}
          </div>
        )}
    </ResizableSplit>
  );
}
