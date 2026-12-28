import React from "react";
import type { GearResult } from "../types";

export interface SplineFitData {
  nominal: number;
  eVmin: number;
  eMin: number;
  eMax: number;
  sMin: number;
  sMax: number;
  sVmax: number;
  intLabel: string;
  extLabel: string;
  actName: string;
  effName: string;
}

function niceStep(spanDiv: number): number {
  if (!Number.isFinite(spanDiv) || spanDiv <= 1e-9) return 0.01;
  const p = Math.pow(10, Math.floor(Math.log10(spanDiv)));
  const n = spanDiv / p;
  for (const c of [1, 2, 2.5, 5, 10]) {
    if (c >= n - 1e-9) return c * p;
  }
  return 10 * p;
}

/** 内外花键公差带与理论配合间隙 SVG 分析图（Retina 矢量，零文字重叠） */
export function SplineFitAnalysis({ data, dark }: { data: SplineFitData; dark: boolean }) {
  const gapMin = data.eVmin - data.sVmax;
  const gapMax = data.eMax - data.sMin;
  const gapAvg = 0.5 * (gapMin + gapMax);

  const nature =
    gapMin >= -1e-7 && gapMax > 0
      ? { text: "间隙配合", tone: "ok" as const }
      : gapMax > 1e-7
      ? { text: "过渡配合", tone: "warn" as const }
      : { text: "过盈配合", tone: "bad" as const };

  const chipTone = (tone: "ok" | "warn" | "bad" | "neu") => {
    if (tone === "ok")
      return "bg-emerald-50/90 border-emerald-200 text-emerald-700 dark:bg-emerald-950/40 dark:border-emerald-800 dark:text-emerald-300";
    if (tone === "warn")
      return "bg-amber-50/90 border-amber-200 text-amber-800 dark:bg-amber-950/40 dark:border-amber-800 dark:text-amber-300";
    if (tone === "bad")
      return "bg-rose-50/90 border-rose-200 text-rose-700 dark:bg-rose-950/40 dark:border-rose-800 dark:text-rose-300";
    return "bg-[var(--bg-subtle)] border-[var(--border-hairline)] text-[var(--ink-primary)]";
  };

  // SVG 坐标系 760 x 244
  const W = 760;
  const H = 244;
  const ml = 112;
  const mr = 28;
  const plotL = ml;
  const plotR = W - mr;
  const plotW = plotR - plotL;

  const vals = [data.nominal, data.eVmin, data.eMin, data.eMax, data.sMin, data.sMax, data.sVmax];
  let lo = Math.min(...vals);
  let hi = Math.max(...vals);
  const span = Math.max(hi - lo, 0.01);
  const pad = span * 0.14 + 0.002;
  lo -= pad;
  hi += pad;

  const mapX = (v: number) => plotL + ((v - lo) / (hi - lo)) * plotW;

  const topY = 26;
  const hubY = 66;
  const barH = 26;
  const shaftY = hubY + barH + 42;
  const axisY = H - 30;

  const step = niceStep((hi - lo) / 5);
  const ticks: number[] = [];
  let t = Math.ceil(lo / step) * step;
  while (t <= hi + 1e-9 && ticks.length < 12) {
    ticks.push(t);
    t += step;
  }

  const hx0 = mapX(data.eVmin);
  const hx1 = mapX(data.eMin);
  const hx2 = mapX(data.eMax);
  const sx0 = mapX(data.sMin);
  const sx1 = mapX(data.sMax);
  const sx2 = mapX(data.sVmax);
  const xNom = mapX(data.nominal);

  const gy1 = hubY + barH + 7;
  const gy2 = shaftY - 7;
  const gmid = 0.5 * (gy1 + gy2);
  const gapCol = gapMin >= -1e-7 ? (dark ? "#34d399" : "#059669") : dark ? "#f87171" : "#dc2626";
  const gapLbl = gapMin >= -1e-7 ? `最小间隙 ${gapMin >= 0 ? "+" : ""}${gapMin.toFixed(3)} mm` : `最小过盈 ${gapMin.toFixed(3)} mm`;
  const gapSpan = Math.abs(hx0 - sx2);
  const gxL = Math.min(hx0, sx2);
  const gxR = Math.max(hx0, sx2);
  const estLblW = gapLbl.length * 7.2 + 12;

  let gapPlacement: { x: number; anchor: "middle" | "start" | "end"; pill: boolean };
  if (gapSpan >= estLblW + 16) {
    gapPlacement = { x: 0.5 * (gxL + gxR), anchor: "middle", pill: true };
  } else if (gxR + 10 + estLblW <= plotR) {
    gapPlacement = { x: gxR + 10, anchor: "start", pill: false };
  } else {
    gapPlacement = { x: Math.max(plotL + 4, gxL - 10), anchor: "end", pill: false };
  }

  const hubCol = dark ? "#fb923c" : "#c2410c";
  const hubSoft = dark ? "#431407" : "#ffedd5";
  const shaftCol = dark ? "#60a5fa" : "#2563eb";
  const shaftSoft = dark ? "#172554" : "#dbeafe";
  const gridCol = dark ? "#1e293b" : "#e2e8f0";
  const axisCol = dark ? "#475569" : "#94a3b8";
  const mutedCol = dark ? "#94a3b8" : "#64748b";
  const bgSvg = dark ? "#0f172a" : "#fcfdff";

  return (
    <div className="space-y-3">
      {/* 4 枚配合结论徽章 */}
      <div className="grid grid-cols-2 md:grid-cols-4 gap-2.5">
        <div className={`rounded-lg border px-3 py-2 flex items-center justify-between ${chipTone(gapMin >= -1e-7 ? "ok" : "bad")}`}>
          <span className="text-[12px] opacity-85">最小理论间隙</span>
          <span className="num font-bold text-[14px]">
            {gapMin >= 0 ? "+" : ""}
            {gapMin.toFixed(3)} mm
          </span>
        </div>
        <div className={`rounded-lg border px-3 py-2 flex items-center justify-between ${chipTone(gapMax >= -1e-7 ? "ok" : "bad")}`}>
          <span className="text-[12px] opacity-85">最大理论间隙</span>
          <span className="num font-bold text-[14px]">
            {gapMax >= 0 ? "+" : ""}
            {gapMax.toFixed(3)} mm
          </span>
        </div>
        <div className={`rounded-lg border px-3 py-2 flex items-center justify-between ${chipTone(nature.tone)}`}>
          <span className="text-[12px] opacity-85">配合性质</span>
          <span className="font-bold text-[13.5px]">{nature.text}</span>
        </div>
        <div className={`rounded-lg border px-3 py-2 flex items-center justify-between ${chipTone("neu")}`}>
          <span className="text-[12px] text-[var(--ink-muted)]">配合间隙均值</span>
          <span className="num font-bold text-[14px]">
            {gapAvg >= 0 ? "+" : ""}
            {gapAvg.toFixed(3)} mm
          </span>
        </div>
      </div>

      {/* 高清 SVG 矢量图 */}
      <div className="rounded-lg border border-[var(--border-hairline)] overflow-hidden">
        <svg viewBox={`0 0 ${W} ${H}`} className="w-full h-auto block select-none" style={{ background: bgSvg }}>
          <defs>
            <pattern id="hatchHub" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
              <line x1="0" y1="0" x2="0" y2="7" stroke={hubCol} strokeOpacity="0.42" strokeWidth="1.5" />
            </pattern>
            <pattern id="hatchShaft" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(-45)">
              <line x1="0" y1="0" x2="0" y2="7" stroke={shaftCol} strokeOpacity="0.42" strokeWidth="1.5" />
            </pattern>
          </defs>

          {/* 网格与刻度 */}
          {ticks.map((tk, i) => {
            const x = mapX(tk);
            if (x < plotL - 1 || x > plotR + 1) return null;
            return (
              <g key={i}>
                <line x1={x} y1={topY} x2={x} y2={axisY} stroke={gridCol} strokeWidth="1" />
                <line x1={x} y1={axisY} x2={x} y2={axisY + 5} stroke={axisCol} strokeWidth="1.2" />
                <text x={x} y={axisY + 18} textAnchor="middle" fill={mutedCol} fontSize="11" className="num">
                  {tk.toFixed(3)}
                </text>
              </g>
            );
          })}
          <line x1={plotL} y1={axisY} x2={plotR} y2={axisY} stroke={axisCol} strokeWidth="1.3" />

          {/* 公称虚线 */}
          <line x1={xNom} y1={topY} x2={xNom} y2={axisY} stroke={axisCol} strokeWidth="1.2" strokeDasharray="5 4" />
          <text x={xNom} y={16} textAnchor="middle" fill={mutedCol} fontSize="11.5" fontWeight="500" className="num">
            公称 e = s = {data.nominal.toFixed(3)} mm
          </text>

          {/* 左侧行标签 */}
          <text x={plotL - 12} y={hubY + 11} textAnchor="end" fill={hubCol} fontSize="12.5" fontWeight="600">
            {data.intLabel}
          </text>
          <text x={plotL - 12} y={hubY + 25} textAnchor="end" fill={mutedCol} fontSize="10.5">
            齿槽宽 e
          </text>
          <text x={plotL - 12} y={shaftY + 11} textAnchor="end" fill={shaftCol} fontSize="12.5" fontWeight="600">
            {data.extLabel}
          </text>
          <text x={plotL - 12} y={shaftY + 25} textAnchor="end" fill={mutedCol} fontSize="10.5">
            齿厚 s
          </text>

          {/* 内花键公差带 [e_vmin, e_max] */}
          <rect x={hx0} y={hubY} width={Math.max(hx2 - hx0, 2)} height={barH} rx="4" fill={hubSoft} />
          <rect x={hx1} y={hubY} width={Math.max(hx2 - hx1, 1)} height={barH} rx="3" fill="url(#hatchHub)" />
          <rect x={hx0} y={hubY} width={Math.max(hx2 - hx0, 2)} height={barH} rx="4" fill="none" stroke={hubCol} strokeWidth="1.4" />
          <line x1={hx0} y1={hubY - 5} x2={hx0} y2={hubY + barH + 5} stroke={hubCol} strokeWidth="3.2" strokeLinecap="round" />

          {/* 外花键公差带 [s_min, s_vmax] */}
          <rect x={sx0} y={shaftY} width={Math.max(sx2 - sx0, 2)} height={barH} rx="4" fill={shaftSoft} />
          <rect x={sx0} y={shaftY} width={Math.max(sx1 - sx0, 1)} height={barH} rx="3" fill="url(#hatchShaft)" />
          <rect x={sx0} y={shaftY} width={Math.max(sx2 - sx0, 2)} height={barH} rx="4" fill="none" stroke={shaftCol} strokeWidth="1.4" />
          <line x1={sx2} y1={shaftY - 5} x2={sx2} y2={shaftY + barH + 5} stroke={shaftCol} strokeWidth="3.2" strokeLinecap="round" />

          {/* 顶部标注（充足 16px 纵向间距） */}
          <g>
            <text x={hx0 + 4} y={hubY - 24} textAnchor="start" fill={mutedCol} fontSize="10.5">e_vmin</text>
            <text x={hx0 + 4} y={hubY - 9} textAnchor="start" fill={hubCol} fontSize="11.5" fontWeight="600" className="num">{data.eVmin.toFixed(3)}</text>
            {Math.abs(hx1 - hx0) > 54 && Math.abs(hx2 - hx1) > 54 && (
              <>
                <text x={hx1} y={hubY - 24} textAnchor="middle" fill={mutedCol} fontSize="10.5">e_min</text>
                <text x={hx1} y={hubY - 9} textAnchor="middle" fill={hubCol} fontSize="11.5" fontWeight="600" className="num">{data.eMin.toFixed(3)}</text>
              </>
            )}
            <text x={hx2 - 2} y={hubY - 24} textAnchor="end" fill={mutedCol} fontSize="10.5">e_max</text>
            <text x={hx2 - 2} y={hubY - 9} textAnchor="end" fill={hubCol} fontSize="11.5" fontWeight="600" className="num">{data.eMax.toFixed(3)}</text>
          </g>

          {/* 底部标注（充足 16px 纵向间距，下划线绝不贴字） */}
          <g>
            <text x={sx0 + 2} y={shaftY + barH + 16} textAnchor="start" fill={mutedCol} fontSize="10.5">s_min</text>
            <text x={sx0 + 2} y={shaftY + barH + 32} textAnchor="start" fill={shaftCol} fontSize="11.5" fontWeight="600" className="num">{data.sMin.toFixed(3)}</text>
            {Math.abs(sx1 - sx0) > 54 && Math.abs(sx2 - sx1) > 54 && (
              <>
                <text x={sx1} y={shaftY + barH + 16} textAnchor="middle" fill={mutedCol} fontSize="10.5">s_max</text>
                <text x={sx1} y={shaftY + barH + 32} textAnchor="middle" fill={shaftCol} fontSize="11.5" fontWeight="600" className="num">{data.sMax.toFixed(3)}</text>
              </>
            )}
            <text x={sx2 - 4} y={shaftY + barH + 16} textAnchor="end" fill={mutedCol} fontSize="10.5">s_vmax</text>
            <text x={sx2 - 4} y={shaftY + barH + 32} textAnchor="end" fill={shaftCol} fontSize="11.5" fontWeight="600" className="num">{data.sVmax.toFixed(3)}</text>
          </g>

          {/* 最小间隙/过盈指示括号 */}
          <line x1={sx2} y1={gy1} x2={sx2} y2={gy2} stroke={gapCol} strokeWidth="1.6" />
          <line x1={hx0} y1={gy1} x2={hx0} y2={gy2} stroke={gapCol} strokeWidth="1.6" />
          <line x1={sx2} y1={gmid} x2={hx0} y2={gmid} stroke={gapCol} strokeWidth="1.6" />
          {gapPlacement.pill && (
            <rect
              x={gapPlacement.x - estLblW * 0.5}
              y={gmid - 10}
              width={estLblW}
              height={20}
              rx="5"
              fill={bgSvg}
              stroke={gapCol}
              strokeWidth="1"
            />
          )}
          <text
            x={gapPlacement.x}
            y={gmid + 4}
            textAnchor={gapPlacement.anchor}
            fill={gapCol}
            fontSize="11.5"
            fontWeight="600"
            className="num"
          >
            {gapLbl}
          </text>
        </svg>
      </div>

      {/* 图例 */}
      <div className="flex flex-wrap items-center gap-x-5 gap-y-1 text-[11.5px] text-[var(--ink-muted)]">
        <span className="inline-flex items-center gap-1.5">
          <span className="w-3.5 h-2.5 rounded-xs border border-blue-500 bg-blue-500/20 inline-block" />
          斜纹段 = 实际公差带 {data.actName}（量棒/公法线实测）
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="w-3.5 h-2.5 rounded-xs border border-slate-400 bg-slate-200/60 dark:bg-slate-700/50 inline-block" />
          浅色段 = 作用公差 {data.effName}
        </span>
        <span>橙粗线 = 内花键作用极限 e_vmin</span>
        <span>蓝粗线 = 外花键作用极限 s_vmax</span>
      </div>
    </div>
  );
}

function invAngle(alpha: number): number {
  return Math.tan(alpha) - alpha;
}

/** 生成外齿轮真实渐开线齿廓 SVG 路径（phaseRad 为第 0 个齿中心线角度） */
function buildExternalGearPath(
  cx: number,
  cy: number,
  z: number,
  ra: number,
  rd: number,
  rb: number,
  rf: number,
  x: number,
  phaseRad: number,
  scale: number
): string {
  const teeth = Math.max(5, Math.round(z));
  const cosAt = Math.min(0.9995, Math.max(0.15, rb / Math.max(rd, 1e-6)));
  const alphaT = Math.acos(cosAt);
  const invAt = invAngle(alphaT);
  const pitchStep = (Math.PI * 2) / teeth;
  const halfPitch = Math.max(
    pitchStep * 0.14,
    Math.min(pitchStep * 0.38, Math.PI / (2 * teeth) + (2 * x * Math.tan(alphaT)) / teeth)
  );

  const rStart = Math.max(rf, rb);
  const rTip = Math.max(ra, rStart + 1e-4);
  const steps = teeth > 75 ? 3 : 5;

  const thetaAt = (r: number) => {
    const c = Math.min(1, Math.max(-1, rb / Math.max(r, rb)));
    const invR = invAngle(Math.acos(c));
    return Math.max(0.0005, halfPitch + invAt - invR);
  };

  const thetaBase = thetaAt(rStart);
  const pts: string[] = [];
  const pushPt = (r: number, ang: number) => {
    const px = cx + Math.cos(ang) * r * scale;
    const py = cy + Math.sin(ang) * r * scale;
    pts.push(`${pts.length === 0 ? "M" : "L"}${px.toFixed(2)},${py.toFixed(2)}`);
  };

  for (let i = 0; i < teeth; i++) {
    const center = phaseRad + i * pitchStep;
    const rootHalf = Math.min(pitchStep * 0.44, thetaBase + (rf < rb ? 0.015 * pitchStep : 0));

    // 齿根圆过渡起点
    pushPt(rf, center - rootHalf);
    if (rf < rb) {
      pushPt(rb, center - thetaBase);
    }
    // 左侧渐开线齿廓（由基圆/齿根圆到齿顶圆）
    for (let s = 1; s <= steps; s++) {
      const r = rStart + ((rTip - rStart) * s) / steps;
      pushPt(r, center - thetaAt(r));
    }
    // 右侧渐开线齿廓（由齿顶圆回落到基圆/齿根圆）
    for (let s = steps; s >= 1; s--) {
      const r = rStart + ((rTip - rStart) * s) / steps;
      pushPt(r, center + thetaAt(r));
    }
    if (rf < rb) {
      pushPt(rb, center + thetaBase);
    }
    pushPt(rf, center + rootHalf);
  }
  pts.push("Z");
  return pts.join(" ");
}

/** 生成内齿轮真实渐开线齿圈 SVG 路径（phaseRad 为第 0 个齿槽中心线角度，采用 evenodd 填充） */
function buildInternalGearPath(
  cx: number,
  cy: number,
  z: number,
  ra: number,
  rd: number,
  rb: number,
  rf: number,
  x: number,
  phaseRad: number,
  scale: number
): string {
  const teeth = Math.max(12, Math.round(z));
  const cosAt = Math.min(0.9995, Math.max(0.15, rb / Math.max(rd, 1e-6)));
  const alphaT = Math.acos(cosAt);
  const invAt = invAngle(alphaT);
  const pitchStep = (Math.PI * 2) / teeth;
  const halfSpacePitch = Math.max(
    pitchStep * 0.16,
    Math.min(pitchStep * 0.38, Math.PI / (2 * teeth) + (2 * x * Math.tan(alphaT)) / teeth)
  );

  const rTip = Math.max(ra, rb * 1.001);
  const rRoot = Math.max(rf, rTip + 1e-4);
  const rRim = rRoot + Math.max((rRoot - rTip) * 0.75, rRoot * 0.06);
  const steps = teeth > 75 ? 3 : 5;

  const phiAt = (r: number) => {
    const c = Math.min(1, Math.max(-1, rb / Math.max(r, rb)));
    const invR = invAngle(Math.acos(c));
    return Math.max(0.0005, halfSpacePitch - invAt + invR);
  };

  // 外缘圆（顺时针）
  const rimR = rRim * scale;
  const outer = `M${(cx - rimR).toFixed(2)},${cy.toFixed(2)} A${rimR.toFixed(2)},${rimR.toFixed(2)} 0 1,1 ${(cx + rimR).toFixed(2)},${cy.toFixed(2)} A${rimR.toFixed(2)},${rimR.toFixed(2)} 0 1,1 ${(cx - rimR).toFixed(2)},${cy.toFixed(2)} Z`;

  // 内齿廓（逆时针，绕每个齿槽中心展开）
  const pts: string[] = [];
  const pushPt = (r: number, ang: number) => {
    const px = cx + Math.cos(ang) * r * scale;
    const py = cy + Math.sin(ang) * r * scale;
    pts.push(`${pts.length === 0 ? "M" : "L"}${px.toFixed(2)},${py.toFixed(2)}`);
  };

  for (let i = 0; i < teeth; i++) {
    const spaceCenter = phaseRad + i * pitchStep;
    for (let s = 0; s <= steps; s++) {
      const r = rTip + ((rRoot - rTip) * s) / steps;
      pushPt(r, spaceCenter - phiAt(r));
    }
    for (let s = steps; s >= 0; s--) {
      const r = rTip + ((rRoot - rTip) * s) / steps;
      pushPt(r, spaceCenter + phiAt(r));
    }
  }
  pts.push("Z");
  return `${outer} ${pts.join(" ")}`;
}

/** 齿轮副啮合真实渐开线齿形矢量图（支持外啮合与内啮合） */
export function GearMeshDiagram({ res, dark }: { res: GearResult; dark: boolean }) {
  const W = 680;
  const H = 360;
  const isInt = res.mesh_type === "Internal";
  const r1a = res.g1.da * 0.5;
  const r1d = res.g1.d * 0.5;
  const r1f = res.g1.df * 0.5;
  const r1b = res.g1.db * 0.5;
  const r2a = res.g2.da * 0.5;
  const r2d = res.g2.d * 0.5;
  const r2f = res.g2.df * 0.5;
  const r2b = res.g2.db * 0.5;
  const r2Rim = isInt ? r2f + Math.max((r2f - r2a) * 0.75, r2f * 0.06) : r2a;
  const a = res.a_prime;

  // 外啮合：O1 在左，O2 在右；内啮合：O2 在左，O1 在右（偏心于 O2 内部右侧，节点 P 在 O1 右侧）
  const xMin = isInt ? -a - r2Rim : -r1a;
  const xMax = isInt ? -a + r2Rim : a + r2a;
  const yMax = Math.max(r1a, r2Rim);
  const spanX = Math.max(xMax - xMin, 10);
  const spanY = Math.max(2 * yMax, 10);
  const topPad = 36;
  const bottomPad = 48;
  const scale = Math.min((W - 64) / spanX, (H - topPad - bottomPad) / spanY);

  const cxMid = 0.5 * (xMin + xMax);
  const ox = W * 0.5 - cxMid * scale;
  const oy = topPad + (H - topPad - bottomPad) * 0.5;

  const c1x = ox;
  const c2x = isInt ? ox - a * scale : ox + a * scale;
  const pX = ox + res.g1.dw * 0.5 * scale;

  // 精确啮合相位：
  // 外啮合：小齿轮第 0 齿对准角度 0（朝右指节点 P）；大齿轮齿槽对准角度 π（朝左迎节点 P），即齿中心偏移 π + π/z2
  // 内啮合：小齿轮第 0 齿对准角度 0（朝右指节点 P）；内齿轮第 0 齿槽对准角度 0（在右侧与小齿轮啮合）
  const g1Path = buildExternalGearPath(c1x, oy, res.g1.z, r1a, r1d, r1b, r1f, res.g1.x, 0, scale);
  const g2Path = isInt
    ? buildInternalGearPath(c2x, oy, res.g2.z, r2a, r2d, r2b, r2f, res.g2.x, 0, scale)
    : buildExternalGearPath(
        c2x,
        oy,
        res.g2.z,
        r2a,
        r2d,
        r2b,
        r2f,
        res.g2.x,
        Math.PI + Math.PI / Math.max(res.g2.z, 5),
        scale
      );

  const bg = dark ? "#0f172a" : "#fcfdff";
  const c1 = dark ? "#60a5fa" : "#2563eb";
  const c2 = dark ? "#34d399" : "#0d9488";
  const cMuted = dark ? "#475569" : "#94a3b8";
  const cText = dark ? "#e2e8f0" : "#1e293b";
  const dimY = H - 16;

  return (
    <div className="rounded-lg border border-[var(--border-hairline)] overflow-hidden bg-[var(--bg-surface)]">
      <svg viewBox={`0 0 ${W} ${H}`} className="w-full h-auto block select-none" style={{ background: bg }}>
        {/* 中心连线 */}
        <line x1={20} y1={oy} x2={W - 20} y2={oy} stroke={cMuted} strokeWidth="1" strokeDasharray="6 4" />

        {/* 大齿轮 2（真实渐开线齿廓） */}
        <path
          d={g2Path}
          fill={c2}
          fillOpacity={dark ? "0.14" : "0.11"}
          fillRule={isInt ? "evenodd" : "nonzero"}
          stroke={c2}
          strokeWidth="1.35"
          strokeLinejoin="round"
        />
        <circle cx={c2x} cy={oy} r={r2b * scale} fill="none" stroke={cMuted} strokeOpacity="0.45" strokeWidth="0.9" strokeDasharray="2 3" />
        <circle cx={c2x} cy={oy} r={r2d * scale} fill="none" stroke={c2} strokeOpacity="0.7" strokeWidth="1.15" strokeDasharray="6 3" />
        <circle cx={c2x} cy={oy} r="3.5" fill={c2} />
        <text x={c2x} y={oy - 10} textAnchor="middle" fill={c2} fontSize="11.5" fontWeight="600">
          O2 (z2={res.g2.z})
        </text>

        {/* 小齿轮 1（真实渐开线齿廓） */}
        <path
          d={g1Path}
          fill={c1}
          fillOpacity={dark ? "0.18" : "0.14"}
          stroke={c1}
          strokeWidth="1.35"
          strokeLinejoin="round"
        />
        <circle cx={c1x} cy={oy} r={r1b * scale} fill="none" stroke={cMuted} strokeOpacity="0.45" strokeWidth="0.9" strokeDasharray="2 3" />
        <circle cx={c1x} cy={oy} r={r1d * scale} fill="none" stroke={c1} strokeOpacity="0.7" strokeWidth="1.15" strokeDasharray="6 3" />
        <circle cx={c1x} cy={oy} r="3.5" fill={c1} />
        <text x={c1x} y={oy - 10} textAnchor="middle" fill={c1} fontSize="11.5" fontWeight="600">
          O1 (z1={res.g1.z})
        </text>

        {/* 节点 P */}
        <circle cx={pX} cy={oy} r="4" fill="#ea580c" />
        <text x={pX} y={oy + 18} textAnchor="middle" fill="#ea580c" fontSize="11" fontWeight="600">
          节点 P
        </text>

        {/* 底部中心距标注（与齿轮轮廓完全分离） */}
        <line x1={c1x} y1={dimY} x2={c2x} y2={dimY} stroke={cText} strokeWidth="1.2" />
        <line x1={c1x} y1={dimY - 5} x2={c1x} y2={dimY + 5} stroke={cText} strokeWidth="1.2" />
        <line x1={c2x} y1={dimY - 5} x2={c2x} y2={dimY + 5} stroke={cText} strokeWidth="1.2" />
        <text x={0.5 * (c1x + c2x)} y={dimY - 7} textAnchor="middle" fill={cText} fontSize="11.5" fontWeight="600" className="num">
          实际中心距 a&apos; = {res.a_prime.toFixed(3)} mm（α&apos;t = {res.alpha_wt_deg.toFixed(2)}°）
        </text>

        {/* 顶部参数摘要 */}
        <text x={14} y={20} fill={cText} fontSize="11.5" fontWeight="600" className="num">
          {isInt ? "内啮合渐开线齿形" : "外啮合渐开线齿形"} · mn={res.mn} · u={res.ratio_u.toFixed(3)} · εγ={res.eps_gamma.toFixed(3)}
        </text>
      </svg>

      {/* 底部独立图例栏（自动换行，永不裁切） */}
      <div className="px-3.5 py-2 border-t border-[var(--border-hairline)] flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px] text-[var(--ink-muted)]">
        <span className="inline-flex items-center gap-1.5">
          <span className="w-3 h-2 rounded-xs border border-blue-600 bg-blue-500/20 inline-block" />
          实线轮廓 = 真实渐开线齿形（da / df）
        </span>
        <span>长虚线 = 分度圆 d</span>
        <span>灰点线 = 基圆 db</span>
        <span className="text-orange-600 dark:text-orange-400">橙点 = 啮合节点 P</span>
      </div>
    </div>
  );
}

/** 花键齿廓真实比例截面 SVG 图 */
export function SplineSectionDiagram({
  title,
  z,
  d,
  db,
  rOut,
  rIn,
  accent,
  dark,
}: {
  title: string;
  z: number;
  d: number;
  db: number;
  rOut: number;
  rIn: number;
  accent: string;
  dark: boolean;
}) {
  const W = 420;
  const H = 290;
  const cx = W * 0.5;
  const cy = H * 0.5 + 10;
  const scale = (Math.min(W, H - 30) * 0.42) / Math.max(rOut, 1);
  const step = (Math.PI * 2) / Math.max(z, 6);

  const pts: string[] = [];
  for (let i = 0; i < z; i++) {
    const a0 = i * step;
    for (const [ang, rad] of [
      [a0, rIn],
      [a0 + step * 0.17, rIn],
      [a0 + step * 0.30, rOut],
      [a0 + step * 0.62, rOut],
      [a0 + step * 0.75, rIn],
    ] as [number, number][]) {
      pts.push(`${(cx + Math.cos(ang) * rad * scale).toFixed(2)},${(cy + Math.sin(ang) * rad * scale).toFixed(2)}`);
    }
  }

  const bg = dark ? "#0f172a" : "#fcfdff";
  const muted = dark ? "#94a3b8" : "#64748b";
  const ink = dark ? "#e2e8f0" : "#1e293b";

  return (
    <div className="rounded-lg border border-[var(--border-hairline)] overflow-hidden">
      <svg viewBox={`0 0 ${W} ${H}`} className="w-full h-auto block select-none" style={{ background: bg }}>
        <polygon points={pts.join(" ")} fill={accent} fillOpacity="0.10" stroke={accent} strokeWidth="1.4" strokeLinejoin="round" />
        <circle cx={cx} cy={cy} r={d * 0.5 * scale} fill="none" stroke="#ea580c" strokeWidth="1.1" strokeDasharray="5 3" />
        <circle cx={cx} cy={cy} r={db * 0.5 * scale} fill="none" stroke={muted} strokeWidth="0.9" strokeDasharray="2 3" />
        <circle cx={cx} cy={cy} r="3" fill={accent} />
        <text x={14} y={20} fill={ink} fontSize="11.5" fontWeight="600" className="num">
          {title}
        </text>
        <text x={W - 14} y={H - 10} textAnchor="end" fill={muted} fontSize="10.5">
          实线=齿廓 | 橙虚线=分度圆 d | 灰点线=基圆 db
        </text>
      </svg>
    </div>
  );
}
