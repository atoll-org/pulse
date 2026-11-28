import type uPlot from "uplot";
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

/** 从历史中提取某个图表的时间序列。null 值转为 NaN，uPlot 会跳过而非画成 0。 */
function seriesFor(history: HardwareSnapshot[], kind: ChartKind): number[][] {
  const x = history.map((s) => s.captured_at_ms / 1000);
  if (kind === "network") {
    const rx = history.map((s) => {
      const v = s.networks?.reduce((sum, n) => sum + (n.rx_bytes_per_sec ?? 0), 0) ?? 0;
      return s.networks === null ? Number.NaN : v / 125_000;
    });
    const tx = history.map((s) => {
      const v = s.networks?.reduce((sum, n) => sum + (n.tx_bytes_per_sec ?? 0), 0) ?? 0;
      return s.networks === null ? Number.NaN : v / 125_000;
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

function axisLabel(kind: ChartKind): string {
  return kind === "network" ? "Mbps" : "%";
}

/** 时间序列折线图：uPlot 单 Canvas，1.5px 线宽，monotone 插值由 uPlot 提供。 */
export function TrendChart({ kind, title }: TrendChartProps) {
  const { t } = useTranslation();
  const history = useSnapshotStore((s) => s.history);
  const color = kind === "network" ? COLORS.networkDown : METRIC_COLOR[kind];

  const hostRef = useUPlot(
    () => ({
      width: 480,
      height: 160,
      padding: [12, 12, 0, 0],
      cursor: { drag: { x: true, y: false } },
      scales: { x: { time: true } },
      axes: [
        {
          stroke: COLORS.textSecondary,
          font: "11px sans-serif",
          values: (_u, vals) => vals.map((v) => new Date(v * 1000).toLocaleTimeString()),
        },
        {
          stroke: COLORS.textSecondary,
          font: "11px sans-serif",
          size: 44,
          values: (_u, vals) => vals.map((v) => `${v.toFixed(0)} ${axisLabel(kind)}`),
        },
      ],
      series: [
        {},
        { label: title, stroke: color, width: 1.5, fill: `${color}1f`, points: { show: false } },
        ...(kind === "network"
          ? [{ label: t("section.upRate"), stroke: COLORS.networkUp, width: 1.5, points: { show: false } }]
          : []),
      ],
      legend: { show: true },
    }),
    () => seriesFor(history, kind) as uPlot.AlignedData,
    [history],
  );

  return (
    <div className="trend-card" data-testid={`trend-${kind}`}>
      <div className="trend-title">{title}</div>
      <div ref={hostRef} className="trend-canvas" />
    </div>
  );
}
