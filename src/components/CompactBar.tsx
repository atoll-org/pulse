import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { compactRate, formatPercent } from "../lib/format";
import { COLORS, COMPACT_MAX_HEIGHT, VALUE_TRANSITION_MS } from "../lib/tokens";
import { openDashboard } from "../lib/windows";

interface MetricProps {
  label: string;
  value: string;
  color: string;
}

function Metric({ label, value, color }: MetricProps) {
  return (
    <div className="compact-metric" style={{ borderTopColor: color }}>
      <span className="compact-metric-label">{label}</span>
      <span
        className="compact-metric-value"
        style={{ color, transition: `color ${VALUE_TRANSITION_MS}ms` }}
        data-testid={`compact-${label}`}
      >
        {value}
      </span>
    </div>
  );
}

/** 紧凑置顶条：四项核心指标，内容自适应宽度，高度不超过 40 逻辑像素。 */
export function CompactBar() {
  useSnapshotStream();
  const latest = useSnapshotStore((s) => s.latest);

  // 取负载最高的 GPU（PRD §4.1）。
  const gpus = latest?.gpus ?? null;
  const primaryGpu = gpus && gpus.length > 0
    ? gpus.reduce((best, g) =>
        (g.utilization_percent ?? -1) > (best.utilization_percent ?? -1) ? g : best
      )
    : null;

  const rx = latest?.networks?.reduce((sum, n) => sum + (n.rx_bytes_per_sec ?? 0), 0) ?? null;
  const tx = latest?.networks?.reduce((sum, n) => sum + (n.tx_bytes_per_sec ?? 0), 0) ?? null;
  const hasNetwork = latest?.networks !== null && latest?.networks !== undefined;

  return (
    <div
      className="compact-bar"
      data-testid="compact-bar"
      style={{ maxHeight: COMPACT_MAX_HEIGHT }}
      onDoubleClick={() => void openDashboard()}
      title="双击展开仪表盘"
    >
      <Metric label="CPU" value={formatPercent(latest?.cpu?.utilization_percent ?? null)} color={COLORS.cpu} />
      <Metric label="MEM" value={formatPercent(latest?.memory?.used_percent ?? null)} color={COLORS.memory} />
      <Metric
        label="GPU"
        value={formatPercent(primaryGpu?.utilization_percent ?? null)}
        color={COLORS.gpu}
      />
      <Metric
        label="NET"
        value={hasNetwork ? `${compactRate(rx)}↓ ${compactRate(tx)}↑` : "—"}
        color={COLORS.networkDown}
      />
    </div>
  );
}
