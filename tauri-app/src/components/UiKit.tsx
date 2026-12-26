import React, { useState, useEffect } from "react";
import { AlertTriangle, Check, ChevronDown, Copy, Download, Info, XCircle } from "lucide-react";

export function GearLogo({ className = "w-6 h-6" }: { className?: string }) {
  const teeth = 8;
  const cx = 16;
  const cy = 16;
  const rOut = 13.5;
  const rRoot = 10.0;
  const pts: string[] = [];
  for (let i = 0; i < teeth; i++) {
    const a0 = (i * Math.PI * 2) / teeth;
    const step = (Math.PI * 2) / teeth;
    const coords: [number, number][] = [
      [a0, rRoot],
      [a0 + step * 0.16, rOut],
      [a0 + step * 0.46, rOut],
      [a0 + step * 0.62, rRoot],
    ];
    for (const [ang, r] of coords) {
      pts.push(`${(cx + Math.cos(ang) * r).toFixed(2)},${(cy + Math.sin(ang) * r).toFixed(2)}`);
    }
  }
  return (
    <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
      <polygon
        points={pts.join(" ")}
        stroke="currentColor"
        strokeWidth="2.1"
        strokeLinejoin="round"
        fill="currentColor"
        fillOpacity="0.12"
      />
      <circle cx={cx} cy={cy} r="4.3" stroke="currentColor" strokeWidth="2.1" />
    </svg>
  );
}

export function RequiredLegend() {
  return (
    <div className="flex items-center gap-3.5 px-1 pb-2.5 text-[11.5px] text-[var(--ink-muted)] select-none">
      <span className="inline-flex items-center gap-1.5 text-[var(--ink-primary)] font-medium">
        <span className="w-3.5 h-2.5 rounded-[3px] bg-[var(--bg-surface)] border-[1.5px] border-blue-500 inline-block" />
        必填 / 必核对
      </span>
      <span className="inline-flex items-center gap-1.5">
        <span className="w-3.5 h-2.5 rounded-[3px] bg-[var(--bg-subtle)] border border-[var(--border-strong)] inline-block" />
        默认可不改
      </span>
    </div>
  );
}

export function ParamGroup({
  title,
  accentClass = "bg-blue-600",
  children,
}: {
  title: string;
  accentClass?: string;
  children: React.ReactNode;
}) {
  return (
    <div className="rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-3.5 mb-3 shadow-[0_1px_2px_rgba(15,23,42,0.03)]">
      <div className="flex items-center gap-2 pb-2.5 mb-2.5 border-b border-[var(--border-hairline)]">
        <span className={`w-1 h-3.5 rounded-full ${accentClass}`} />
        <h3 className="text-[13px] font-semibold tracking-tight text-[var(--ink-primary)]">
          {title}
        </h3>
      </div>
      <div className="space-y-2.5">{children}</div>
    </div>
  );
}

export function FieldRow({
  label,
  required,
  hint,
  children,
}: {
  label: string;
  required?: boolean;
  hint?: string;
  children: React.ReactNode;
}) {
  return (
    <div className="flex items-center justify-between gap-2.5 min-h-[28px]">
      <div className="flex items-center gap-1.5 min-w-0">
        {required && (
          <span className="w-1.5 h-1.5 rounded-full bg-blue-600 dark:bg-blue-400 shrink-0" />
        )}
        <span
          className={`text-[12.5px] truncate ${
            required ? "text-[var(--ink-primary)] font-medium" : "text-[var(--ink-secondary)]"
          }`}
          title={hint || label}
        >
          {label}
        </span>
      </div>
      <div className="shrink-0 flex items-center gap-1.5">{children}</div>
    </div>
  );
}

export function ResizableSplit({
  sidebar,
  children,
  defaultWidth = 392,
  minWidth = 340,
  maxWidth = 540,
}: {
  sidebar: React.ReactNode;
  children: React.ReactNode;
  defaultWidth?: number;
  minWidth?: number;
  maxWidth?: number;
}) {
  const [width, setWidth] = useState(defaultWidth);
  const [dragging, setDragging] = useState(false);

  const startDrag = (e: React.MouseEvent) => {
    e.preventDefault();
    setDragging(true);
    const startX = e.clientX;
    const startW = width;
    const onMove = (ev: MouseEvent) => {
      const next = Math.min(maxWidth, Math.max(minWidth, startW + (ev.clientX - startX)));
      setWidth(next);
    };
    const onUp = () => {
      setDragging(false);
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  return (
    <div className={`flex h-full min-h-0 ${dragging ? "select-none cursor-col-resize" : ""}`}>
      <aside
        style={{ width }}
        className="shrink-0 bg-[var(--bg-sidebar)] overflow-y-auto p-3.5"
      >
        {sidebar}
      </aside>
      <div
        onMouseDown={startDrag}
        title="左右拖动调整参数面板宽度"
        className={`w-[5px] shrink-0 cursor-col-resize relative group border-l border-[var(--border-hairline)] transition-colors ${
          dragging ? "bg-blue-500/35" : "hover:bg-blue-500/25"
        }`}
      >
        <div
          className={`absolute inset-y-0 left-0 w-[2px] transition-colors ${
            dragging ? "bg-blue-500" : "group-hover:bg-blue-500"
          }`}
        />
      </div>
      <main className="flex-1 min-w-0 overflow-y-auto p-5">{children}</main>
    </div>
  );
}

export function NumInput({
  value,
  onChange,
  min,
  max,
  step = 0.1,
  required,
  width = "w-28",
  integer,
}: {
  value: number;
  onChange: (v: number) => void;
  min?: number;
  max?: number;
  step?: number;
  required?: boolean;
  width?: string;
  integer?: boolean;
}) {
  const [text, setText] = useState(String(value));
  const [focused, setFocused] = useState(false);

  useEffect(() => {
    if (!focused) {
      setText(Number.isFinite(value) ? String(Number(value.toFixed(6))) : "0");
    }
  }, [value, focused]);

  const commit = (raw: string) => {
    const parsed = integer ? parseInt(raw, 10) : parseFloat(raw);
    if (!Number.isNaN(parsed)) {
      let v = parsed;
      if (min !== undefined) v = Math.max(min, v);
      if (max !== undefined) v = Math.min(max, v);
      onChange(v);
    }
  };

  return (
    <input
      type="number"
      step={step}
      min={min}
      max={max}
      value={text}
      onFocus={() => setFocused(true)}
      onBlur={() => {
        setFocused(false);
        commit(text);
        setText(Number.isFinite(value) ? String(Number(value.toFixed(6))) : "0");
      }}
      onChange={(e) => {
        setText(e.target.value);
        commit(e.target.value);
      }}
      className={`num ${width} h-7 pl-2.5 pr-1.5 rounded-md text-[12.5px] text-right outline-none transition-all ${
        required
          ? "bg-[var(--bg-surface)] text-[var(--ink-primary)] font-medium border-[1.5px] border-blue-500/80 dark:border-blue-400/80 focus:border-blue-600 focus:ring-2 focus:ring-blue-500/20"
          : "bg-[var(--bg-subtle)] text-[var(--ink-primary)] border border-[var(--border-hairline)] hover:border-[var(--border-strong)] focus:bg-[var(--bg-surface)] focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15"
      }`}
    />
  );
}

export function SelectInput<T extends string>({
  value,
  onChange,
  options,
  required,
  width = "w-48",
}: {
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: string }[];
  required?: boolean;
  width?: string;
}) {
  return (
    <div className={`relative inline-flex items-center ${width}`}>
      <select
        value={value}
        onChange={(e) => onChange(e.target.value as T)}
        className={`appearance-none w-full h-7 pl-2.5 pr-7 rounded-md text-[12.5px] outline-none cursor-pointer transition-all truncate ${
          required
            ? "bg-[var(--bg-surface)] text-[var(--ink-primary)] font-medium border-[1.5px] border-blue-500/80 dark:border-blue-400/80 focus:border-blue-600 focus:ring-2 focus:ring-blue-500/20"
            : "bg-[var(--bg-subtle)] text-[var(--ink-primary)] border border-[var(--border-hairline)] hover:border-[var(--border-strong)] focus:bg-[var(--bg-surface)] focus:border-blue-500"
        }`}
      >
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </select>
      <ChevronDown className="w-3.5 h-3.5 text-[var(--ink-muted)] pointer-events-none absolute right-2 top-1/2 -translate-y-1/2" />
    </div>
  );
}

export function SegmentedControl<T extends string>({
  value,
  onChange,
  options,
  required,
}: {
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: string }[];
  required?: boolean;
}) {
  return (
    <div
      className={`inline-flex p-0.5 rounded-lg w-full ${
        required
          ? "bg-blue-50/70 dark:bg-blue-950/40 border border-blue-500/40"
          : "bg-[var(--bg-subtle)] border border-[var(--border-hairline)]"
      }`}
    >
      {options.map((o) => {
        const active = value === o.value;
        return (
          <button
            key={o.value}
            type="button"
            onClick={() => onChange(o.value)}
            className={`flex-1 py-1 px-2 text-[12px] rounded-md cursor-pointer transition-all ${
              active
                ? "bg-[var(--bg-surface)] text-blue-600 dark:text-blue-400 font-semibold shadow-xs"
                : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)]"
            }`}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}

export function RangeField({
  label,
  value,
  min,
  max,
  onChange,
  required,
  suffix = "级",
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  onChange: (v: number) => void;
  required?: boolean;
  suffix?: string;
}) {
  return (
    <div className="space-y-1">
      <div className="flex items-center justify-between text-[12.5px]">
        <span className="inline-flex items-center gap-1.5">
          {required && <span className="w-1.5 h-1.5 rounded-full bg-blue-600 dark:bg-blue-400" />}
          <span className={required ? "font-medium text-[var(--ink-primary)]" : "text-[var(--ink-secondary)]"}>
            {label}
          </span>
        </span>
        <span
          className={`num px-2 py-0.5 rounded text-[11.5px] font-semibold ${
            required
              ? "bg-blue-50 dark:bg-blue-950/60 text-blue-700 dark:text-blue-300 border border-blue-200 dark:border-blue-800"
              : "bg-[var(--bg-subtle)] text-[var(--ink-secondary)]"
          }`}
        >
          {value} {suffix}
        </span>
      </div>
      <input
        type="range"
        min={min}
        max={max}
        step={1}
        value={value}
        onChange={(e) => onChange(parseInt(e.target.value, 10))}
        className="w-full h-1.5 accent-blue-600 cursor-pointer"
      />
    </div>
  );
}

export function SectionCard({
  title,
  subtitle,
  accentColor = "#2563eb",
  right,
  children,
}: {
  title: string;
  subtitle?: string;
  accentColor?: string;
  right?: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <section className="rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] shadow-[0_1px_2px_rgba(15,23,42,0.03)] overflow-hidden">
      <div className="flex items-center justify-between gap-3 px-4 py-2.5 border-b border-[var(--border-hairline)] bg-[var(--bg-surface)]">
        <div className="flex items-center gap-2.5 min-w-0">
          <span
            className="w-1 h-4 rounded-full shrink-0"
            style={{ backgroundColor: accentColor }}
          />
          <h2 className="text-[13.5px] font-semibold text-[var(--ink-primary)] truncate">
            {title}
          </h2>
          {subtitle && (
            <span className="text-[11.5px] text-[var(--ink-muted)] truncate hidden sm:inline">
              {subtitle}
            </span>
          )}
        </div>
        {right && <div className="shrink-0">{right}</div>}
      </div>
      <div className="p-4">{children}</div>
    </section>
  );
}

export function KpiGrid({
  items,
  accentColor = "#2563eb",
}: {
  items: { label: string; value: string; sub: string }[];
  accentColor?: string;
}) {
  return (
    <div className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-5 gap-3">
      {items.map((it) => (
        <div
          key={it.label}
          className="relative rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-3.5 py-3 shadow-[0_1px_2px_rgba(15,23,42,0.03)] overflow-hidden"
        >
          <div
            className="absolute top-0 left-3 right-3 h-[2.5px] rounded-b-full opacity-90"
            style={{ backgroundColor: accentColor }}
          />
          <div className="text-[11.5px] text-[var(--ink-muted)] truncate mt-0.5">{it.label}</div>
          <div
            className="num text-[19px] font-bold tracking-tight mt-1 truncate"
            style={{ color: accentColor }}
            title={it.value}
          >
            {it.value}
          </div>
          <div className="num text-[11.5px] text-[var(--ink-muted)] mt-0.5 truncate" title={it.sub}>
            {it.sub}
          </div>
        </div>
      ))}
    </div>
  );
}

export function SubTabBar<T extends string>({
  tabs,
  active,
  onChange,
  accentColor = "#2563eb",
  rightActions,
}: {
  tabs: { id: T; label: string }[];
  active: T;
  onChange: (t: T) => void;
  accentColor?: string;
  rightActions?: React.ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-2 pb-3 mb-4 border-b border-[var(--border-hairline)]">
      <div className="flex flex-wrap items-center gap-1">
        {tabs.map((t) => {
          const isAct = active === t.id;
          return (
            <button
              key={t.id}
              type="button"
              onClick={() => onChange(t.id)}
              className={`relative px-3 py-1.5 rounded-lg text-[13px] cursor-pointer transition-all ${
                isAct
                  ? "bg-[var(--bg-surface)] font-semibold shadow-xs border border-[var(--border-hairline)]"
                  : "text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] hover:bg-[var(--bg-hover)]"
              }`}
              style={isAct ? { color: accentColor } : undefined}
            >
              {t.label}
              {isAct && (
                <span
                  className="absolute bottom-0 left-2.5 right-2.5 h-[2px] rounded-full"
                  style={{ backgroundColor: accentColor }}
                />
              )}
            </button>
          );
        })}
      </div>
      {rightActions && <div className="flex items-center gap-2">{rightActions}</div>}
    </div>
  );
}

export function DataTable({
  headers,
  rows,
}: {
  headers: string[];
  rows: (string | React.ReactNode)[][];
}) {
  return (
    <div className="overflow-x-auto rounded-lg border border-[var(--border-hairline)]">
      <table className="w-full text-left border-collapse text-[12.5px]">
        <thead>
          <tr className="bg-[var(--bg-subtle)] text-[var(--ink-secondary)] border-b border-[var(--border-hairline)]">
            {headers.map((h, i) => (
              <th
                key={i}
                className={`py-2 px-3 font-semibold whitespace-nowrap ${
                  i === headers.length - 1 ? "text-left" : i > 0 ? "text-right" : "text-left"
                }`}
              >
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-[var(--border-hairline)]">
          {rows.map((r, ri) => (
            <tr
              key={ri}
              className="hover:bg-[var(--bg-hover)]/60 transition-colors odd:bg-[var(--bg-surface)] even:bg-[var(--bg-subtle)]/35"
            >
              {r.map((cell, ci) => (
                <td
                  key={ci}
                  className={`py-1.5 px-3 ${
                    ci === 0
                      ? "text-[var(--ink-primary)] font-medium whitespace-nowrap"
                      : ci === headers.length - 1
                      ? "text-[var(--ink-muted)] text-[12px]"
                      : "num text-right font-mono text-[12.5px] text-[var(--ink-primary)] whitespace-nowrap"
                  }`}
                >
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function StatusPill({
  ok,
  okText = "合格",
  badText = "超限",
  label,
}: {
  ok: boolean;
  okText?: string;
  badText?: string;
  label?: string;
}) {
  return (
    <span
      className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[11.5px] font-semibold border ${
        ok
          ? "bg-emerald-50 text-emerald-700 border-emerald-200 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-800"
          : "bg-rose-50 text-rose-700 border-rose-200 dark:bg-rose-950/50 dark:text-rose-300 dark:border-rose-800"
      }`}
    >
      <span className={`w-1.5 h-1.5 rounded-full ${ok ? "bg-emerald-500" : "bg-rose-500"}`} />
      {label ? `${label} · ` : ""}
      {ok ? okText : badText}
    </span>
  );
}

export function AlertList({
  items,
}: {
  items: { level: "Info" | "Warn" | "Error"; text: string }[];
}) {
  if (!items.length) return null;
  return (
    <div className="space-y-1.5">
      {items.map((w, i) => {
        const cls =
          w.level === "Error"
            ? "bg-rose-50 border-rose-200 text-rose-800 dark:bg-rose-950/40 dark:border-rose-900 dark:text-rose-200"
            : w.level === "Warn"
            ? "bg-amber-50 border-amber-200 text-amber-900 dark:bg-amber-950/40 dark:border-amber-900 dark:text-amber-200"
            : "bg-sky-50 border-sky-200 text-sky-900 dark:bg-sky-950/40 dark:border-sky-900 dark:text-sky-200";
        const Icon = w.level === "Error" ? XCircle : w.level === "Warn" ? AlertTriangle : Info;
        return (
          <div key={i} className={`flex items-start gap-2 px-3 py-2 rounded-lg border text-[12.5px] ${cls}`}>
            <Icon className="w-4 h-4 shrink-0 mt-0.5" />
            <span>{w.text}</span>
          </div>
        );
      })}
    </div>
  );
}

export function ReportPanel({
  txt,
  csv,
  defaultBaseName,
  onSaveFile,
  onToast,
}: {
  txt: string;
  csv: string;
  defaultBaseName: string;
  onSaveFile: (name: string, ext: string, content: string) => void;
  onToast: (msg: string) => void;
}) {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(txt);
      setCopied(true);
      onToast("已复制精密计算报告到剪贴板");
      setTimeout(() => setCopied(false), 1800);
    } catch {
      onToast("复制失败，请手动选中复制");
    }
  };

  return (
    <SectionCard
      title="精密计算报告预览与导出"
      subtitle="中英文 2:1 严格等宽对齐"
      right={
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={handleCopy}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px] font-medium bg-[var(--bg-subtle)] hover:bg-[var(--bg-hover)] text-[var(--ink-primary)] border border-[var(--border-hairline)] cursor-pointer transition-colors"
          >
            {copied ? <Check className="w-3.5 h-3.5 text-emerald-600" /> : <Copy className="w-3.5 h-3.5" />}
            {copied ? "已复制" : "复制全文"}
          </button>
          <button
            type="button"
            onClick={() => onSaveFile(`${defaultBaseName}.txt`, "txt", txt)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px] font-medium bg-blue-600 hover:bg-blue-700 text-white cursor-pointer transition-colors shadow-xs"
          >
            <Download className="w-3.5 h-3.5" />
            导出 TXT
          </button>
          <button
            type="button"
            onClick={() => onSaveFile(`${defaultBaseName}.csv`, "csv", csv)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] text-[var(--ink-primary)] border border-[var(--border-strong)] cursor-pointer transition-colors"
          >
            <Download className="w-3.5 h-3.5" />
            导出 CSV
          </button>
        </div>
      }
    >
      <pre className="mono-report text-[12.5px] leading-[1.6] p-4 rounded-lg bg-[var(--bg-subtle)]/70 border border-[var(--border-hairline)] overflow-x-auto max-h-[540px] select-text whitespace-pre text-[var(--ink-primary)]">
        {txt}
      </pre>
    </SectionCard>
  );
}
