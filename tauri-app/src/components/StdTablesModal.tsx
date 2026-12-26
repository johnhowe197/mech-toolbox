import React, { useEffect, useState } from "react";
import { BookOpen, Search, X } from "lucide-react";
import { api } from "../api";
import type { DinPart2RowDto, ModuleId, StdTablesPayload } from "../types";

export interface StdTablesLiveCtx {
  gearMn: number;
  gearD1: number;
  gearD2: number;
  gearB1: number;
  gearB2: number;
  gearAPrime: number;
  gearG1: number;
  gearG2: number;
  gearG3: number;
  gearGfa: number;
  mdRow1: number;
  mdRow2: number;
  splineM: number;
  splineD: number;
  splineL: number;
  splineGrade: number;
  splineExtShort: string;
  splineFrIdx: number;
  dinPart: "External" | "Internal";
  dinM: number;
  dinDb: number;
  dinD: number;
  dinGrade: number;
  dinZoneCode: string;
  dinDevColIdx: number;
  dinDbBandIdx: number;
  dinModBandIdx: number;
  dinTgRowIdx: number;
}

type GroupId = "gb88" | "gb3478" | "din";
type Part2View = "insp" | "nom" | "both";

const PART2_MODS: [number, string, number, number][] = [
  [50, "0.5", 2, 3], [60, "0.6", 4, 5], [75, "0.75", 6, 7], [80, "0.8", 8, 9],
  [100, "1", 10, 11], [125, "1.25", 12, 13], [150, "1.5", 14, 15], [175, "1.75", 16, 17],
  [200, "2", 18, 19], [250, "2.5", 20, 21], [300, "3", 22, 23], [400, "4", 24, 25],
  [500, "5", 26, 27], [600, "6", 28, 29], [800, "8", 30, 31], [1000, "10", 32, 33],
];

const MD32_LABELS = [
  "≤125 / ≤3.5", "≤125 / >3.5~6.3", "≤125 / >6.3~10",
  ">125~400 / ≤3.5", ">125~400 / >3.5~6.3", ">125~400 / >6.3~10", ">125~400 / >10~16", ">125~400 / >16~25",
  ">400~800 / ≤3.5", ">400~800 / >3.5~6.3", ">400~800 / >6.3~10", ">400~800 / >10~16", ">400~800 / >16~25", ">400~800 / >25~40",
  ">800~1600 / ≤3.5", ">800~1600 / >3.5~6.3", ">800~1600 / >6.3~10", ">800~1600 / >10~16", ">800~1600 / >16~25", ">800~1600 / >25~40",
  ">1600~2500 / ≤3.5", ">1600~2500 / >3.5~6.3", ">1600~2500 / >6.3~10", ">1600~2500 / >10~16", ">1600~2500 / >16~25", ">1600~2500 / >25~40",
  ">2500~4000 / ≤3.5", ">2500~4000 / >3.5~6.3", ">2500~4000 / >6.3~10", ">2500~4000 / >10~16", ">2500~4000 / >16~25", ">2500~4000 / >25~40",
];
const D15_LABELS = [
  "≤12", ">12~25", ">25~50", ">50~100", ">100~160", ">160~250", ">250~315",
  ">315~400", ">400~500", ">500~630", ">630~800", ">800~1000", ">1000~1250", ">1250~1600", ">1600",
];

function fmtC(v: number) {
  return Math.abs(v - Math.round(v)) < 1e-6 ? String(Math.round(v)) : v.toFixed(1);
}

function thresholdIdx(rows: { bound: number }[], key: number): number {
  const i = rows.findIndex((r) => key <= r.bound);
  return i >= 0 ? i : Math.max(0, rows.length - 1);
}

function cellHitCls(hit: boolean, secondary = false) {
  if (!hit) return "";
  return secondary
    ? "bg-blue-100/90 text-blue-800 font-bold dark:bg-blue-900/60 dark:text-blue-200 ring-1 ring-inset ring-blue-500/60"
    : "bg-amber-100/95 text-amber-900 font-bold dark:bg-amber-900/50 dark:text-amber-200 ring-1 ring-inset ring-amber-500/70";
}

export function StdTablesModal({
  open,
  initialModule,
  initialDinPart2,
  live,
  onClose,
  onApplyDinSpec,
}: {
  open: boolean;
  initialModule: ModuleId;
  initialDinPart2?: boolean;
  live: StdTablesLiveCtx;
  onClose: () => void;
  onApplyDinSpec: (m: number, db: number, z: number) => void;
}) {
  const [data, setData] = useState<StdTablesPayload | null>(null);
  const [group, setGroup] = useState<GroupId>("gb88");
  const [sub, setSub] = useState<string>("fr");
  const [part2M100, setPart2M100] = useState<number>(300);
  const [part2View, setPart2View] = useState<Part2View>("insp");
  const [part2Rows, setPart2Rows] = useState<DinPart2RowDto[]>([]);
  const [filterText, setFilterText] = useState("");

  useEffect(() => {
    if (!open) return;
    if (!data) {
      api.getStdTables().then(setData).catch(() => {});
    }
    if (initialDinPart2 || initialModule === "Din5480") {
      setGroup("din");
      setSub(initialDinPart2 ? "part2" : "part2");
      const m100 = Math.round(live.dinM * 100);
      if (PART2_MODS.some(([k]) => k === m100)) setPart2M100(m100);
    } else if (initialModule === "Spline") {
      setGroup("gb3478");
      setSub("t23");
    } else {
      setGroup("gb88");
      setSub("fr");
    }
  }, [open, initialModule, initialDinPart2]);

  useEffect(() => {
    if (open && group === "din" && sub === "part2") {
      api.getDin5480Part2Rows(part2M100).then(setPart2Rows).catch(() => {});
    }
  }, [open, group, sub, part2M100]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  if (!open) return null;

  const subTabs: Record<GroupId, { id: string; label: string }[]> = {
    gb88: [
      { id: "fp", label: "表1 Fp" }, { id: "fr", label: "表2 Fr" }, { id: "fw", label: "表C1 Fw" },
      { id: "ff", label: "表4 ff" }, { id: "fpt", label: "表5 ±fpt" }, { id: "fpb", label: "表6 ±fpb" },
      { id: "fbeta", label: "表7 Fβ" }, { id: "fa", label: "表10 ±fa" },
    ],
    gb3478: [
      { id: "t22", label: "表22 Fβ" }, { id: "t23", label: "表23 esv" },
      { id: "t24", label: "表24 Die径向偏差" }, { id: "t25", label: "表25 IT10~12" }, { id: "b1", label: "表B.1 Fr跳动" },
    ],
    din: [
      { id: "part2", label: "5480-2 规格速查(可代入)" },
      { id: "t1", label: "表1 优选(dB 6~58)" }, { id: "t2", label: "表2 优选(dB 60~500)" },
      { id: "t7dev", label: "表7(上) Ae/As偏差" }, { id: "t7tg", label: "表7(下) TG公差" },
      { id: "t4", label: "表4 cFmin" }, { id: "t59", label: "表5 顶根 & 表9 配合" }, { id: "t38", label: "表3/5480-2表1/表8" },
    ],
  };

  const switchGroup = (g: GroupId) => {
    setGroup(g);
    setSub(subTabs[g][0].id);
  };

  const renderThresholdTable = (rows: { bound: number; vals: number[] }[], rowTitle: string, h1: number, h2: number, col: number, colLabels?: string[]) => {
    const hdrs = colLabels ?? Array.from({ length: rows[0]?.vals.length ?? 12 }, (_, i) => `${i + 1}级`);
    return (
      <table className="w-full border-collapse text-[12px] num font-mono">
        <thead className="sticky top-0 bg-[var(--bg-subtle)] z-10">
          <tr className="border-b border-[var(--border-hairline)]">
            <th className="py-2 px-2.5 text-left font-sans font-semibold">{rowTitle}</th>
            {hdrs.map((h, i) => (
              <th key={i} className="py-2 px-2 text-right font-sans font-semibold">{h}</th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-[var(--border-hairline)]">
          {rows.map((r, ri) => {
            const prev = ri > 0 ? rows[ri - 1].bound : null;
            const lbl = prev === null ? `≤ ${fmtC(r.bound)}` : `>${fmtC(prev)} ~ ${fmtC(r.bound)}`;
            return (
              <tr key={ri} className="hover:bg-[var(--bg-hover)]/50">
                <td className="py-1.5 px-2.5 whitespace-nowrap text-[var(--ink-secondary)]">{lbl}</td>
                {r.vals.map((v, ci) => {
                  const hit1 = ri === h1 && ci === col;
                  const hit2 = ri === h2 && ci === col;
                  return (
                    <td key={ci} className={`py-1.5 px-2 text-right ${cellHitCls(hit1 || hit2, !hit1 && hit2)}`}>
                      {fmtC(v)}
                    </td>
                  );
                })}
              </tr>
            );
          })}
        </tbody>
      </table>
    );
  };

  const renderMd32Table = (rows: number[][], col: number) => (
    <table className="w-full border-collapse text-[12px] num font-mono">
      <thead className="sticky top-0 bg-[var(--bg-subtle)] z-10">
        <tr className="border-b border-[var(--border-hairline)]">
          <th className="py-2 px-2.5 text-left font-sans font-semibold">分度圆 d / 模数 mn</th>
          {Array.from({ length: 12 }, (_, i) => (
            <th key={i} className="py-2 px-2 text-right font-sans font-semibold">{i + 1}级</th>
          ))}
        </tr>
      </thead>
      <tbody className="divide-y divide-[var(--border-hairline)]">
        {rows.map((vals, ri) => (
          <tr key={ri} className="hover:bg-[var(--bg-hover)]/50">
            <td className="py-1.5 px-2.5 whitespace-nowrap text-[var(--ink-secondary)]">{MD32_LABELS[ri]}</td>
            {vals.map((v, ci) => {
              const hit1 = ri === live.mdRow1 && ci === col;
              const hit2 = ri === live.mdRow2 && ci === col;
              return (
                <td key={ci} className={`py-1.5 px-2 text-right ${cellHitCls(hit1 || hit2, !hit1 && hit2)}`}>
                  {fmtC(v)}
                </td>
              );
            })}
          </tr>
        ))}
      </tbody>
    </table>
  );

  const curPart2Meta = PART2_MODS.find(([k]) => k === part2M100) || [300, "3", 22, 23];
  const filteredPart2 = filterText.trim()
    ? part2Rows.filter((r) => `${r.db} ${r.z}`.includes(filterText.trim()))
    : part2Rows;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/45 backdrop-blur-[2px] p-4" onClick={onClose}>
      <div
        className="w-full max-w-[1180px] h-[86vh] rounded-2xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] shadow-2xl flex flex-col overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Modal Header */}
        <div className="flex items-center justify-between gap-4 px-5 py-3.5 border-b border-[var(--border-hairline)]">
          <div className="flex items-center gap-2.5">
            <BookOpen className="w-5 h-5 text-blue-600 dark:text-blue-400" />
            <div>
              <h2 className="text-[15px] font-semibold text-[var(--ink-primary)]">标准查表参考</h2>
              <p className="text-[11.5px] text-[var(--ink-muted)]">程序内置官方原表 · 自动高亮当前参数命中格 · 支持对照纸质标准抽查</p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            {(
              [
                ["gb88", "GB 10095-88 齿轮"],
                ["gb3478", "GB/T 3478.1-2008 花键"],
                ["din", "DIN 5480-1 & 5480-2"],
              ] as [GroupId, string][]
            ).map(([gid, lbl]) => (
              <button
                key={gid}
                type="button"
                onClick={() => switchGroup(gid)}
                className={`px-3 py-1.5 rounded-lg text-[12.5px] font-medium cursor-pointer transition-all ${
                  group === gid
                    ? "bg-blue-600 text-white shadow-xs"
                    : "bg-[var(--bg-subtle)] text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                }`}
              >
                {lbl}
              </button>
            ))}
            <button
              type="button"
              onClick={onClose}
              className="p-1.5 rounded-lg text-[var(--ink-muted)] hover:text-[var(--ink-primary)] hover:bg-[var(--bg-hover)] cursor-pointer ml-2"
              aria-label="关闭"
            >
              <X className="w-5 h-5" />
            </button>
          </div>
        </div>

        {/* Sub-table strip */}
        <div className="flex flex-wrap items-center justify-between gap-2 px-5 py-2.5 bg-[var(--bg-subtle)]/60 border-b border-[var(--border-hairline)]">
          <div className="flex flex-wrap items-center gap-1">
            {subTabs[group].map((st) => (
              <button
                key={st.id}
                type="button"
                onClick={() => setSub(st.id)}
                className={`px-2.5 py-1 rounded-md text-[12px] cursor-pointer transition-colors ${
                  sub === st.id
                    ? "bg-[var(--bg-surface)] text-blue-600 dark:text-blue-400 font-semibold border border-[var(--border-hairline)] shadow-2xs"
                    : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
                }`}
              >
                {st.label}
              </button>
            ))}
          </div>
          <span className="inline-flex items-center gap-1.5 text-[11.5px] px-2 py-0.5 rounded bg-amber-100/90 text-amber-900 dark:bg-amber-900/40 dark:text-amber-200 border border-amber-300/70">
            高亮格 = 当前命中值
          </span>
        </div>

        {/* DIN 5480-2 规格速查工具条 */}
        {group === "din" && sub === "part2" && (
          <div className="flex flex-wrap items-center justify-between gap-3 px-5 py-2.5 border-b border-[var(--border-hairline)] bg-[var(--bg-surface)]">
            <div className="flex flex-wrap items-center gap-2.5">
              <span className="text-[12.5px] font-semibold">选择模数 m：</span>
              <select
                value={part2M100}
                onChange={(e) => setPart2M100(parseInt(e.target.value, 10))}
                className="h-7 px-2.5 rounded-md text-[12.5px] bg-[var(--bg-subtle)] border border-[var(--border-strong)] cursor-pointer"
              >
                {PART2_MODS.map(([k, s, tn, ti]) => (
                  <option key={k} value={k}>
                    m = {s} mm（表 {tn} 公称 / 表 {ti} 检验）
                  </option>
                ))}
              </select>
              <div className="inline-flex p-0.5 rounded-lg bg-[var(--bg-subtle)] border border-[var(--border-hairline)]">
                {(
                  [
                    ["insp", "检验尺寸表 (表3~33)"],
                    ["nom", "公称尺寸表 (表2~32)"],
                    ["both", "合并双表"],
                  ] as [Part2View, string][]
                ).map(([vid, lbl]) => (
                  <button
                    key={vid}
                    type="button"
                    onClick={() => setPart2View(vid)}
                    className={`px-2.5 py-1 rounded-md text-[12px] cursor-pointer ${
                      part2View === vid
                        ? "bg-[var(--bg-surface)] text-blue-600 dark:text-blue-400 font-semibold shadow-2xs"
                        : "text-[var(--ink-secondary)]"
                    }`}
                  >
                    {lbl}
                  </button>
                ))}
              </div>
            </div>
            <div className="relative">
              <Search className="w-3.5 h-3.5 text-[var(--ink-muted)] absolute left-2.5 top-1/2 -translate-y-1/2" />
              <input
                type="text"
                placeholder="筛选 dB 或 z..."
                value={filterText}
                onChange={(e) => setFilterText(e.target.value)}
                className="h-7 pl-8 pr-2.5 w-36 rounded-md text-[12px] bg-[var(--bg-subtle)] border border-[var(--border-hairline)] outline-none focus:border-blue-500"
              />
            </div>
          </div>
        )}

        {/* Table Body */}
        <div className="flex-1 overflow-auto p-4">
          {!data ? (
            <div className="text-center py-12 text-[var(--ink-muted)]">正在加载官方标准表...</div>
          ) : (
            <>
              {group === "gb88" && sub === "fp" && renderThresholdTable(data.gb88_fp, "分度圆 d (mm)", thresholdIdx(data.gb88_fp, live.gearD1), thresholdIdx(data.gb88_fp, live.gearD2), live.gearG1 - 1)}
              {group === "gb88" && sub === "fw" && renderThresholdTable(data.gb88_fw, "分度圆 d (mm)", thresholdIdx(data.gb88_fw, live.gearD1), thresholdIdx(data.gb88_fw, live.gearD2), live.gearG1 - 1)}
              {group === "gb88" && sub === "fbeta" && renderThresholdTable(data.gb88_fbeta, "齿宽 b (mm)", thresholdIdx(data.gb88_fbeta, live.gearB1), thresholdIdx(data.gb88_fbeta, live.gearB2), live.gearG3 - 1)}
              {group === "gb88" && sub === "fa" && renderThresholdTable(data.gb88_fa, "中心距 a (mm)", thresholdIdx(data.gb88_fa, live.gearAPrime), -1, Math.min(Math.max(live.gearGfa - 5, 0), 5), ["5级", "6级", "7级", "8级", "9级", "10级"])}
              {group === "gb88" && sub === "fr" && renderMd32Table(data.gb88_fr, live.gearG1 - 1)}
              {group === "gb88" && sub === "ff" && renderMd32Table(data.gb88_ff, live.gearG2 - 1)}
              {group === "gb88" && sub === "fpt" && renderMd32Table(data.gb88_fpt, live.gearG2 - 1)}
              {group === "gb88" && sub === "fpb" && renderMd32Table(data.gb88_fpb, live.gearG2 - 1)}

              {group === "gb3478" && sub === "t22" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      {["精度等级", "L≤10", "L≤20", "L≤35", "L≤50", "L≤70", "L≤100"].map((h) => (
                        <th key={h} className="py-2 px-3 text-right first:text-left font-sans font-semibold">{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.gb3478_t22_fbeta.map((row, ri) => {
                      const lIdx = live.splineL <= 10 ? 0 : live.splineL <= 20 ? 1 : live.splineL <= 35 ? 2 : live.splineL <= 50 ? 3 : live.splineL <= 70 ? 4 : 5;
                      return (
                        <tr key={ri}>
                          <td className="py-1.5 px-3 font-sans font-semibold">{ri + 4} 级</td>
                          {row.map((v, ci) => (
                            <td key={ci} className={`py-1.5 px-3 text-right ${cellHitCls(ri === live.splineGrade - 4 && ci === lIdx)}`}>{fmtC(v)}</td>
                          ))}
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              )}

              {group === "gb3478" && sub === "t23" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      {["分度圆 D (mm)", "d", "e", "f", "h", "js", "k"].map((h) => (
                        <th key={h} className="py-2 px-3 text-right first:text-left font-sans font-semibold">{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.gb3478_t23_esv.map((row, ri) => (
                      <tr key={ri}>
                        <td className="py-1.5 px-3 text-[var(--ink-secondary)]">{D15_LABELS[ri]}</td>
                        {row.map((v, ci) => (
                          <td key={ci} className="py-1.5 px-3 text-right">{ci === 4 ? `±${v}` : `${v > 0 ? "+" : ""}${v}`}</td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {group === "gb3478" && sub === "t24" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      {["分度圆 D", "d 30°", "d 37.5°", "d 45°", "e 30°", "e 37.5°", "e 45°", "f 30°", "f 37.5°", "f 45°"].map((h) => (
                        <th key={h} className="py-2 px-2 text-right first:text-left font-sans font-semibold">{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.gb3478_t24_die.map((blk, ri) => (
                      <tr key={ri}>
                        <td className="py-1.5 px-2 text-[var(--ink-secondary)]">{D15_LABELS[ri]}</td>
                        {blk.flat().map((v, ci) => (
                          <td key={ci} className="py-1.5 px-2 text-right">{v > 0 ? "+" : ""}{v}</td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {group === "gb3478" && sub === "t25" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      {["直径分段 (mm)", "IT10 (µm)", "IT11 (µm)", "IT12 (µm)"].map((h) => (
                        <th key={h} className="py-2 px-3 text-right first:text-left font-sans font-semibold">{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.gb3478_t25_it.map((row, ri) => (
                      <tr key={ri}>
                        <td className="py-1.5 px-3 text-[var(--ink-secondary)]">{D15_LABELS[ri]}</td>
                        {row.map((v, ci) => <td key={ci} className="py-1.5 px-3 text-right">{v}</td>)}
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {group === "gb3478" && sub === "b1" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      {["模数 m", "分度圆 D", "A 级", "B 级", "C 级", "D 级"].map((h) => (
                        <th key={h} className="py-2 px-3 text-right first:text-left font-sans font-semibold">{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.gb3478_b1_fr.flatMap((mGrp, mi) =>
                      mGrp.map((vals, di) => (
                        <tr key={`${mi}-${di}`}>
                          <td className="py-1.5 px-3 text-[var(--ink-secondary)]">{["m ≤ 3", "3 < m ≤ 6", "m > 6"][mi]}</td>
                          <td className="py-1.5 px-3 text-[var(--ink-secondary)]">{["D ≤ 125", "125 < D ≤ 400", "400 < D ≤ 800", "D > 800"][di]}</td>
                          {vals.map((v, gi) => <td key={gi} className="py-1.5 px-3 text-right">{v}</td>)}
                        </tr>
                      ))
                    )}
                  </tbody>
                </table>
              )}

              {group === "din" && sub === "part2" && (
                <div className="space-y-2">
                  {part2M100 === 600 && (
                    <div className="px-3 py-2 rounded-lg bg-amber-50 border border-amber-200 text-amber-900 dark:bg-amber-950/40 dark:border-amber-800 dark:text-amber-200 text-[12px]">
                      勘误说明：DIN 5480-2:2005 原版表 28 中 dB=300, z=48 误按 dB=296 印刷（df2 印为 296），同页表 29 检验值与本程序公式均为 dB=300 精确值。
                    </div>
                  )}
                  <p className="text-[12px] text-[var(--ink-muted)]">
                    DIN 5480-2:2005-11 表 {curPart2Meta[2]} &amp; 表 {curPart2Meta[3]}（m = {curPart2Meta[1]} mm，共 {filteredPart2.length} 组规格）
                  </p>
                  <table className="w-full border-collapse text-[12px] num font-mono">
                    <thead className="sticky top-0 bg-[var(--bg-subtle)] z-10">
                      <tr className="border-b border-[var(--border-hairline)]">
                        <th className="py-2 px-2 text-left font-sans font-semibold">操作</th>
                        <th className="py-2 px-2 text-right font-sans font-semibold">dB</th>
                        <th className="py-2 px-2 text-right font-sans font-semibold">z</th>
                        {(part2View === "nom" || part2View === "both") &&
                          ["d", "db", "x1·m", "e2=s1", "df2", "Adf2", "dFf2", "da2", "da1", "dFf1", "df1", "Adf1"].map((h) => (
                            <th key={h} className="py-2 px-2 text-right font-sans font-semibold">{h}</th>
                          ))}
                        {(part2View === "insp" || part2View === "both") &&
                          ["DM2(内)", "M2(内)", "A*M2", "DM1(外)", "M1(外)", "A*M1", "k", "Wk"].map((h) => (
                            <th key={h} className="py-2 px-2 text-right font-sans font-semibold">{h}</th>
                          ))}
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-[var(--border-hairline)]">
                      {filteredPart2.map((r) => {
                        const hit = Math.abs(live.dinM - part2M100 / 100) < 1e-3 && Math.abs(live.dinDb - r.db) < 0.5;
                        return (
                          <tr key={`${r.db}-${r.z}`} className={`hover:bg-[var(--bg-hover)]/60 ${hit ? "bg-amber-50/70 dark:bg-amber-950/30" : ""}`}>
                            <td className="py-1 px-2">
                              <button
                                type="button"
                                onClick={() => {
                                  onApplyDinSpec(part2M100 / 100, r.db, r.z);
                                  onClose();
                                }}
                                className="px-2 py-0.5 rounded bg-blue-600 hover:bg-blue-700 text-white font-sans text-[11px] font-medium cursor-pointer"
                              >
                                代入
                              </button>
                            </td>
                            <td className={`py-1 px-2 text-right font-semibold ${cellHitCls(hit)}`}>{r.db}</td>
                            <td className={`py-1 px-2 text-right ${cellHitCls(hit)}`}>{r.z}</td>
                            {(part2View === "nom" || part2View === "both") && (
                              <>
                                <td className="py-1 px-2 text-right">{fmtC(r.d)}</td>
                                <td className="py-1 px-2 text-right">{r.db_circ.toFixed(3)}</td>
                                <td className="py-1 px-2 text-right">{r.xm >= 0 ? "+" : ""}{r.xm.toFixed(3)}</td>
                                <td className="py-1 px-2 text-right">{r.e2.toFixed(3)}</td>
                                <td className="py-1 px-2 text-right">{fmtC(r.df2)}</td>
                                <td className="py-1 px-2 text-right">+{r.adf2.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.dff2.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.da2.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.da1.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.dff1.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.df1.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.adf1.toFixed(2)}</td>
                              </>
                            )}
                            {(part2View === "insp" || part2View === "both") && (
                              <>
                                <td className="py-1 px-2 text-right">{r.dm2.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right font-semibold">{r.m2.toFixed(3)}</td>
                                <td className="py-1 px-2 text-right">{r.a_star_m2.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.dm1.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right font-semibold">{r.m1.toFixed(3)}</td>
                                <td className="py-1 px-2 text-right">{r.a_star_m1.toFixed(2)}</td>
                                <td className="py-1 px-2 text-right">{r.k}</td>
                                <td className="py-1 px-2 text-right font-semibold">{r.wk.toFixed(3)}</td>
                              </>
                            )}
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                </div>
              )}

              {group === "din" && (sub === "t1" || sub === "t2") && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)] z-10">
                    <tr className="border-b border-[var(--border-hairline)]">
                      <th className="py-2 px-2 text-left font-sans font-semibold">dB \ m</th>
                      {(sub === "t1" ? data.din_t1_mods : data.din_t2_mods).map((mv) => (
                        <th key={mv} className={`py-2 px-2 text-center font-sans font-semibold ${cellHitCls(Math.abs(live.dinM - mv) < 1e-3, true)}`}>{mv}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {(sub === "t1" ? data.din_t1_rows : data.din_t2_rows).map((row) => {
                      const dbHit = Math.abs(live.dinDb - row.db) < 0.5;
                      const mods = sub === "t1" ? data.din_t1_mods : data.din_t2_mods;
                      return (
                        <tr key={row.db} className="hover:bg-[var(--bg-hover)]/50">
                          <td className={`py-1 px-2 font-semibold ${cellHitCls(dbHit, true)}`}>{row.db}</td>
                          {row.cells.map((c, ci) => (
                            <td key={ci} className={`py-1 px-2 text-center ${cellHitCls(dbHit && Math.abs(live.dinM - mods[ci]) < 1e-3)}`}>{c}</td>
                          ))}
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              )}

              {group === "din" && sub === "t7dev" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      <th className="py-2 px-2 text-left font-sans font-semibold">外(W)</th>
                      <th className="py-2 px-2 text-left font-sans font-semibold">内(N)</th>
                      {["列0(200)", "列1(180)", "列2(160)", "列3(140)", "列4(125)", "列5(110)", "列6(100)", "列7(90)", "列8(80)"].map((h, ci) => (
                        <th key={h} className={`py-2 px-2 text-right font-sans font-semibold ${cellHitCls(ci === live.dinDevColIdx, true)}`}>{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.din_t7_dev.map((row) => {
                      const rHit = live.dinPart === "External" ? row.ext_code === live.dinZoneCode : row.int_code === live.dinZoneCode;
                      return (
                        <tr key={row.ext_code} className="hover:bg-[var(--bg-hover)]/50">
                          <td className="py-1.5 px-2 font-semibold">{row.ext_code}</td>
                          <td className="py-1.5 px-2 font-semibold">{row.int_code}</td>
                          {row.vals.map((v, ci) => (
                            <td key={ci} className={`py-1.5 px-2 text-right ${cellHitCls(rHit && ci === live.dinDevColIdx)}`}>{v > 0 ? "+" : ""}{v}</td>
                          ))}
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              )}

              {group === "din" && sub === "t7tg" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      {["行号", "TG", "Tact", "Teff", "fp", "Fp", "Fα", "Fβ≤50", "Fβ≤100", "Fβ≤200"].map((h) => (
                        <th key={h} className="py-2 px-2.5 text-right font-sans font-semibold">{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.din_t7_tg.map((r, ri) => {
                      const hit = ri === live.dinTgRowIdx;
                      return (
                        <tr key={ri} className={hit ? "bg-amber-100/80 dark:bg-amber-900/40 font-bold" : "hover:bg-[var(--bg-hover)]/50"}>
                          <td className="py-1.5 px-2.5 text-right">{ri + 1}</td>
                          {[r.tg, r.t_act, r.t_eff, r.f_p, r.fp_cum, r.f_alpha, r.f_beta_50, r.f_beta_100, r.f_beta_200].map((v, ci) => (
                            <td key={ci} className="py-1.5 px-2.5 text-right">{fmtC(v)}</td>
                          ))}
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              )}

              {group === "din" && sub === "t4" && (
                <table className="w-full border-collapse text-[12px] num font-mono">
                  <thead className="sticky top-0 bg-[var(--bg-subtle)]">
                    <tr className="border-b border-[var(--border-hairline)]">
                      {["基准直径 dB (mm)", "m = 0.5 ~ 1.5", "m = 1.75 ~ 4", "m = 5 ~ 10"].map((h) => (
                        <th key={h} className="py-2 px-3 text-right first:text-left font-sans font-semibold">{h}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[var(--border-hairline)]">
                    {data.din_t4_cfmin.map((row, ri) => (
                      <tr key={ri}>
                        <td className="py-1.5 px-3 text-[var(--ink-secondary)]">{["dB ≤ 12", "12 < dB ≤ 25", "25 < dB ≤ 50", "50 < dB ≤ 100", "100 < dB ≤ 200", "200 < dB ≤ 400", "dB > 400"][ri]}</td>
                        {row.map((v, ci) => (
                          <td key={ci} className={`py-1.5 px-3 text-right ${cellHitCls(ri === live.dinDbBandIdx && ci === live.dinModBandIdx)}`}>{fmtC(v)}</td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {group === "din" && sub === "t59" && (
                <div className="space-y-6">
                  <div>
                    <h3 className="text-[13.5px] font-semibold mb-2">DIN 5480-1:2006 表 5：齿顶圆与齿根圆推荐公差及偏差</h3>
                    <table className="w-full border-collapse text-[12.5px]">
                      <thead>
                        <tr className="bg-[var(--bg-subtle)] border-b border-[var(--border-hairline)]">
                          {["直径项目", "齿侧定心 (Flank)", "大径定心 (9H/9e)", "小径定心 (9H/9e)"].map((h) => (
                            <th key={h} className="py-2 px-3 text-left font-semibold">{h}</th>
                          ))}
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-[var(--border-hairline)] font-mono text-[12px]">
                        {[
                          ["内花键齿顶圆 da2", "H11", "H11", "H7"],
                          ["外花键齿顶圆 da1", "h11", "h6", "h11"],
                          ["内花键齿根圆偏差 df2", "Adf2 = +(0.2·m + 1.73·(Ae+TG)) [9H]", "H7", "H14"],
                          ["外花键齿根圆偏差 df1 (切削)", "Adf1 = -(0.2·m + 1.73·(-As+TG)) [11a]", "h14", "h6"],
                          ["外花键齿根圆偏差 df1 (冷轧)", "Adf1 = -0.76·m (max.)", "h14", "h6"],
                        ].map((r, i) => (
                          <tr key={i}>
                            <td className="py-1.5 px-3 font-sans font-medium">{r[0]}</td>
                            <td className="py-1.5 px-3">{r[1]}</td>
                            <td className="py-1.5 px-3">{r[2]}</td>
                            <td className="py-1.5 px-3">{r[3]}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                  <div>
                    <h3 className="text-[13.5px] font-semibold mb-2">DIN 5480-1:2006 表 9：推荐配合类型组合</h3>
                    <table className="w-full border-collapse text-[12.5px]">
                      <thead>
                        <tr className="bg-[var(--bg-subtle)] border-b border-[var(--border-hairline)]">
                          {["配合类型", "内花键 (Hub)", "外花键 (Shaft)"].map((h) => (
                            <th key={h} className="py-2 px-3 text-left font-semibold">{h}</th>
                          ))}
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-[var(--border-hairline)] font-mono text-[12px]">
                        {[
                          ["粗过盈配合 (Rough interference)", "9H", "9v"],
                          ["精过盈配合 (Fine interference)", "7H / 8H", "7p / 8s"],
                          ["粗过渡配合 (Rough transitional)", "9H", "9p"],
                          ["精过渡配合 (Fine transitional)", "7H / 8H", "7m / 8n"],
                          ["粗间隙配合 (Rough free)", "9H", "9g / 9e / 9d / 10c / 11a"],
                          ["精间隙配合 (Fine free)", "7H / 8H", "7h / 7g / 8f"],
                        ].map((r, i) => (
                          <tr key={i}>
                            <td className="py-1.5 px-3 font-sans font-medium">{r[0]}</td>
                            <td className="py-1.5 px-3">{r[1]}</td>
                            <td className="py-1.5 px-3">{r[2]}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              )}

              {group === "din" && sub === "t38" && (
                <div className="space-y-6">
                  <div>
                    <h3 className="text-[13.5px] font-semibold mb-2">DIN 5480-2:2005 表 1：各模数最小齿根圆角 ρFmin / 冷轧 ρF 与 A*Wk</h3>
                    <table className="w-full border-collapse text-[12px] num font-mono">
                      <thead>
                        <tr className="bg-[var(--bg-subtle)] border-b border-[var(--border-hairline)]">
                          {["模数 m (mm)", "切削最小圆角 ρFmin (mm)", "冷轧圆角 ρF (mm)", "公法线系数 A*Wk"].map((h) => (
                            <th key={h} className="py-2 px-3 text-right first:text-left font-sans font-semibold">{h}</th>
                          ))}
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-[var(--border-hairline)]">
                        {data.din2_t1.map((r) => {
                          const hit = Math.abs(live.dinM - r.m) < 1e-3;
                          return (
                            <tr key={r.m} className={hit ? "bg-amber-100/80 dark:bg-amber-900/40 font-bold" : ""}>
                              <td className="py-1.5 px-3">{r.m}</td>
                              <td className="py-1.5 px-3 text-right">{r.rho_f_min}</td>
                              <td className="py-1.5 px-3 text-right">{r.rho_f_cold}</td>
                              <td className="py-1.5 px-3 text-right">{r.a_star_wk}</td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                </div>
              )}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
