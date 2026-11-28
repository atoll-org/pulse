import { useTranslation } from "react-i18next";
import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { UNAVAILABLE } from "../lib/format";

/** LHM 桥接传感器全表。桥接不可用时显示引导而非错误弹窗（PRD §3.4）。 */
export function SensorTable() {
  const { t } = useTranslation();
  useSnapshotStream();
  const sensors = useSnapshotStore((s) => s.latest?.sensors ?? null);

  return (
    <div className="panel" data-testid="sensor-table">
      <h2>{t("section.sensors")}</h2>
      {sensors === null ? (
        <p className="muted">{t("sensor.bridgeUnavailable")}</p>
      ) : sensors.length === 0 ? (
        <p className="muted">{t("sensor.empty")}</p>
      ) : (
        <table>
          <thead>
            <tr>
              <th>{t("section.sensors")}</th>
              <th>{t("section.value")}</th>
            </tr>
          </thead>
          <tbody>
            {sensors.map((s) => (
              <tr key={s.id}>
                <td>{s.id}</td>
                <td className="numeric">
                  {s.value === null ? UNAVAILABLE : `${s.value.toFixed(1)} ${s.unit}`}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
