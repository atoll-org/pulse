// 显示层格式化。核心纪律：null 显示占位符，绝不显示 0 或伪造值。

export const UNAVAILABLE = "—";

/** 百分比：保留 1 位小数，null 返回占位符。 */
export function formatPercent(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  return `${value.toFixed(1)}%`;
}

/** 摄氏度：固定摄氏度，v0.1 不提供华氏切换。 */
export function formatCelsius(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  return `${value.toFixed(1)}°C`;
}

/** 字节速率转 Mbps（1 Mbps = 1,000,000 bit/s = 125,000 byte/s）。 */
export function bytesPerSecToMbps(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  return `${(value / 125_000).toFixed(2)} Mbps`;
}

/** 字节数转人类可读容量。 */
export function formatBytes(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  if (value < 1024) return `${value} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let n = value / 1024;
  let i = 0;
  while (n >= 1024 && i < units.length - 1) {
    n /= 1024;
    i += 1;
  }
  return `${n.toFixed(1)} ${units[i]}`;
}

/** 紧凑条用短格式：速率只显示数值，单位由标签提供。 */
export function compactRate(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return UNAVAILABLE;
  return (value / 125_000).toFixed(1);
}
