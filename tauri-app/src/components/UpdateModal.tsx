import React, { useState } from "react";
import {
  AlertTriangle,
  ArrowUpCircle,
  Check,
  CheckCircle2,
  Copy,
  Download,
  ExternalLink,
  Loader2,
  RefreshCw,
  X,
} from "lucide-react";
import { api } from "../api";
import type { UpdateCheckResponse } from "../types";

interface Props {
  open: boolean;
  appVersion: string;
  autoCheck: boolean;
  info: UpdateCheckResponse | null;
  checking: boolean;
  checkError: string | null;
  onClose: () => void;
  onRecheck: () => void;
  onToggleAutoCheck: (next: boolean) => void;
  onSkipVersion: (ver: string) => void;
  onToast: (msg: string) => void;
}

function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "";
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function formatPubDate(raw: string): string {
  if (!raw) return "—";
  const d = new Date(raw);
  if (Number.isNaN(d.getTime())) return raw;
  return d.toLocaleDateString("zh-CN", { year: "numeric", month: "2-digit", day: "2-digit" });
}

export function UpdateModal({
  open,
  appVersion,
  autoCheck,
  info,
  checking,
  checkError,
  onClose,
  onRecheck,
  onToggleAutoCheck,
  onSkipVersion,
  onToast,
}: Props) {
  const [copied, setCopied] = useState(false);

  if (!open) return null;

  const openUrl = async (url: string) => {
    try {
      await api.openExternalUrl(url);
    } catch (e) {
      onToast(`打开链接失败：${e}`);
    }
  };

  const copyDownloadLink = async () => {
    if (!info?.download_url) return;
    try {
      await navigator.clipboard.writeText(info.download_url);
      setCopied(true);
      onToast("已复制新版下载链接");
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      onToast("复制失败，请直接点击下载按钮");
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/45 backdrop-blur-[2px] p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="w-full max-w-[500px] rounded-2xl bg-[var(--bg-surface)] border border-[var(--border-hairline)] shadow-2xl overflow-hidden flex flex-col">
        {/* 头部 */}
        <div className="px-5 py-4 border-b border-[var(--border-hairline)] flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-xl bg-blue-50 dark:bg-blue-950/60 border border-blue-200 dark:border-blue-800 flex items-center justify-center text-blue-600 dark:text-blue-400">
              <ArrowUpCircle className="w-4 h-4" />
            </div>
            <div>
              <h2 className="text-[15px] font-semibold text-[var(--ink-primary)]">检查更新</h2>
              <p className="text-[11.5px] text-[var(--ink-muted)] font-mono">
                当前版本 v{appVersion}
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="w-7 h-7 rounded-lg inline-flex items-center justify-center text-[var(--ink-muted)] hover:text-[var(--ink-primary)] hover:bg-[var(--bg-subtle)] cursor-pointer"
            aria-label="关闭"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* 主体 */}
        <div className="px-5 py-4 space-y-4 text-[13px]">
          {checking && (
            <div className="flex items-center gap-2.5 py-6 justify-center text-[var(--ink-secondary)]">
              <Loader2 className="w-4 h-4 animate-spin text-blue-600" />
              <span>正在检查最新版本...</span>
            </div>
          )}

          {!checking && checkError && (
            <div className="rounded-xl p-3.5 bg-rose-50 dark:bg-rose-950/35 border border-rose-200 dark:border-rose-800/70 text-rose-700 dark:text-rose-300 space-y-1.5">
              <div className="flex items-center gap-2 font-medium">
                <AlertTriangle className="w-4 h-4 shrink-0" />
                <span>检查更新失败</span>
              </div>
              <p className="text-[12px] opacity-90 break-all">{checkError}</p>
            </div>
          )}

          {!checking && !checkError && info && !info.has_update && (
            <div className="rounded-xl p-4 bg-emerald-50/80 dark:bg-emerald-950/30 border border-emerald-200 dark:border-emerald-800/60 flex items-center gap-3">
              <CheckCircle2 className="w-5 h-5 text-emerald-600 dark:text-emerald-400 shrink-0" />
              <div>
                <div className="font-semibold text-emerald-900 dark:text-emerald-200">
                  当前已是最新版本（v{info.current_version}）
                </div>
                <div className="text-[12px] text-emerald-800/80 dark:text-emerald-300/80 mt-0.5">
                  线上最新发布日期：{formatPubDate(info.pub_date)}
                </div>
              </div>
            </div>
          )}

          {!checking && !checkError && info && info.has_update && (
            <>
              <div className="rounded-xl p-3.5 bg-blue-50/75 dark:bg-blue-950/35 border border-blue-200 dark:border-blue-800/70 space-y-1.5">
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <span className="font-semibold text-blue-900 dark:text-blue-200 text-[14px]">
                      发现新版本 v{info.latest_version}
                    </span>
                    {info.mandatory && (
                      <span className="text-[11px] px-1.5 py-0.5 rounded bg-amber-100 text-amber-800 dark:bg-amber-900/60 dark:text-amber-200 font-medium">
                        建议更新
                      </span>
                    )}
                  </div>
                  <span className="text-[11.5px] font-mono text-blue-800/80 dark:text-blue-300/80">
                    {formatBytes(info.asset_size) ? `${formatBytes(info.asset_size)} · ` : ""}
                    {formatPubDate(info.pub_date)}
                  </span>
                </div>
                <div className="text-[11.5px] font-mono text-[var(--ink-secondary)] truncate" title={info.download_url}>
                  {info.asset_filename}
                </div>
              </div>

              <div>
                <div className="text-[12px] font-medium text-[var(--ink-secondary)] mb-1.5">
                  更新内容
                </div>
                <div className="max-h-40 overflow-y-auto rounded-xl p-3 bg-[var(--bg-subtle)] border border-[var(--border-hairline)] text-[12.5px] leading-relaxed whitespace-pre-wrap text-[var(--ink-primary)]">
                  {info.notes || "包含功能优化与问题修复。"}
                </div>
              </div>
            </>
          )}

          <label className="flex items-center justify-between pt-2 border-t border-[var(--border-hairline)] text-[12.5px] text-[var(--ink-secondary)] cursor-pointer select-none">
            <span>启动后自动在后台静默检查更新</span>
            <input
              type="checkbox"
              checked={autoCheck}
              onChange={(e) => onToggleAutoCheck(e.target.checked)}
              className="w-4 h-4 accent-blue-600 cursor-pointer"
            />
          </label>
        </div>

        {/* 底部按钮 */}
        <div className="px-5 py-3.5 bg-[var(--bg-subtle)] border-t border-[var(--border-hairline)] flex items-center justify-between gap-2">
          <button
            type="button"
            onClick={() =>
              openUrl(info?.release_page || "https://github.com/johnhowe197/mech-toolbox/releases")
            }
            className="inline-flex items-center gap-1.5 h-8 px-2.5 rounded-lg text-[12px] text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] hover:bg-[var(--bg-hover)] cursor-pointer"
          >
            <ExternalLink className="w-3.5 h-3.5" />
            发布页
          </button>

          <div className="flex items-center gap-2">
            {!info?.has_update && (
              <button
                type="button"
                disabled={checking}
                onClick={onRecheck}
                className="inline-flex items-center gap-1.5 h-8 px-3 rounded-lg text-[12.5px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] text-[var(--ink-primary)] border border-[var(--border-hairline)] cursor-pointer disabled:opacity-50"
              >
                <RefreshCw className={`w-3.5 h-3.5 ${checking ? "animate-spin" : ""}`} />
                重新检查
              </button>
            )}

            {info?.has_update && (
              <>
                {!info.mandatory && (
                  <button
                    type="button"
                    onClick={() => onSkipVersion(info.latest_version)}
                    className="h-8 px-2.5 rounded-lg text-[12px] text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] hover:bg-[var(--bg-hover)] cursor-pointer"
                  >
                    跳过此版本
                  </button>
                )}
                <button
                  type="button"
                  onClick={copyDownloadLink}
                  className="inline-flex items-center gap-1.5 h-8 px-2.5 rounded-lg text-[12px] font-medium bg-[var(--bg-surface)] hover:bg-[var(--bg-hover)] text-[var(--ink-primary)] border border-[var(--border-hairline)] cursor-pointer"
                >
                  {copied ? <Check className="w-3.5 h-3.5 text-emerald-600" /> : <Copy className="w-3.5 h-3.5" />}
                  {copied ? "已复制" : "复制链接"}
                </button>
                <button
                  type="button"
                  onClick={() => openUrl(info.download_url)}
                  className="inline-flex items-center gap-1.5 h-8 px-3.5 rounded-lg text-[12.5px] font-semibold bg-blue-600 hover:bg-blue-700 text-white cursor-pointer transition-colors"
                >
                  <Download className="w-3.5 h-3.5" />
                  下载新版
                </button>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
