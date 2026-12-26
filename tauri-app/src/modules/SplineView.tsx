import React, { useState } from "react";
import { ArrowRight } from "lucide-react";
import type {
  ExtFitClass,
  FrGrade,
  JasoFitClass,
  LoadInputMode,
  RootForm,
  SplineCalcResponse,
  SplineInput,
  SplineStandard,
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
import { SplineFitAnalysis, SplineSectionDiagram } from "../components/Diagrams";

type SplineTab = "all" | "geom" | "meas" | "strength" | "fit" | "report";
const SPLINE_MODS = [0.5, 0.75, 0.8, 1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5, 6, 8, 10];

export function SplineView({
  input,
  onChange,
  calc,
  error,
  dark,
  onForwardInt,
  onForwardExt,
  onSaveFile,
  onToast,
}: {
  input: SplineInput;
  onChange: (v: SplineInput) => void;
  calc: SplineCalcResponse | null;
  error: string | null;
  dark: boolean;
  onForwardInt: () => void;
  onForwardExt: () => void;
  onSaveFile: (name: string, ext: string, content: string) => void;
  onToast: (msg: string) => void;
}) {
  const [tab, setTab] = useState<SplineTab>("all");
  const accent = dark ? "#60a5fa" : "#2563eb";
  const setIn = <K extends keyof SplineInput>(k: K, v: SplineInput[K]) =>
    onChange({ ...input, [k]: v });

  const tabs: { id: SplineTab; label: string }[] = [
    { id: "all", label: "全部总览" },
    { id: "geom", label: "几何与齿隙" },
    { id: "meas", label: "量棒与公法线" },
    { id: "strength", label: "强度校核" },
    { id: "fit", label: "配合分析与截面图" },
    { id: "report", label: "报告与导出" },
  ];

  const renderGeom = (c: SplineCalcResponse) => {
    const r = c.result;
    return (
      <div className="space-y-4">
        <KpiGrid
          accentColor={accent}
          items={[
            { label: "分度圆 D / 基圆 Db", value: `${r.d.toFixed(2)} / ${r.db.toFixed(2)}`, sub: `p = ${r.p.toFixed(3)} mm` },
            { label: "总公差 T+λ / 综合 λ", value: `${(r.total_tol_mm * 1000).toFixed(0)} / ${(r.lambda_mm * 1000).toFixed(0)} µm`, sub: `加工公差 T = ${(r.mach_tol_mm * 1000).toFixed(0)} µm` },
            { label: "内花键棒间距 Mi", value: `${r.mi_min.toFixed(3)}~${r.mi_max.toFixed(3)}`, sub: `DRi = ${r.pin_int.toFixed(3)} mm` },
            { label: "外花键跨棒距 Me", value: `${r.me_min.toFixed(3)}~${r.me_max.toFixed(3)}`, sub: `DRe = ${r.pin_ext.toFixed(3)} mm` },
            { label: "公法线 Wk (外)", value: `${r.wk_min.toFixed(3)}~${r.wk_max.toFixed(3)}`, sub: `k = ${r.k_span} 齿` },
          ]}
        />
        <AlertList items={r.warnings.map((text) => ({ level: "Warn" as const, text }))} />

        <SectionCard title="花键标准标记" accentColor={accent}>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-2.5 text-[12.5px]">
            <div className="rounded-lg bg-[var(--bg-subtle)]/70 px-3 py-2 border border-[var(--border-hairline)]">
              <div className="text-[11px] text-[var(--ink-muted)]">配对花键副</div>
              <div className="font-mono font-semibold mt-0.5 text-[var(--ink-primary)]">{r.designation_pair}</div>
            </div>
            <div className="rounded-lg bg-[var(--bg-subtle)]/70 px-3 py-2 border border-[var(--border-hairline)]">
              <div className="text-[11px] text-[var(--ink-muted)]">内花键 (INT)</div>
              <div className="font-mono font-semibold mt-0.5 text-[var(--ink-primary)]">{r.designation_int}</div>
            </div>
            <div className="rounded-lg bg-[var(--bg-subtle)]/70 px-3 py-2 border border-[var(--border-hairline)]">
              <div className="text-[11px] text-[var(--ink-muted)]">外花键 (EXT)</div>
              <div className="font-mono font-semibold mt-0.5 text-[var(--ink-primary)]">{r.designation_ext}</div>
            </div>
          </div>
        </SectionCard>

        <SectionCard title="内外花键几何尺寸与公差极限" accentColor={accent}>
          <DataTable
            headers={["尺寸 / 公差项目", "内花键 (INT)", "外花键 (EXT)", "单位 / 说明"]}
            rows={[
              ["大径极限 (Dei / Dee)", `${r.dei.toFixed(3)} ~ ${r.dei_max.toFixed(3)}`, `${r.dee_min.toFixed(3)} ~ ${r.dee.toFixed(3)}`, "mm"],
              ["小径极限 (Dii / Die)", `${r.dii.toFixed(3)} ~ ${r.dii_max.toFixed(3)}`, `${r.die_min.toFixed(3)} ~ ${r.die.toFixed(3)}`, `mm (H${r.dii_it_grade})`],
              ["渐开线终/起始圆 (DFi / DFe)", r.dfei_max.toFixed(3), r.dfee_min.toFixed(3), `mm (CF=${r.cf_mm.toFixed(3)})`],
              ["基本齿槽宽 E / 齿厚 S", r.e_basic.toFixed(4), r.s_basic.toFixed(4), "mm"],
              ["作用极限 (Ev_min / Sv_max)", r.ev_min.toFixed(4), r.sv_max.toFixed(4), "mm（通端量规极限）"],
              ["实际基准极限 (E_min / S_max)", r.e_min.toFixed(4), r.s_max.toFixed(4), "mm（含综合偏差 λ）"],
              ["实际极值 (E_max / S_min)", r.e_max.toFixed(4), r.s_min.toFixed(4), "mm（止端极限）"],
              ["最小齿根圆角 Ri / Re", r.ri_min_mm.toFixed(2), r.re_min_mm.toFixed(2), "mm"],
              ["单项公差 Fp / Fα / Fβ", `${(r.fp_mm * 1000).toFixed(1)} / ${(r.ff_mm * 1000).toFixed(1)} / ${(r.fbeta_mm * 1000).toFixed(1)}`, `实配长 Fβ=${(r.fbeta_actual_mm * 1000).toFixed(1)}`, "µm"],
              ["齿圈径向跳动 Fr (表B.1)", `${r.fr_b1_um}`, `${r.fr_b1_um}`, "µm"],
              ["最小 / 最大理论齿隙", `${r.cv_min_um >= 0 ? "+" : ""}${r.cv_min_um.toFixed(1)}`, `${r.cv_max_um >= 0 ? "+" : ""}${r.cv_max_um.toFixed(1)}`, "µm"],
            ]}
          />
        </SectionCard>
      </div>
    );
  };

  const renderMeas = (c: SplineCalcResponse) => {
    const r = c.result;
    return (
      <SectionCard title="量棒距与公法线测量尺寸" accentColor={accent}>
        <DataTable
          headers={["测量项目", "数值", "单位", "说明"]}
          rows={[
            ["内花键量棒直径 DRi", `${r.pin_int.toFixed(3)} (推 ${r.pin_int_rec.toFixed(3)})`, "mm", r.pin_int_formula_mm ? `理论式 ${r.pin_int_formula_mm.toFixed(3)}` : ""],
            ["内花键棒间距 Mi (最小~最大)", `${r.mi_min.toFixed(4)} ~ ${r.mi_max.toFixed(4)}`, "mm", `基本 ${r.mi_basic.toFixed(4)}，系数 K=${r.mi_coeff_k.toFixed(3)}`],
            ["外花键量棒直径 DRe", `${r.pin_ext.toFixed(3)} (推 ${r.pin_ext_rec.toFixed(3)})`, "mm", r.pin_ext_formula_mm ? `理论式 ${r.pin_ext_formula_mm.toFixed(3)}` : ""],
            ["外花键跨棒距 Me (最小~最大)", `${r.me_min.toFixed(4)} ~ ${r.me_max.toFixed(4)}`, "mm", `基本 ${r.me_basic.toFixed(4)}，系数 K=${r.me_coeff_k.toFixed(3)}`],
            ["外花键跨测齿数 k", String(r.k_span), "齿", ""],
            ["外花键公法线 Wk (最小~最大)", `${r.wk_min.toFixed(4)} ~ ${r.wk_max.toFixed(4)}`, "mm", `基本 ${r.wk_basic.toFixed(4)}`],
            ["相邻跨齿参考 (k-1 / k+1)", `${r.wk_prev?.toFixed(3) ?? "—"} / ${r.wk_next.toFixed(3)}`, "mm", ""],
          ]}
        />
      </SectionCard>
    );
  };

  const renderStrength = (c: SplineCalcResponse) => {
    const st = c.result.strength;
    return (
      <SectionCard
        title="花键静强度校核"
        accentColor={accent}
        right={
          <div className="flex gap-2">
            <StatusPill label="齿面挤压" ok={st.crush_ok} />
            <StatusPill label="齿根剪切" ok={st.shear_ok} />
          </div>
        }
      >
        <DataTable
          headers={["校核项目", "计算值", "许用值 / 安全系数", "单位"]}
          rows={[
            ["传递扭矩 T", st.torque_nm.toFixed(2), `P=${st.power_kw.toFixed(2)} kW, n=${st.speed_rpm.toFixed(0)} rpm`, "N·m"],
            ["有效接触齿高 hw", st.contact_height_mm.toFixed(3), "配合长度 L=" + input.fit_length.toFixed(1) + " mm", "mm"],
            ["齿面挤压应力 σp", st.crush_stress_mpa.toFixed(2), `许用 ${st.allow_crush_mpa.toFixed(1)} (SF=${st.crush_sf.toFixed(2)})`, "MPa"],
            ["齿根剪切应力 τ", st.shear_stress_mpa.toFixed(2), `许用 ${st.allow_shear_mpa.toFixed(1)} (SF=${st.shear_sf.toFixed(2)})`, "MPa"],
            ["花键轴扭转切应力 τt", st.torsion_stress_mpa.toFixed(2), "按外花键小径 Die 估算", "MPa"],
          ]}
        />
      </SectionCard>
    );
  };

  const renderFitAndPlot = (c: SplineCalcResponse) => {
    const r = c.result;
    return (
      <div className="space-y-4">
        <SectionCard title="配合分析：内外花键公差带与理论配合间隙" accentColor={accent}>
          <SplineFitAnalysis
            dark={dark}
            data={{
              nominal: r.e_basic,
              eVmin: r.ev_min,
              eMin: r.e_min,
              eMax: r.e_max,
              sMin: r.s_min,
              sMax: r.s_max,
              sVmax: r.sv_max,
              intLabel: `内花键 ${input.tol_grade}H`,
              extLabel: `外花键 ${input.tol_grade}${input.ext_fit.toLowerCase()}`,
              actName: "T",
              effName: "λ",
            }}
          />
        </SectionCard>
        <SectionCard title="花键齿廓截面简图（按真实比例）" accentColor={accent}>
          <div className="max-w-lg mx-auto">
            <SplineSectionDiagram
              title={`${r.designation_pair} | D=${r.d.toFixed(2)} mm`}
              z={r.z}
              d={r.d}
              db={r.db}
              rOut={r.dee * 0.5}
              rIn={r.die * 0.5}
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

        <ParamGroup title="花键标准与基本参数" accentClass="bg-blue-600">
          <FieldRow label="采用标准" required>
            <SelectInput<SplineStandard>
              required
              width="w-48"
              value={input.standard}
              onChange={(v) => setIn("standard", v)}
              options={[
                { value: "Gb3478_2008", label: "GB/T 3478.1-2008" },
                { value: "Gb3478_1995", label: "GB/T 3478.1-1995" },
                { value: "JasoD2001", label: "JASO D 2001" },
              ]}
            />
          </FieldRow>
          <FieldRow label="模数 m (mm)" required>
            <NumInput value={input.m} min={0.5} max={20} step={0.25} required width="w-24" onChange={(v) => setIn("m", v)} />
            <SelectInput
              value={String(input.m)}
              width="w-20"
              onChange={(v) => setIn("m", parseFloat(v))}
              options={[
                ...(SPLINE_MODS.includes(input.m) ? [] : [{ value: String(input.m), label: "自定" }]),
                ...SPLINE_MODS.map((m) => ({ value: String(m), label: String(m) })),
              ]}
            />
          </FieldRow>
          <FieldRow label="齿数 z" required>
            <NumInput value={input.z} min={6} max={120} step={1} integer required onChange={(v) => setIn("z", v)} />
          </FieldRow>
          <FieldRow label="压力角 αD (°)" required>
            <SelectInput
              required
              width="w-24"
              value={String(input.alpha_deg)}
              onChange={(v) => setIn("alpha_deg", parseFloat(v))}
              options={[
                { value: "30", label: "30°" },
                { value: "37.5", label: "37.5°" },
                { value: "45", label: "45°" },
              ]}
            />
          </FieldRow>
          <SegmentedControl<RootForm>
            required
            value={input.root_form}
            onChange={(v) => setIn("root_form", v)}
            options={[
              { value: "Flat", label: "平齿根" },
              { value: "Fillet", label: "圆齿根" },
            ]}
          />
          <FieldRow label="变位系数 x">
            <NumInput value={input.x} min={-0.5} max={1} step={0.05} onChange={(v) => setIn("x", v)} />
          </FieldRow>
          <FieldRow label="配合长度 L (mm)" required>
            <NumInput value={input.fit_length} min={2} max={500} step={2} required onChange={(v) => setIn("fit_length", v)} />
          </FieldRow>
        </ParamGroup>

        <ParamGroup title="公差等级与配合代号" accentClass="bg-blue-600">
          <RangeField label="精度等级 (4~7)" value={input.tol_grade} min={4} max={7} required onChange={(v) => setIn("tol_grade", v)} />
          {input.standard === "JasoD2001" ? (
            <FieldRow label="JASO 配合级别" required>
              <SelectInput<JasoFitClass>
                required
                width="w-28"
                value={input.jaso_fit}
                onChange={(v) => setIn("jaso_fit", v)}
                options={["B", "C", "D", "E", "F", "G"].map((x) => ({ value: x as JasoFitClass, label: `${x} 级` }))}
              />
            </FieldRow>
          ) : (
            <FieldRow label="外花键配合代号" required>
              <SelectInput<ExtFitClass>
                required
                width="w-40"
                value={input.ext_fit}
                onChange={(v) => setIn("ext_fit", v)}
                options={[
                  { value: "H", label: "h (零间隙)" },
                  { value: "F", label: "f (精密滑动)" },
                  { value: "E", label: "e (常规间隙)" },
                  { value: "D", label: "d (较大间隙)" },
                  { value: "Js", label: "js (过渡)" },
                  { value: "K", label: "k (紧过渡)" },
                ]}
              />
            </FieldRow>
          )}
          <FieldRow label="跳动等级 (表B.1)">
            <SelectInput<FrGrade>
              width="w-24"
              value={input.fr_grade}
              onChange={(v) => setIn("fr_grade", v)}
              options={["A", "B", "C", "D"].map((x) => ({ value: x as FrGrade, label: `${x} 级` }))}
            />
          </FieldRow>
          <label className="flex items-center gap-2 text-[12px] cursor-pointer text-[var(--ink-secondary)]">
            <input
              type="checkbox"
              checked={input.use_std_lambda_len}
              onChange={(e) => setIn("use_std_lambda_len", e.target.checked)}
            />
            <span>λ 按标准基准长度 g=D/2 计算</span>
          </label>
        </ParamGroup>

        <ParamGroup title="自定义测量量棒 / 跨齿数" accentClass="bg-blue-600">
          <div className="space-y-2 text-[12px]">
            <div className="flex items-center justify-between">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input type="checkbox" checked={input.custom_pin_int !== null} onChange={(e) => setIn("custom_pin_int", e.target.checked ? calc?.result.pin_int_rec ?? 1.75 * input.m : null)} />
                <span>自定内量棒 DRi</span>
              </label>
              {input.custom_pin_int !== null && <NumInput value={input.custom_pin_int} min={0.3} max={50} step={0.05} width="w-20" onChange={(v) => setIn("custom_pin_int", v)} />}
            </div>
            <div className="flex items-center justify-between">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input type="checkbox" checked={input.custom_pin_ext !== null} onChange={(e) => setIn("custom_pin_ext", e.target.checked ? calc?.result.pin_ext_rec ?? 1.92 * input.m : null)} />
                <span>自定外量棒 DRe</span>
              </label>
              {input.custom_pin_ext !== null && <NumInput value={input.custom_pin_ext} min={0.3} max={50} step={0.05} width="w-20" onChange={(v) => setIn("custom_pin_ext", v)} />}
            </div>
            <div className="flex items-center justify-between">
              <label className="inline-flex items-center gap-1.5 cursor-pointer">
                <input type="checkbox" checked={input.custom_k !== null} onChange={(e) => setIn("custom_k", e.target.checked ? calc?.result.k_span ?? 4 : null)} />
                <span>自定跨测齿数 k</span>
              </label>
              {input.custom_k !== null && <NumInput value={input.custom_k} min={1} max={input.z - 1} step={1} integer width="w-20" onChange={(v) => setIn("custom_k", v)} />}
            </div>
          </div>
        </ParamGroup>

        <ParamGroup title="强度校核工况" accentClass="bg-blue-600">
          <SegmentedControl<LoadInputMode>
            value={input.load_mode}
            onChange={(v) => setIn("load_mode", v)}
            options={[
              { value: "Torque", label: "直接输入扭矩" },
              { value: "PowerSpeed", label: "功率 / 转速" },
            ]}
          />
          {input.load_mode === "Torque" ? (
            <FieldRow label="扭矩 T (N·m)"><NumInput value={input.torque_nm} min={0} max={1e6} step={10} onChange={(v) => setIn("torque_nm", v)} /></FieldRow>
          ) : (
            <>
              <FieldRow label="功率 P (kW)"><NumInput value={input.power_kw} min={0} max={1e5} step={1} onChange={(v) => setIn("power_kw", v)} /></FieldRow>
              <FieldRow label="转速 n (rpm)"><NumInput value={input.speed_rpm} min={1} max={1e5} step={50} onChange={(v) => setIn("speed_rpm", v)} /></FieldRow>
            </>
          )}
          <FieldRow label="材料屈服 σs (MPa)"><NumInput value={input.sigma_s_mpa} min={100} max={2000} step={20} onChange={(v) => setIn("sigma_s_mpa", v)} /></FieldRow>
          <FieldRow label="载荷不均系数 ψ"><NumInput value={input.load_uneven_psi} min={0.4} max={1} step={0.05} onChange={(v) => setIn("load_uneven_psi", v)} /></FieldRow>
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
            <>
              <button type="button" onClick={onForwardInt} className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-[12px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] border border-[var(--border-hairline)] text-[var(--ink-primary)] cursor-pointer transition-colors">
                <ArrowRight className="w-3.5 h-3.5 text-blue-600" />
                带入内花键量棒距
              </button>
              <button type="button" onClick={onForwardExt} className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-[12px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] border border-[var(--border-hairline)] text-[var(--ink-primary)] cursor-pointer transition-colors">
                <ArrowRight className="w-3.5 h-3.5 text-blue-600" />
                带入外花键公法线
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
                {renderStrength(calc)}
                {renderFitAndPlot(calc)}
                <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="渐开线花键计算报告" onSaveFile={onSaveFile} onToast={onToast} />
              </>
            )}
            {tab === "geom" && renderGeom(calc)}
            {tab === "meas" && renderMeas(calc)}
            {tab === "strength" && renderStrength(calc)}
            {tab === "fit" && renderFitAndPlot(calc)}
            {tab === "report" && (
              <ReportPanel txt={calc.txt_report} csv={calc.csv_report} defaultBaseName="渐开线花键计算报告" onSaveFile={onSaveFile} onToast={onToast} />
            )}
          </div>
        )}
    </ResizableSplit>
  );
}
