import { useTranslation } from "react-i18next";
import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { formatBytes, UNAVAILABLE } from "../lib/format";
import { COLORS } from "../lib/tokens";

/** 磁盘列表：各卷容量、使用率与读写吞吐。 */
export function DiskPanel() {
  const { t } = useTranslation();
  useSnapshotStream();
  const disks = useSnapshotStore((s) => s.latest?.disks ?? null);

  return (
    <div className="panel" data-testid="disk-panel">
      <h2>{t("section.disks")}</h2>
      {disks === null || disks.length === 0 ? (
        <p className="muted">{UNAVAILABLE}</p>
      ) : (
        <table>
          <thead>
            <tr>
              <th>{t("section.volume")}</th>
              <th>{t("section.usage")}</th>
              <th>{t("section.read")}</th>
              <th>{t("section.write")}</th>
            </tr>
          </thead>
          <tbody>
            {disks.map((d) => (
              <tr key={`${d.name}-${d.mount_point}`}>
                <td>
                  {d.name}
                  <div className="bar-track">
                    <div
                      className="bar-fill"
                      style={{
                        width: `${Math.max(0, Math.min(100, d.used_percent ?? 0))}%`,
                        backgroundColor: COLORS.disk,
                      }}
                    />
                  </div>
                  <span className="muted small">
                    {formatBytes(d.used_bytes)} / {formatBytes(d.total_bytes)}
                  </span>
                </td>
                <td className="numeric">{d.used_percent === null ? UNAVAILABLE : `${d.used_percent.toFixed(1)}%`}</td>
                <td className="numeric">
                  {d.read_bytes_per_sec === null ? UNAVAILABLE : `${formatBytes(d.read_bytes_per_sec)}/s`}
                </td>
                <td className="numeric">
                  {d.write_bytes_per_sec === null ? UNAVAILABLE : `${formatBytes(d.write_bytes_per_sec)}/s`}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
