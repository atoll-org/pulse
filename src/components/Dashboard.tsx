import { useTranslation } from "react-i18next";
import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { formatBytes, formatPercent } from "../lib/format";
import { COLORS } from "../lib/tokens";
import { RingCard } from "./RingCard";
import { CoreHeatmap } from "./CoreHeatmap";
import { TrendChart } from "./TrendChart";
import { SensorTable } from "./SensorTable";
import { DiskPanel } from "./DiskPanel";
import { NetworkPanel } from "./NetworkPanel";
import { GpuPanel } from "./GpuPanel";

/** 字节/秒转 Mbps 的纯数值字符串（单位由卡片 sublabel 提供）。 */
function mbps(value: number | null): string {
  return ((value ?? 0) / 125_000).toFixed(2);
}

/** 单一主窗口监控台：环形卡片 + 趋势图 + 逐核/磁盘/网络/GPU/传感器详情。 */
export function Dashboard() {
  const { t } = useTranslation();
  useSnapshotStream();
  const latest = useSnapshotStore((s) => s.latest);

  const gpu = latest?.gpus?.[0] ?? null;
  const rx = latest?.networks?.reduce((sum, n) => sum + (n.rx_bytes_per_sec ?? 0), 0) ?? null;
  const tx = latest?.networks?.reduce((sum, n) => sum + (n.tx_bytes_per_sec ?? 0), 0) ?? null;

  return (
    <div className="dashboard" data-testid="dashboard">
      <header className="dashboard-header">
        <h1>{t("app.name")}</h1>
        <span className="dashboard-status">
          {latest === null ? t("app.waiting") : t("app.live")}
        </span>
      </header>

      <section className="ring-grid" aria-label={t("section.core")}>
        <RingCard
          label={t("metric.cpu")}
          value={latest?.cpu?.utilization_percent ?? null}
          displayValue={formatPercent(latest?.cpu?.utilization_percent ?? null)}
          color={COLORS.cpu}
          sublabel={latest?.cpu?.model ?? undefined}
        />
        <RingCard
          label={t("metric.gpu")}
          value={gpu?.utilization_percent ?? null}
          displayValue={formatPercent(gpu?.utilization_percent ?? null)}
          color={COLORS.gpu}
          temperature={gpu?.temperature_celsius ?? null}
          sublabel={gpu?.name}
        />
        <RingCard
          label={t("metric.memory")}
          value={latest?.memory?.used_percent ?? null}
          displayValue={formatPercent(latest?.memory?.used_percent ?? null)}
          color={COLORS.memory}
          sublabel={latest?.memory ? formatBytes(latest.memory.used_bytes) : undefined}
        />
        <RingCard
          label={t("metric.network")}
          value={null}
          displayValue={
            latest?.networks === null || latest?.networks === undefined ? (
              "—"
            ) : (
              <span className="network-rates">
                <span>↓ {mbps(rx)}</span>
                <span>↑ {mbps(tx)}</span>
              </span>
            )
          }
          color={COLORS.networkDown}
          valueSize={15}
          sublabel="Mbps"
        />
      </section>

      <section className="chart-grid" aria-label={t("section.trend")}>
        <TrendChart kind="cpu" title={t("section.cpuTrend")} />
        <TrendChart kind="gpu" title={t("section.gpuTrend")} />
        <TrendChart kind="memory" title={t("section.memoryTrend")} />
        <TrendChart kind="network" title={t("section.networkTrend")} />
      </section>

      <section className="detail-grid" aria-label={t("section.detail")}>
        <CoreHeatmap />
        <GpuPanel />
        <DiskPanel />
        <NetworkPanel />
        <SensorTable />
      </section>
    </div>
  );
}
