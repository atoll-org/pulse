import type uPlot from "uplot";
import "uplot/dist/uPlot.min.css";
import { useTranslation } from "react-i18next";
import { useSnapshotStore } from "../stores/snapshotStore";
import { useUPlot } from "../hooks/useUPlot";
import { COLORS, METRIC_COLOR } from "../lib/tokens";
import type { HardwareSnapshot } from "../types/snapshot";

type ChartKind = "cpu" | "gpu" | "memory" | "network";

interface TrendChartProps {
  kind: ChartKind;
  title: string;
}

/** 时间轴固定视窗：始终显示最近 60 秒，数据不足时从右向左填充。 */
const WINDOW_SECONDS = 60;

/** 从历史中提取时间序列。null 值转为 NaN，uPlot 会跳过而非画成 0。 */
function seriesFor(history: HardwareSnapshot[], kind: ChartKind): number[][] {
  const x = history.map((s) => s.captured_at_ms / 1000);
  if (kind === "network") {
    const rx = history.map((s) => {
      if (s.networks === null) return Number.NaN;
      return s.networks.reduce((sum, n) => sum + (n.rx_bytes_per_sec ?? 0), 0) / 125_000;
    });
    const tx = history.map((s) => {
      if (s.networks === null) return Number.NaN;
      return s.networks.reduce((sum, n) => sum + (n.tx_bytes_per_sec ?? 0), 0) / 125_000;
    });
    return [x, rx, tx];
  }

  const values = history.map((s) => {
    switch (kind) {
      case "cpu":
        return s.cpu?.utilization_percent ?? Number.NaN;
      case "gpu":
        return s.gpus?.[0]?.utilization_percent ?? Number.NaN;
      case "memory":
        return s.memory?.used_percent ?? Number.NaN;
    }
  });
  return [x, values];
}

/** 标题右侧的当前值，格式与图表轴一致。 */
function latestLabel(history: HardwareSnapshot[], kind: ChartKind): string {
  const last = history[history.length - 1];
  if (!last) return "—";
  switch (kind) {
    case "cpu":
      return last.cpu?.utilization_percent != null
        ? `${last.cpu.utilization_percent.toFixed(1)}%`
        : "—";
    case "gpu":
      return last.gpus?.[0]?.utilization_percent != null
        ? `${last.gpus[0].utilization_percent.toFixed(1)}%`
        : "—";
    case "memory":
      return last.memory?.used_percent != null ? `${last.memory.used_percent.toFixed(1)}%` : "—";
    case "network": {
      if (last.networks === null) return "—";
      const rx = last.networks.reduce((s, n) => s + (n.rx_bytes_per_sec ?? 0), 0) / 125_000;
      const tx = last.networks.reduce((s, n) => s + (n.tx_bytes_per_sec ?? 0), 0) / 125_000;
      return `${rx.toFixed(2)} / ${tx.toFixed(2)} Mbps`;
    }
  }
}

function axisLabel(kind: ChartKind): string {
  return kind === "network" ? "Mbps" : "%";
}

/** 速率轴刻度：按量级自适应精度，避免 0.005/0.015 都被压成 0.01。 */
function formatRateTick(v: number): string {
  if (v === 0) return "0";
  const digits = v < 0.01 ? 4 : v < 1 ? 3 : 2;
  return v.toFixed(digits);
}

/** 时间序列折线图：uPlot 单 Canvas，1.5px 线宽。 */
export function TrendChart({ kind, title }: TrendChartProps) {
  const { t } = useTranslation();
  const history = useSnapshotStore((s) => s.history);
  const color = kind === "network" ? COLORS.networkDown : METRIC_COLOR[kind];

  const hostRef = useUPlot(
    () => ({
      width: 420,
      height: 170,
      padding: [8, 10, 0, 0],
      cursor: { drag: { x: true, y: false }, points: { size: 5 } },
      scales: {
        x: {
          time: true,
          // 右边界为最新数据时刻。数据不足 60 秒时左边界跟随最早数据，让曲线铺满
          // 全宽；满 60 秒后转为固定窗口滚动。避免"刚启动时只有右侧一条细线"。
          range: (_u, min, max) => {
            const right = Number.isFinite(max) && max > 0 ? max : Date.now() / 1000;
            const left =
              Number.isFinite(min) && min > 0
                ? Math.max(min, right - WINDOW_SECONDS)
                : right - WINDOW_SECONDS;
            return [left, right];
          },
        },
        y: {
          range: (_u, min, max) => {
            // 全 0 时给一个有意义的量程，避免曲线贴底看不见。
            if (!Number.isFinite(max) || max <= 0) {
              return [0, kind === "network" ? 0.01 : 100];
            }
            return [Math.min(0, min), max * 1.08];
          },
        },
      },
      axes: [
        {
          stroke: COLORS.textSecondary,
          font: "10px sans-serif",
          size: 26,
          values: (_u, vals) => vals.map((v) => new Date(v * 1000).toLocaleTimeString()),
        },
        {
          stroke: COLORS.textSecondary,
          font: "10px sans-serif",
          size: kind === "network" ? 50 : 34,
          values: (_u, vals) =>
            vals.map((v) => (kind === "network" ? formatRateTick(v) : v.toFixed(0))),
        },
      ],
      series: [
        {},
        {
          label: title,
          stroke: color,
          width: 1.5,
          fill: `${color}1f`,
          // 采样点不足 3 个时显示散点，避免只有一两个点时看起来完全空白。
          points: { show: (u) => (u.data[0]?.length ?? 0) < 3, size: 5 },
        },
        ...(kind === "network"
          ? [
              {
                label: t("section.upRate"),
                stroke: COLORS.networkUp,
                width: 1.5,
                points: { show: false },
              },
            ]
          : []),
      ],
      legend: { show: false },
    }),
    () => seriesFor(history, kind) as uPlot.AlignedData,
    [history],
  );

  const ready = history.length >= 2;

  return (
    <div className="trend-card" data-testid={`trend-${kind}`}>
      <div className="trend-head">
        <span className="trend-title">{title}</span>
        <span className="trend-latest numeric" style={{ color }}>
          {latestLabel(history, kind)}
        </span>
      </div>
      <div className="trend-canvas-wrap">
        <div ref={hostRef} className="trend-canvas" />
        {!ready && <div className="trend-hint">{t("app.waiting")}</div>}
      </div>
      <div className="trend-unit muted small">{axisLabel(kind)}</div>
    </div>
  );
}
