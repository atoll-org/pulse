import { useTranslation } from "react-i18next";
import { useSnapshotStream } from "../hooks/useSnapshotStream";
import { useSnapshotStore } from "../stores/snapshotStore";
import { bytesPerSecToMbps, UNAVAILABLE } from "../lib/format";
import { COLORS } from "../lib/tokens";

/** 网络接口列表：每块网卡的上下行速率与累计流量。 */
export function NetworkPanel() {
  const { t } = useTranslation();
  useSnapshotStream();
  const networks = useSnapshotStore((s) => s.latest?.networks ?? null);

  return (
    <div className="panel" data-testid="network-panel">
      <h2>{t("section.networkInterfaces")}</h2>
      {networks === null || networks.length === 0 ? (
        <p className="muted">{UNAVAILABLE}</p>
      ) : (
        <table>
          <thead>
            <tr>
              <th>{t("section.interface")}</th>
              <th style={{ color: COLORS.networkDown }}>{t("section.downRate")}</th>
              <th style={{ color: COLORS.networkUp }}>{t("section.upRate")}</th>
              <th>{t("section.total")}</th>
            </tr>
          </thead>
          <tbody>
            {networks.map((n) => (
              <tr key={n.interface_name}>
                <td>{n.interface_name}</td>
                <td className="numeric">{bytesPerSecToMbps(n.rx_bytes_per_sec)}</td>
                <td className="numeric">{bytesPerSecToMbps(n.tx_bytes_per_sec)}</td>
                <td className="numeric muted small">
                  {n.rx_bytes_total === null ? UNAVAILABLE : `${(n.rx_bytes_total / 1_000_000_000).toFixed(2)} GB`}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
