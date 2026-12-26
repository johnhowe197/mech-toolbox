import React, { useEffect, useRef, useState } from "react";
import { ArrowUpCircle, BookOpen, History, Moon, Save, Sun } from "lucide-react";
import { api } from "./api";
import type {
  AccuracyInput,
  Din5480CalcResponse,
  Din5480Input,
  GearCalcResponse,
  GearInput,
  HistoryEntry,
  HistoryPayload,
  ModuleId,
  SessionState,
  SpanPinCalcResponse,
  SpanPinInput,
  SplineCalcResponse,
  SplineInput,
  StoreData,
  UpdateCheckResponse,
} from "./types";
import {
  BrandWorkbenchIcon,
  DinMatingSplineIcon,
  GearPairIcon,
  SpanPinGaugeIcon,
  SplineShaftIcon,
} from "./components/MechIcons";
import { GearView } from "./modules/GearView";
import { SplineView } from "./modules/SplineView";
import { Din5480View } from "./modules/Din5480View";
import { SpanPinView } from "./modules/SpanPinView";
import { StdTablesModal } from "./components/StdTablesModal";
import { HistoryDrawer } from "./components/HistoryDrawer";
import { UpdateModal } from "./components/UpdateModal";

const NAV_ITEMS: { id: ModuleId; label: string; std: string; icon: React.FC<{ className?: string }> }[] = [
  { id: "Gear", label: "圆柱齿轮", std: "GB 10095", icon: GearPairIcon },
  { id: "Spline", label: "渐开线花键", std: "GB/T 3478", icon: SplineShaftIcon },
  { id: "Din5480", label: "DIN 5480", std: "5480-1/2", icon: DinMatingSplineIcon },
  { id: "SpanPin", label: "公法线/量棒距", std: "Wk · M", icon: SpanPinGaugeIcon },
];

export default function App() {
  const [ready, setReady] = useState(false);
  const [active, setActive] = useState<ModuleId>("Gear");
  const [dark, setDark] = useState(false);

  const [gearInput, setGearInput] = useState<GearInput | null>(null);
  const [gearAcc, setGearAcc] = useState<AccuracyInput | null>(null);
  const [splineInput, setSplineInput] = useState<SplineInput | null>(null);
  const [dinInput, setDinInput] = useState<Din5480Input | null>(null);
  const [spInput, setSpInput] = useState<SpanPinInput | null>(null);

  const [gearCalc, setGearCalc] = useState<GearCalcResponse | null>(null);
  const [gearErr, setGearErr] = useState<string | null>(null);
  const [splineCalc, setSplineCalc] = useState<SplineCalcResponse | null>(null);
  const [splineErr, setSplineErr] = useState<string | null>(null);
  const [dinCalc, setDinCalc] = useState<Din5480CalcResponse | null>(null);
  const [dinErr, setDinErr] = useState<string | null>(null);
  const [spCalc, setSpCalc] = useState<SpanPinCalcResponse | null>(null);
  const [spErr, setSpErr] = useState<string | null>(null);

  const [store, setStore] = useState<StoreData>({ auto_restore: true, last_session: null, entries: [] });
  const [storePath, setStorePath] = useState("");
  const [appVersion, setAppVersion] = useState("2.1.0");
  const [updateAutoCheck, setUpdateAutoCheck] = useState(true);
  const [updateModalOpen, setUpdateModalOpen] = useState(false);
  const [updateChecking, setUpdateChecking] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResponse | null>(null);
  const [updateCheckErr, setUpdateCheckErr] = useState<string | null>(null);
  const [stdModalOpen, setStdModalOpen] = useState(false);
  const [stdModalPart2, setStdModalPart2] = useState(false);
  const [histOpen, setHistOpen] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const toastTimer = useRef<number | null>(null);

  const showToast = (msg: string) => {
    setToast(msg);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 4000);
  };

  // 初始化载入默认参数与持久化历史
  useEffect(() => {
    api.getInitialState().then((init) => {
      const sess = init.store.auto_restore && init.store.last_session ? init.store.last_session : init.defaults;
      setActive(sess.active_module);
      setDark(sess.dark_mode);
      setGearInput(sess.gear_input);
      setGearAcc(sess.gear_acc);
      setSplineInput(sess.spline_input);
      setDinInput(sess.din5480_input);
      setSpInput(sess.span_pin_input);
      setStore(init.store);
      setStorePath(init.store_path);
      setAppVersion(init.app_version);
      setUpdateAutoCheck(init.update_auto_check);
      setReady(true);
    });
  }, []);

  const runUpdateCheck = async (silent: boolean) => {
    if (updateChecking) return;
    setUpdateChecking(true);
    setUpdateCheckErr(null);
    try {
      const res = await api.checkForUpdate();
      setUpdateInfo(res);
      setUpdateAutoCheck(res.auto_check);
      if (res.has_update && (!res.is_skipped || res.mandatory)) {
        if (silent) {
          setUpdateModalOpen(true);
        }
      }
    } catch (e) {
      if (!silent) {
        setUpdateCheckErr(String(e));
      }
    } finally {
      setUpdateChecking(false);
    }
  };

  // 启动后延迟 3 秒后台静默检查更新（离线不打扰）
  useEffect(() => {
    if (!ready || !updateAutoCheck) return;
    const timer = window.setTimeout(() => {
      runUpdateCheck(true);
    }, 3000);
    return () => window.clearTimeout(timer);
  }, [ready]);

  // 同步深浅色类名到 html
  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
  }, [dark]);

  // 四大模块实时 Rust 核计算
  useEffect(() => {
    if (!gearInput || !gearAcc) return;
    api.calcGear(gearInput, gearAcc).then(
      (res) => { setGearCalc(res); setGearErr(null); },
      (err) => { setGearErr(String(err)); }
    );
  }, [gearInput, gearAcc]);

  useEffect(() => {
    if (!splineInput) return;
    api.calcSpline(splineInput).then(
      (res) => { setSplineCalc(res); setSplineErr(null); },
      (err) => { setSplineErr(String(err)); }
    );
  }, [splineInput]);

  useEffect(() => {
    if (!dinInput) return;
    api.calcDin5480(dinInput).then(
      (res) => { setDinCalc(res); setDinErr(null); },
      (err) => { setDinErr(String(err)); }
    );
  }, [dinInput]);

  useEffect(() => {
    if (!spInput) return;
    api.calcSpanPin(spInput).then(
      (res) => { setSpCalc(res); setSpErr(null); },
      (err) => { setSpErr(String(err)); }
    );
  }, [spInput]);

  // 自动保存会话状态（防抖 600ms）
  useEffect(() => {
    if (!ready || !gearInput || !gearAcc || !splineInput || !dinInput || !spInput) return;
    const t = window.setTimeout(() => {
      const sess: SessionState = {
        active_module: active,
        dark_mode: dark,
        gear_input: gearInput,
        gear_acc: gearAcc,
        spline_input: splineInput,
        din5480_input: dinInput,
        span_pin_input: spInput,
      };
      const nextStore: StoreData = { ...store, last_session: sess };
      api.updateHistoryStore(nextStore).catch(() => {});
    }, 600);
    return () => window.clearTimeout(t);
  }, [ready, active, dark, gearInput, gearAcc, splineInput, dinInput, spInput]);

  const handleSaveFile = async (name: string, ext: string, content: string) => {
    try {
      const saved = await api.saveReportFile(name, ext, content);
      if (saved) showToast(`已导出：${saved}`);
    } catch (e) {
      showToast(`导出失败：${e}`);
    }
  };

  const handleSaveHistory = async () => {
    if (!gearInput || !gearAcc || !splineInput || !dinInput || !spInput) return;
    let summary = "";
    let payload: HistoryPayload;
    if (active === "Gear") {
      summary = gearCalc
        ? `${gearInput.mesh_type === "Internal" ? "内啮合" : "外啮合"} mn=${gearInput.mn} z=${gearInput.z1}/${gearInput.z2} a'=${gearCalc.result.a_prime.toFixed(2)} (${gearCalc.acc.designation})`
        : `齿轮 mn=${gearInput.mn} z=${gearInput.z1}/${gearInput.z2}`;
      payload = { kind: "Gear", input: gearInput, acc: gearAcc };
    } else if (active === "Spline") {
      summary = splineCalc ? splineCalc.result.designation_pair : `花键 m=${splineInput.m} z=${splineInput.z}`;
      payload = { kind: "Spline", input: splineInput };
    } else if (active === "Din5480") {
      summary = dinCalc ? dinCalc.result.designation : `DIN5480 m=${dinInput.m} z=${dinInput.z}`;
      payload = { kind: "Din5480", input: dinInput };
    } else {
      summary = spCalc
        ? `${spInput.kind === "Internal" ? "内" : "外"} mn=${spInput.mn} z=${spInput.z} Wk=${spCalc.result.wk_min.toFixed(3)}~${spCalc.result.wk_max.toFixed(3)}`
        : `公法线 mn=${spInput.mn} z=${spInput.z}`;
      payload = { kind: "SpanPin", input: spInput };
    }
    try {
      const next = await api.saveHistoryEntry(summary, payload);
      setStore(next);
      showToast("已保存到历史记录");
    } catch (e) {
      showToast(`保存失败：${e}`);
    }
  };

  const handleLoadHistory = (entry: HistoryEntry) => {
    const p = entry.payload;
    if (p.kind === "Gear") { setGearInput(p.input); setGearAcc(p.acc); setActive("Gear"); }
    else if (p.kind === "Spline") { setSplineInput(p.input); setActive("Spline"); }
    else if (p.kind === "Din5480") { setDinInput(p.input); setActive("Din5480"); }
    else if (p.kind === "SpanPin") { setSpInput(p.input); setActive("SpanPin"); }
    showToast(`已载入历史记录`);
  };

  // 跨模块一键带入到公法线与量棒距
  const forwardGearToSpanPin = (which: 1 | 2) => {
    if (!gearCalc || !gearInput || !gearAcc || !spInput) return;
    const r = gearCalc.result;
    const a = gearCalc.acc;
    const g = which === 1 ? r.g1 : r.g2;
    const gt = which === 1 ? a.g1 : a.g2;
    const is88 = a.standard === "Gb10095_1988";
    const isInt = g.is_internal;
    const ess = isInt ? -gt.esi_um / 1000 : gt.ess_um / 1000;
    const esi = isInt ? -gt.ess_um / 1000 : gt.esi_um / 1000;
    setSpInput({
      ...spInput,
      kind: isInt ? "Internal" : "External",
      mn: r.mn,
      z: g.z,
      alpha_n_deg: r.alpha_n_deg,
      beta_deg: r.beta_deg,
      x: g.x,
      ha_star: r.ha_star,
      c_star: r.c_star,
      b: g.b,
      dev_mode: is88 && !gt.is_manual_es ? "ByCode" : "DirectThickness",
      direct_ess_mm: ess,
      direct_esi_mm: esi,
      es_code: gearAcc.tooth_thickness_code,
      ei_code: gearAcc.tooth_tol_code,
      tol_grade: gearAcc.grade_g1,
      grade_g1: gearAcc.grade_g1,
      grade_g2: gearAcc.grade_g2,
      include_fr_in_wk: is88,
      center_dist_a: r.a_prime,
      fr_override_um: is88 ? gt.fr_um : null,
      fw_override_um: is88 ? gt.fw_um : null,
      custom_k: null,
      custom_pin_d: g.pin_d,
      measured_wk: null,
      measured_m: null,
      source_note: `渐开线圆柱齿轮·${which === 1 ? "小齿轮" : "大齿轮"} (${a.designation})`,
    });
    setActive("SpanPin");
    showToast(`已将${which === 1 ? "小齿轮" : "大齿轮"}参数带入「公法线与量棒距」`);
  };

  const forwardSplineToSpanPin = (isInt: boolean) => {
    if (!splineCalc || !splineInput || !spInput) return;
    const r = splineCalc.result;
    setSpInput({
      ...spInput,
      kind: isInt ? "Internal" : "External",
      mn: r.m,
      z: r.z,
      alpha_n_deg: r.alpha_deg,
      beta_deg: 0,
      x: r.x,
      ha_star: Math.abs(r.alpha_deg - 45) < 1 ? 0.4 : Math.abs(r.alpha_deg - 37.5) < 1 ? 0.45 : 0.5,
      c_star: Math.abs(r.alpha_deg - 45) < 1 ? 0.2 : Math.abs(r.alpha_deg - 37.5) < 1 ? 0.25 : r.root_form === "Fillet" ? 0.4 : 0.25,
      b: splineInput.fit_length,
      dev_mode: "DirectThickness",
      direct_ess_mm: isInt ? r.e_max - r.e_basic : r.s_max - r.e_basic,
      direct_esi_mm: isInt ? r.e_min - r.e_basic : r.s_min - r.e_basic,
      include_fr_in_wk: false,
      center_dist_a: null,
      fr_override_um: null,
      fw_override_um: null,
      custom_k: null,
      custom_pin_d: isInt ? r.pin_int : r.pin_ext,
      measured_wk: null,
      measured_m: null,
      source_note: isInt ? `渐开线花键·内花键 (${r.designation_int})` : `渐开线花键·外花键 (${r.designation_ext})`,
    });
    setActive("SpanPin");
    showToast(`已将${isInt ? "内花键" : "外花键"}参数带入「公法线与量棒距」`);
  };

  const forwardDinToSpanPin = () => {
    if (!dinCalc || !dinInput || !spInput) return;
    const r = dinCalc.result;
    setSpInput({
      ...spInput,
      kind: r.part_type === "Internal" ? "Internal" : "External",
      mn: r.m,
      z: r.z,
      alpha_n_deg: r.alpha_deg,
      beta_deg: r.beta_deg,
      x: r.x,
      ha_star: r.ha_star,
      c_star: r.cn_star,
      b: dinInput.fit_length,
      dev_mode: "DirectThickness",
      direct_ess_mm: r.s_or_e_max - r.s_or_e_basic,
      direct_esi_mm: r.s_or_e_min - r.s_or_e_basic,
      include_fr_in_wk: false,
      center_dist_a: null,
      fr_override_um: null,
      fw_override_um: null,
      custom_k: null,
      custom_pin_d: r.pin_d,
      measured_wk: null,
      measured_m: null,
      source_note: r.designation,
    });
    setActive("SpanPin");
    showToast(`已将 ${r.designation} 参数带入「公法线与量棒距」`);
  };

  if (!ready || !gearInput || !gearAcc || !splineInput || !dinInput || !spInput) {
    return (
      <div className="h-screen flex items-center justify-center text-[var(--ink-muted)] text-[14px]">
        正在初始化机械传动件计算内核...
      </div>
    );
  }

  const activeErr = active === "Gear" ? gearErr : active === "Spline" ? splineErr : active === "Din5480" ? dinErr : spErr;
  const statusLine =
    toast ??
    (activeErr
      ? `参数错误：${activeErr}`
      : active === "Gear" && gearCalc
      ? `${gearInput.mesh_type === "Internal" ? "内啮合" : "外啮合"} | a' = ${gearCalc.result.a_prime.toFixed(3)} mm | u = ${gearCalc.result.ratio_u.toFixed(3)} | εγ = ${gearCalc.result.eps_gamma.toFixed(3)} | ${gearCalc.acc.designation}`
      : active === "Spline" && splineCalc
      ? `${splineCalc.result.designation_pair} | D = ${splineCalc.result.d.toFixed(2)} mm | Mi = ${splineCalc.result.mi_min.toFixed(3)}~${splineCalc.result.mi_max.toFixed(3)} | Me = ${splineCalc.result.me_min.toFixed(3)}~${splineCalc.result.me_max.toFixed(3)}`
      : active === "Din5480" && dinCalc
      ? `${dinCalc.result.designation} | d = ${dinCalc.result.d.toFixed(2)} | da = ${dinCalc.result.da.toFixed(2)} | df = ${dinCalc.result.df.toFixed(2)} mm | TG = ${dinCalc.result.tg_um.toFixed(0)} µm`
      : spCalc
      ? `${spInput.kind === "Internal" ? "内齿" : "外齿"} mn=${spInput.mn} z=${spInput.z} | Wk=${spCalc.result.wk_min.toFixed(3)}~${spCalc.result.wk_max.toFixed(3)} | M=${spCalc.result.m_min.toFixed(3)}~${spCalc.result.m_max.toFixed(3)} mm`
      : "就绪");

  return (
    <div className="h-screen flex flex-col bg-[var(--bg-canvas)] text-[var(--ink-primary)] overflow-hidden">
      {/* 顶部清爽 Swiss 极简工业导航栏 */}
      <header className="h-[54px] shrink-0 px-4 bg-[var(--bg-surface)] border-b border-[var(--border-hairline)] flex items-center justify-between gap-3 select-none">
        {/* 左侧品牌 */}
        <div className="flex items-center gap-2.5 shrink-0">
          <BrandWorkbenchIcon className="w-7 h-7 shadow-xs rounded-lg" />
          <span className="text-[15px] font-bold tracking-tight text-[var(--ink-primary)]">
            机械传动件工具箱
          </span>
        </div>

        {/* 中部 4 模块导航 */}
        <nav className="flex items-center gap-1 bg-[var(--bg-subtle)] p-1 rounded-xl border border-[var(--border-hairline)]">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const isAct = active === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => setActive(item.id)}
                className={`relative flex items-center gap-2 px-3 py-1.5 rounded-lg text-[13px] cursor-pointer transition-all ${
                  isAct
                    ? "bg-[var(--bg-surface)] text-[var(--ink-primary)] font-semibold shadow-xs"
                    : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                }`}
              >
                <Icon className={`w-[18px] h-[18px] shrink-0 ${isAct ? "text-blue-600 dark:text-blue-400" : "text-[var(--ink-muted)]"}`} />
                <span>{item.label}</span>
                <span
                  className={`text-[10.5px] px-1.5 py-0.2 rounded hidden lg:inline ${
                    isAct
                      ? "bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 font-medium"
                      : "text-[var(--ink-muted)]"
                  }`}
                >
                  {item.std}
                </span>
              </button>
            );
          })}
        </nav>

        {/* 右侧工具操作 */}
        <div className="flex items-center gap-1.5 shrink-0">
          <button
            type="button"
            onClick={() => {
              setStdModalPart2(false);
              setStdModalOpen(true);
            }}
            className="inline-flex items-center gap-1.5 h-8 px-3 rounded-lg text-[12.5px] font-medium bg-blue-50 text-blue-700 border border-blue-200 hover:bg-blue-100 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800 dark:hover:bg-blue-900/60 cursor-pointer transition-colors"
          >
            <BookOpen className="w-3.5 h-3.5" />
            标准查表
          </button>
          <button
            type="button"
            onClick={handleSaveHistory}
            className="inline-flex items-center gap-1.5 h-8 px-2.5 rounded-lg text-[12.5px] font-medium bg-[var(--bg-subtle)] hover:bg-[var(--bg-hover)] text-[var(--ink-primary)] border border-[var(--border-hairline)] cursor-pointer transition-colors"
          >
            <Save className="w-3.5 h-3.5" />
            保存
          </button>
          <button
            type="button"
            onClick={() => setHistOpen(true)}
            className="inline-flex items-center gap-1.5 h-8 px-2.5 rounded-lg text-[12.5px] font-medium bg-[var(--bg-subtle)] hover:bg-[var(--bg-hover)] text-[var(--ink-primary)] border border-[var(--border-hairline)] cursor-pointer transition-colors"
          >
            <History className="w-3.5 h-3.5" />
            历史
            <span className="num text-[11px] px-1.5 rounded-full bg-[var(--bg-surface)] border border-[var(--border-hairline)]">
              {store.entries.length}
            </span>
          </button>
          <button
            type="button"
            onClick={() => {
              setUpdateModalOpen(true);
              if (!updateInfo && !updateChecking) {
                runUpdateCheck(false);
              }
            }}
            className={`relative inline-flex items-center gap-1.5 h-8 px-2.5 rounded-lg text-[12px] font-mono font-medium border cursor-pointer transition-colors ${
              updateInfo?.has_update && !updateInfo.is_skipped
                ? "bg-blue-600 text-white border-blue-600 hover:bg-blue-700"
                : "bg-[var(--bg-subtle)] hover:bg-[var(--bg-hover)] text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] border-[var(--border-hairline)]"
            }`}
            title={
              updateInfo?.has_update
                ? `发现新版本 v${updateInfo.latest_version}，点击查看更新`
                : `当前版本 v${appVersion}，点击检查更新`
            }
          >
            <ArrowUpCircle className="w-3.5 h-3.5" />
            <span>
              {updateInfo?.has_update && !updateInfo.is_skipped
                ? `v${updateInfo.latest_version}`
                : `v${appVersion}`}
            </span>
          </button>
          <button
            type="button"
            onClick={() => setDark((d) => !d)}
            className="w-8 h-8 inline-flex items-center justify-center rounded-lg bg-[var(--bg-subtle)] hover:bg-[var(--bg-hover)] text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] border border-[var(--border-hairline)] cursor-pointer transition-colors"
            title={dark ? "切换到浅色模式" : "切换到深色模式"}
            aria-label="切换明暗主题"
          >
            {dark ? <Sun className="w-4 h-4 text-amber-400" /> : <Moon className="w-4 h-4 text-slate-600" />}
          </button>
        </div>
      </header>

      {/* 主工作区 */}
      <div className="flex-1 min-h-0 overflow-hidden">
        {active === "Gear" && (
          <GearView
            input={gearInput}
            accInput={gearAcc}
            onChangeInput={setGearInput}
            onChangeAcc={setGearAcc}
            calc={gearCalc}
            error={gearErr}
            dark={dark}
            onForwardPinion={() => forwardGearToSpanPin(1)}
            onForwardGear={() => forwardGearToSpanPin(2)}
            onSaveFile={handleSaveFile}
            onToast={showToast}
          />
        )}
        {active === "Spline" && (
          <SplineView
            input={splineInput}
            onChange={setSplineInput}
            calc={splineCalc}
            error={splineErr}
            dark={dark}
            onForwardInt={() => forwardSplineToSpanPin(true)}
            onForwardExt={() => forwardSplineToSpanPin(false)}
            onSaveFile={handleSaveFile}
            onToast={showToast}
          />
        )}
        {active === "Din5480" && (
          <Din5480View
            input={dinInput}
            onChange={setDinInput}
            calc={dinCalc}
            error={dinErr}
            dark={dark}
            onForwardSpanPin={forwardDinToSpanPin}
            onOpenPart2Table={() => {
              setStdModalPart2(true);
              setStdModalOpen(true);
            }}
            onSaveFile={handleSaveFile}
            onToast={showToast}
          />
        )}
        {active === "SpanPin" && (
          <SpanPinView
            input={spInput}
            onChange={setSpInput}
            calc={spCalc}
            error={spErr}
            dark={dark}
            onSaveFile={handleSaveFile}
            onToast={showToast}
          />
        )}
      </div>

      {/* 底部精密状态栏 */}
      <footer className="h-7 shrink-0 px-4 bg-[var(--bg-surface)] border-t border-[var(--border-hairline)] flex items-center justify-between text-[11.5px] select-none">
        <div className="flex items-center gap-2 min-w-0">
          <span className={`w-2 h-2 rounded-full shrink-0 ${activeErr ? "bg-rose-500" : "bg-emerald-500"}`} />
          <span className={`num truncate font-mono ${activeErr ? "text-rose-600 dark:text-rose-400" : "text-[var(--ink-secondary)]"}`}>
            {statusLine}
          </span>
        </div>
        <span className="text-[var(--ink-muted)] shrink-0 hidden sm:inline">
          Rust 精密内核 · 37 项单测验证
        </span>
      </footer>

      {/* 标准查表弹窗 */}
      <StdTablesModal
        open={stdModalOpen}
        initialModule={active}
        initialDinPart2={stdModalPart2}
        onClose={() => setStdModalOpen(false)}
        onApplyDinSpec={(m, d_ref, z) => {
          setDinInput({
            ...dinInput,
            shift_mode: "ByRefDiameter",
            m,
            d_ref,
            z,
            custom_k: null,
            custom_pin_d: null,
          });
          setActive("Din5480");
          showToast(`已代入 DIN 5480-2 规格：${d_ref}×${m}×${z}（自动选用官方量棒 DM）`);
        }}
        live={{
          gearMn: gearInput.mn,
          gearD1: gearCalc?.result.g1.d ?? gearInput.mn * gearInput.z1,
          gearD2: gearCalc?.result.g2.d ?? gearInput.mn * gearInput.z2,
          gearB1: gearInput.b1,
          gearB2: gearInput.b2,
          gearAPrime: gearCalc?.result.a_prime ?? 100,
          gearG1: gearAcc.grade_g1,
          gearG2: gearAcc.grade_g2,
          gearG3: gearAcc.grade_g3,
          gearGfa: gearAcc.grade_fa,
          mdRow1: gearCalc?.md_row_1 ?? 0,
          mdRow2: gearCalc?.md_row_2 ?? 0,
          splineM: splineInput.m,
          splineD: splineCalc?.result.d ?? splineInput.m * splineInput.z,
          splineL: splineInput.fit_length,
          splineGrade: splineInput.tol_grade,
          splineExtShort: splineInput.ext_fit.toLowerCase(),
          splineFrIdx: ["A", "B", "C", "D"].indexOf(splineInput.fr_grade),
          dinPart: dinInput.part_type,
          dinM: dinInput.m,
          dinDb: dinCalc?.result.d_ref ?? dinInput.d_ref,
          dinD: dinCalc?.result.d ?? dinInput.m * dinInput.z,
          dinGrade: dinInput.tol_grade,
          dinZoneCode: dinInput.part_type === "External" ? dinInput.ext_zone.toLowerCase() : dinInput.int_zone,
          dinDevColIdx: dinCalc?.dev_col_idx ?? 3,
          dinDbBandIdx: dinCalc?.db_band_idx ?? 4,
          dinModBandIdx: dinCalc?.mod_band_idx ?? 1,
          dinTgRowIdx: dinCalc?.tg_row_idx ?? 14,
        }}
      />

      {/* 在线更新弹窗 */}
      <UpdateModal
        open={updateModalOpen}
        appVersion={appVersion}
        autoCheck={updateAutoCheck}
        info={updateInfo}
        checking={updateChecking}
        checkError={updateCheckErr}
        onClose={() => setUpdateModalOpen(false)}
        onRecheck={() => runUpdateCheck(false)}
        onToggleAutoCheck={(next) => {
          setUpdateAutoCheck(next);
          api.setUpdatePreferences({ autoCheck: next }).catch(() => {});
        }}
        onSkipVersion={(ver) => {
          api.setUpdatePreferences({ skippedVersion: ver }).then(() => {
            setUpdateInfo((prev) => (prev ? { ...prev, is_skipped: true } : prev));
            setUpdateModalOpen(false);
            showToast(`已跳过 v${ver} 提醒`);
          }).catch(() => {});
        }}
        onToast={showToast}
      />

      {/* 历史记录侧边抽屉 */}
      <HistoryDrawer
        open={histOpen}
        store={store}
        storePath={storePath}
        onClose={() => setHistOpen(false)}
        onLoad={handleLoadHistory}
        onDelete={(idx) => {
          const next = { ...store, entries: store.entries.filter((_, i) => i !== idx) };
          setStore(next);
          api.updateHistoryStore(next).catch(() => {});
        }}
        onClear={() => {
          const next = { ...store, entries: [] };
          setStore(next);
          api.updateHistoryStore(next).catch(() => {});
          showToast("已清空历史记录");
        }}
        onToggleAutoRestore={(v) => {
          const next = { ...store, auto_restore: v };
          setStore(next);
          api.updateHistoryStore(next).catch(() => {});
        }}
      />
    </div>
  );
}
