import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { bytesPerSecToMbps, formatBytes, formatPercent } from "../lib/format";
import { COLORS } from "../lib/tokens";
import { RingCard } from "./RingCard";
import { CoreHeatmap } from "./CoreHeatmap";
import { TrendChart } from "./TrendChart";
import { SensorTable } from "./SensorTable";

/** 完整仪表盘：首屏四张环形卡片 + 趋势图，第二屏逐核/磁盘/网络详情。 */
export function Dashboard() {
  useSnapshotStream();
  const latest = useSnapshotStore((s) => s.latest);

  const gpu = latest?.gpus?.[0] ?? null;
  const rx = latest?.networks?.reduce((sum, n) => sum + (n.rx_bytes_per_sec ?? 0), 0) ?? null;
  const tx = latest?.networks?.reduce((sum, n) => sum + (n.tx_bytes_per_sec ?? 0), 0) ?? null;

  return (
    <div className="dashboard" data-testid="dashboard">
      <header className="dashboard-header">
        <h1>Pulse</h1>
        <span className="dashboard-status">
          {latest === null ? "等待数据…" : "实时监控中"}
        </span>
      </header>

      <section className="ring-grid" aria-label="核心指标">
        <RingCard
          label="CPU"
          value={latest?.cpu?.utilization_percent ?? null}
          displayValue={formatPercent(latest?.cpu?.utilization_percent ?? null)}
          color={COLORS.cpu}
          sublabel={latest?.cpu?.model ?? undefined}
        />
        <RingCard
          label="GPU"
          value={gpu?.utilization_percent ?? null}
          displayValue={formatPercent(gpu?.utilization_percent ?? null)}
          color={COLORS.gpu}
          temperature={gpu?.temperature_celsius ?? null}
          sublabel={gpu?.name}
        />
        <RingCard
          label="内存"
          value={latest?.memory?.used_percent ?? null}
          displayValue={formatPercent(latest?.memory?.used_percent ?? null)}
          color={COLORS.memory}
          sublabel={latest?.memory ? formatBytes(latest.memory.used_bytes) : undefined}
        />
        <RingCard
          label="网络"
          value={null}
          displayValue={latest?.networks === null || latest?.networks === undefined
            ? "—"
            : `${bytesPerSecToMbps(rx)} / ${bytesPerSecToMbps(tx)}`}
          color={COLORS.networkDown}
          sublabel="下行 / 上行"
        />
      </section>

      <section className="chart-grid" aria-label="趋势图">
        <TrendChart kind="cpu" title="CPU 利用率" />
        <TrendChart kind="gpu" title="GPU 利用率 / 温度" />
        <TrendChart kind="memory" title="内存历史" />
        <TrendChart kind="network" title="网络吞吐" />
      </section>

      <section className="detail-grid" aria-label="详细信息">
        <CoreHeatmap />
        <SensorTable />
      </section>
    </div>
  );
}
