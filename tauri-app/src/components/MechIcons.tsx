import React from "react";

/** 顶栏品牌徽标：深蓝圆角精密底板 + 双啮合齿轮剪影 */
export function BrandWorkbenchIcon({ className = "w-7 h-7" }: { className?: string }) {
  const gearPath = (cx: number, cy: number, rOut: number, rRoot: number, teeth: number, phase = 0) => {
    const pts: string[] = [];
    const step = (Math.PI * 2) / teeth;
    for (let i = 0; i < teeth; i++) {
      const a0 = phase + i * step;
      const seg: [number, number][] = [
        [a0, rRoot],
        [a0 + step * 0.16, rOut],
        [a0 + step * 0.44, rOut],
        [a0 + step * 0.60, rRoot],
      ];
      for (const [ang, r] of seg) {
        pts.push(`${(cx + Math.cos(ang) * r).toFixed(2)},${(cy + Math.sin(ang) * r).toFixed(2)}`);
      }
    }
    return pts.join(" ");
  };

  return (
    <svg viewBox="0 0 36 36" className={className} fill="none" aria-hidden="true">
      <defs>
        <linearGradient id="brandBg" x1="0" y1="0" x2="36" y2="36" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#3b82f6" />
          <stop offset="100%" stopColor="#1d4ed8" />
        </linearGradient>
      </defs>
      <rect x="1.5" y="1.5" width="33" height="33" rx="8.5" fill="url(#brandBg)" />
      <rect x="2" y="2" width="32" height="32" rx="8" stroke="white" strokeOpacity="0.22" strokeWidth="1" />
      {/* 大齿轮（左下） */}
      <polygon points={gearPath(14.5, 20.5, 9.2, 6.9, 8, 0.2)} fill="white" fillOpacity="0.95" />
      <circle cx="14.5" cy="20.5" r="3.1" fill="#1d4ed8" />
      {/* 小齿轮（右上啮合） */}
      <polygon points={gearPath(24.5, 12.2, 6.2, 4.4, 6, 0.45)} fill="#bfdbfe" fillOpacity="0.96" />
      <circle cx="24.5" cy="12.2" r="2.0" fill="#1d4ed8" />
    </svg>
  );
}

/** 圆柱齿轮模块图标：双啮合齿轮副（双色精密矢量） */
export function GearPairIcon({ className = "w-[18px] h-[18px]" }: { className?: string }) {
  const mkGear = (cx: number, cy: number, rOut: number, rRoot: number, n: number, ph = 0) => {
    const pts: string[] = [];
    const step = (Math.PI * 2) / n;
    for (let i = 0; i < n; i++) {
      const a = ph + i * step;
      for (const [ang, r] of [
        [a, rRoot],
        [a + step * 0.16, rOut],
        [a + step * 0.44, rOut],
        [a + step * 0.60, rRoot],
      ] as [number, number][]) {
        pts.push(`${(cx + Math.cos(ang) * r).toFixed(2)},${(cy + Math.sin(ang) * r).toFixed(2)}`);
      }
    }
    return pts.join(" ");
  };

  return (
    <svg viewBox="0 0 24 24" className={className} fill="none" aria-hidden="true">
      {/* 主大齿轮 */}
      <polygon
        points={mkGear(9.5, 14.2, 7.2, 5.4, 8, 0.15)}
        fill="currentColor"
        fillOpacity="0.16"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
      <circle cx="9.5" cy="14.2" r="2.2" stroke="currentColor" strokeWidth="1.5" />
      {/* 副小齿轮 */}
      <polygon
        points={mkGear(17.4, 7.6, 4.7, 3.3, 6, 0.5)}
        fill="currentColor"
        fillOpacity="0.26"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinejoin="round"
      />
      <circle cx="17.4" cy="7.6" r="1.4" fill="currentColor" />
    </svg>
  );
}

/** 渐开线花键模块图标：10 齿花键轴截面 + 分度圆虚线 + 中心轴孔 */
export function SplineShaftIcon({ className = "w-[18px] h-[18px]" }: { className?: string }) {
  const n = 10;
  const step = (Math.PI * 2) / n;
  const pts: string[] = [];
  for (let i = 0; i < n; i++) {
    const a = i * step;
    for (const [ang, r] of [
      [a, 7.1],
      [a + step * 0.18, 9.7],
      [a + step * 0.46, 9.7],
      [a + step * 0.64, 7.1],
    ] as [number, number][]) {
      pts.push(`${(12 + Math.cos(ang) * r).toFixed(2)},${(12 + Math.sin(ang) * r).toFixed(2)}`);
    }
  }
  return (
    <svg viewBox="0 0 24 24" className={className} fill="none" aria-hidden="true">
      <polygon
        points={pts.join(" ")}
        fill="currentColor"
        fillOpacity="0.18"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinejoin="round"
      />
      <circle cx="12" cy="12" r="4.0" stroke="currentColor" strokeWidth="1.5" />
      <circle cx="12" cy="12" r="1.4" fill="currentColor" />
    </svg>
  );
}

/** DIN 5480 模块图标：内花键齿圈与外花键轴精密配合（双圈啮合） */
export function DinMatingSplineIcon({ className = "w-[18px] h-[18px]" }: { className?: string }) {
  const n = 8;
  const step = (Math.PI * 2) / n;
  const pts: string[] = [];
  for (let i = 0; i < n; i++) {
    const a = i * step + 0.12;
    for (const [ang, r] of [
      [a, 5.2],
      [a + step * 0.18, 7.2],
      [a + step * 0.46, 7.2],
      [a + step * 0.64, 5.2],
    ] as [number, number][]) {
      pts.push(`${(12 + Math.cos(ang) * r).toFixed(2)},${(12 + Math.sin(ang) * r).toFixed(2)}`);
    }
  }
  return (
    <svg viewBox="0 0 24 24" className={className} fill="none" aria-hidden="true">
      {/* 外轮毂圆环 */}
      <circle
        cx="12"
        cy="12"
        r="9.8"
        fill="currentColor"
        fillOpacity="0.10"
        stroke="currentColor"
        strokeWidth="1.5"
      />
      {/* 内外配合花键齿廓 */}
      <polygon
        points={pts.join(" ")}
        fill="currentColor"
        fillOpacity="0.24"
        stroke="currentColor"
        strokeWidth="1.35"
        strokeLinejoin="round"
      />
      {/* 轴心孔 */}
      <circle cx="12" cy="12" r="2.2" fill="currentColor" />
    </svg>
  );
}

/** 公法线与量棒距模块图标：公法线双测爪 + 两量棒跨距测量示意 */
export function SpanPinGaugeIcon({ className = "w-[18px] h-[18px]" }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" className={className} fill="none" aria-hidden="true">
      {/* 中央齿弧 */}
      <path
        d="M7.8 17.5 L9.3 10.5 L11.1 10.5 L12 13.6 L12.9 10.5 L14.7 10.5 L16.2 17.5 Z"
        fill="currentColor"
        fillOpacity="0.18"
        stroke="currentColor"
        strokeWidth="1.45"
        strokeLinejoin="round"
      />
      {/* 左右两枚测量量棒圆 */}
      <circle cx="5.2" cy="12.2" r="2.1" fill="currentColor" fillOpacity="0.32" stroke="currentColor" strokeWidth="1.4" />
      <circle cx="18.8" cy="12.2" r="2.1" fill="currentColor" fillOpacity="0.32" stroke="currentColor" strokeWidth="1.4" />
      {/* 顶部跨距尺寸双箭头线 */}
      <line x1="5.2" y1="5.4" x2="18.8" y2="5.4" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      <line x1="5.2" y1="3.4" x2="5.2" y2="8.2" stroke="currentColor" strokeWidth="1.35" strokeLinecap="round" />
      <line x1="18.8" y1="3.4" x2="18.8" y2="8.2" stroke="currentColor" strokeWidth="1.35" strokeLinecap="round" />
      <path d="M7.6 3.9 L5.4 5.4 L7.6 6.9" stroke="currentColor" strokeWidth="1.35" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M16.4 3.9 L18.6 5.4 L16.4 6.9" stroke="currentColor" strokeWidth="1.35" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}
