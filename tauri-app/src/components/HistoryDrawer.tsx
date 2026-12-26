import React, { useState } from "react";
import { Clock, Trash2, X } from "lucide-react";
import type { HistoryEntry, ModuleId, StoreData } from "../types";

const MOD_LABELS: Record<ModuleId, string> = {
  Gear: "圆柱齿轮",
  Spline: "渐开线花键",
  Din5480: "DIN 5480",
  SpanPin: "公法线/量棒距",
};

export function HistoryDrawer({
  open,
  store,
  storePath,
  onClose,
  onLoad,
  onDelete,
  onClear,
  onToggleAutoRestore,
}: {
  open: boolean;
  store: StoreData;
  storePath: string;
  onClose: () => void;
  onLoad: (entry: HistoryEntry) => void;
  onDelete: (index: number) => void;
  onClear: () => void;
  onToggleAutoRestore: (v: boolean) => void;
}) {
  const [filter, setFilter] = useState<ModuleId | "ALL">("ALL");

  if (!open) return null;

  const filtered = store.entries
    .map((entry, index) => ({ entry, index }))
    .filter(({ entry }) => filter === "ALL" || entry.payload.kind === filter);

  return (
    <div className="fixed inset-0 z-50 flex justify-end bg-slate-900/40 backdrop-blur-[2px]" onClick={onClose}>
      <div
        className="w-full max-w-[460px] h-full bg-[var(--bg-surface)] border-l border-[var(--border-hairline)] shadow-2xl flex flex-col"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-5 py-4 border-b border-[var(--border-hairline)]">
          <div className="flex items-center gap-2">
            <Clock className="w-4 h-4 text-blue-600 dark:text-blue-400" />
            <h2 className="text-[15px] font-semibold">历史计算记录 ({store.entries.length})</h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-lg text-[var(--ink-muted)] hover:text-[var(--ink-primary)] hover:bg-[var(--bg-hover)] cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="flex flex-wrap gap-1.5 px-5 py-3 border-b border-[var(--border-hairline)] bg-[var(--bg-subtle)]/50">
          {(["ALL", "Gear", "Spline", "Din5480", "SpanPin"] as const).map((f) => (
            <button
              key={f}
              type="button"
              onClick={() => setFilter(f)}
              className={`px-2.5 py-1 rounded-md text-[12px] cursor-pointer transition-colors ${
                filter === f
                  ? "bg-blue-600 text-white font-medium"
                  : "bg-[var(--bg-surface)] text-[var(--ink-secondary)] border border-[var(--border-hairline)] hover:text-[var(--ink-primary)]"
              }`}
            >
              {f === "ALL" ? "全部" : MOD_LABELS[f]}
            </button>
          ))}
        </div>

        <div className="flex-1 overflow-y-auto p-4 space-y-2.5">
          {filtered.length === 0 ? (
            <div className="text-center py-16 text-[12.5px] text-[var(--ink-muted)]">
              暂无历史记录，点击顶栏「保存记录」可随时归档当前算例。
            </div>
          ) : (
            filtered.map(({ entry, index }) => (
              <div
                key={index}
                className="rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)]/40 hover:bg-[var(--bg-hover)]/50 p-3 transition-colors"
              >
                <div className="flex items-center justify-between gap-2 mb-1">
                  <span className="text-[11px] font-semibold px-2 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300">
                    {MOD_LABELS[entry.payload.kind]}
                  </span>
                  <span className="num text-[11px] text-[var(--ink-muted)]">{entry.timestamp}</span>
                </div>
                <div className="font-mono text-[12px] text-[var(--ink-primary)] break-all mb-2.5">
                  {entry.summary}
                </div>
                <div className="flex items-center justify-end gap-2">
                  <button
                    type="button"
                    onClick={() => onDelete(index)}
                    className="inline-flex items-center gap-1 px-2 py-1 rounded-md text-[11.5px] text-rose-600 hover:bg-rose-50 dark:hover:bg-rose-950/40 cursor-pointer"
                  >
                    <Trash2 className="w-3 h-3" />
                    删除
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      onLoad(entry);
                      onClose();
                    }}
                    className="px-3 py-1 rounded-md text-[12px] font-medium bg-blue-600 hover:bg-blue-700 text-white cursor-pointer"
                  >
                    载入
                  </button>
                </div>
              </div>
            ))
          )}
        </div>

        <div className="px-5 py-3.5 border-t border-[var(--border-hairline)] space-y-2 bg-[var(--bg-subtle)]/40">
          <div className="flex items-center justify-between">
            <label className="inline-flex items-center gap-2 text-[12px] cursor-pointer text-[var(--ink-secondary)]">
              <input
                type="checkbox"
                checked={store.auto_restore}
                onChange={(e) => onToggleAutoRestore(e.target.checked)}
              />
              <span>启动时自动恢复上次关闭状态</span>
            </label>
            {store.entries.length > 0 && (
              <button
                type="button"
                onClick={onClear}
                className="text-[12px] text-rose-600 hover:underline cursor-pointer"
              >
                清空全部
              </button>
            )}
          </div>
          <div className="text-[11px] text-[var(--ink-muted)] truncate" title={storePath}>
            存储位置：{storePath}
          </div>
        </div>
      </div>
    </div>
  );
}
