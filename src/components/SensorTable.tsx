import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { UNAVAILABLE } from "../lib/format";

/** LHM 桥接传感器全表。桥接不可用时显示引导而非错误弹窗（PRD §3.4）。 */
export function SensorTable() {
  useSnapshotStream();
  const sensors = useSnapshotStore((s) => s.latest?.sensors ?? null);

  return (
    <div className="panel" data-testid="sensor-table">
      <h2>传感器</h2>
      {sensors === null ? (
        <p className="muted">
          传感器桥接不可用。安装 LHM 服务后可读取 CPU 温度、功耗与 NVMe 温度。
        </p>
      ) : sensors.length === 0 ? (
        <p className="muted">桥接已连接，但当前没有可读传感器。</p>
      ) : (
        <table>
          <thead>
            <tr>
              <th>传感器</th>
              <th>数值</th>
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
