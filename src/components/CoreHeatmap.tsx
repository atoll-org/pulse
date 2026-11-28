import { useTranslation } from "react-i18next";
import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { UNAVAILABLE } from "../lib/format";
import { COLORS } from "../lib/tokens";

/** 逐核热力矩阵：CSS Grid + 背景色映射，背景透明度随利用率变化。 */
export function CoreHeatmap() {
  const { t } = useTranslation();
  useSnapshotStream();
  const cores = useSnapshotStore((s) => s.latest?.cpu?.per_core_utilization_percent ?? null);

  if (!cores) {
    return (
      <div className="panel" data-testid="core-heatmap">
        <h2>{t("section.cores")}</h2>
        <p className="muted">{UNAVAILABLE}</p>
      </div>
    );
  }

  return (
    <div className="panel" data-testid="core-heatmap">
      <h2>{t("section.cores")}</h2>
      <div className="core-grid">
        {cores.map((usage, i) => {
          const value = usage ?? 0;
          const alpha = Math.max(0.08, Math.min(1, value / 100));
          return (
            <div
              key={i}
              className="core-cell"
              data-testid={`core-${i}`}
              title={usage === null ? UNAVAILABLE : `${usage.toFixed(1)}%`}
              style={{ backgroundColor: `color-mix(in srgb, ${COLORS.cpu} ${alpha * 100}%, transparent)` }}
            >
              <span>{i}</span>
              <span className="core-value">{usage === null ? UNAVAILABLE : `${value.toFixed(0)}%`}</span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
