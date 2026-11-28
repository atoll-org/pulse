import { useTranslation } from "react-i18next";
import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { formatCelsius, formatPercent, UNAVAILABLE } from "../lib/format";
import type { GpuSnapshot } from "../types/snapshot";

function GpuCard({ gpu, t }: { gpu: GpuSnapshot; t: (key: string) => string }) {
  const rows: [string, string][] = [
    [t("section.gpuField.utilization"), gpu.capabilities.utilization ? formatPercent(gpu.utilization_percent) : UNAVAILABLE],
    [t("section.gpuField.edge"), gpu.capabilities.temperature ? formatCelsius(gpu.temperature_celsius) : UNAVAILABLE],
    [t("section.gpuField.hotspot"), gpu.capabilities.hotspot_temperature ? formatCelsius(gpu.hotspot_temperature_celsius) : UNAVAILABLE],
    [t("section.gpuField.intake"), gpu.capabilities.intake_temperature ? formatCelsius(gpu.intake_temperature_celsius) : UNAVAILABLE],
    [t("section.gpuField.coreClock"), gpu.capabilities.core_frequency && gpu.core_frequency_mhz !== null ? `${gpu.core_frequency_mhz} MHz` : UNAVAILABLE],
    [t("section.gpuField.power"), gpu.capabilities.power && gpu.power_watts !== null ? `${gpu.power_watts.toFixed(1)} W` : UNAVAILABLE],
    [t("section.gpuField.fan"), gpu.capabilities.fan_speed && gpu.fan_speed_rpm !== null ? `${gpu.fan_speed_rpm} RPM` : UNAVAILABLE],
    [t("section.gpuField.vram"), gpu.capabilities.vram && gpu.memory_used_bytes !== null ? `${(gpu.memory_used_bytes / 1_073_741_824).toFixed(1)} GB` : UNAVAILABLE],
  ];

  return (
    <div className="gpu-detail" data-testid={`gpu-detail-${gpu.id}`}>
      <div className="gpu-detail-title">
        <strong>{gpu.name}</strong>
        <span className="muted small">{gpu.vendor}</span>
      </div>
      <div className="gpu-detail-grid">
        {rows.map(([label, value]) => (
          <div key={label} className="gpu-detail-row">
            <span className="muted small">{label}</span>
            <span className="numeric">{value}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

/** 逐 GPU 详情：每块卡独立展示，能力不支持的字段诚实标注不可用。 */
export function GpuPanel() {
  const { t } = useTranslation();
  useSnapshotStream();
  const gpus = useSnapshotStore((s) => s.latest?.gpus ?? null);

  return (
    <div className="panel" data-testid="gpu-panel">
      <h2>{t("section.gpuDetail")}</h2>
      {gpus === null || gpus.length === 0 ? (
        <p className="muted">{t("section.noGpu")}</p>
      ) : (
        <div className="gpu-list">
          {gpus.map((gpu) => <GpuCard key={gpu.id} gpu={gpu} t={t} />)}
        </div>
      )}
    </div>
  );
}
