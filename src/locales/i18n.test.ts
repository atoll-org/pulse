import { describe, expect, it } from "vitest";
import zhCN from "./zh-CN.json";
import en from "./en.json";
import { flattenKeys } from "./i18n";

describe("中英文案键集", () => {
  it("两份语言文件的键集完全对齐", () => {
    const zh = flattenKeys(zhCN as Record<string, unknown>).sort();
    const enKeys = flattenKeys(en as Record<string, unknown>).sort();
    expect(zh).toEqual(enKeys);
  });

  it("所有键都有非空译文", () => {
    for (const [key, value] of Object.entries(flattenValues(en as Record<string, unknown>))) {
      expect(value.length, `en.${key} 不应为空`).toBeGreaterThan(0);
    }
    for (const [key, value] of Object.entries(flattenValues(zhCN as Record<string, unknown>))) {
      expect(value.length, `zh-CN.${key} 不应为空`).toBeGreaterThan(0);
    }
  });
});

function flattenValues(obj: Record<string, unknown>, prefix = ""): Record<string, string> {
  return Object.entries(obj).reduce<Record<string, string>>((acc, [key, value]) => {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === "string") acc[path] = value;
    else if (typeof value === "object" && value !== null)
      Object.assign(acc, flattenValues(value as Record<string, unknown>, path));
    return acc;
  }, {});
}
