import { describe, expect, it } from "vitest";
import { UNAVAILABLE, bytesPerSecToMbps, compactRate, formatBytes, formatCelsius, formatPercent } from "./format";

describe("显示格式化", () => {
  it("空值一律显示占位符而不是零", () => {
    expect(formatPercent(null)).toBe(UNAVAILABLE);
    expect(formatCelsius(null)).toBe(UNAVAILABLE);
    expect(bytesPerSecToMbps(null)).toBe(UNAVAILABLE);
    expect(formatBytes(null)).toBe(UNAVAILABLE);
    expect(compactRate(null)).toBe(UNAVAILABLE);
  });

  it("非有限数也不伪造数值", () => {
    expect(formatPercent(Number.NaN)).toBe(UNAVAILABLE);
    expect(formatCelsius(Number.POSITIVE_INFINITY)).toBe(UNAVAILABLE);
  });

  it("百分比保留一位小数", () => {
    expect(formatPercent(42.36)).toBe("42.4%");
  });

  it("字节速率按 125000 字节每 Mbps 换算", () => {
    expect(bytesPerSecToMbps(125_000)).toBe("1.00 Mbps");
    expect(bytesPerSecToMbps(1_250_000)).toBe("10.00 Mbps");
  });

  it("容量按 1024 进制进位", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(1024 * 1024 * 1024)).toBe("1.0 GB");
  });
});
