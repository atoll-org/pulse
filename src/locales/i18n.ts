import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import zhCN from "./zh-CN.json";
import en from "./en.json";

export const resources = { "zh-CN": { translation: zhCN }, en: { translation: en } } as const;

/** 扁平化键集，用于测试对齐。 */
export function flattenKeys(obj: Record<string, unknown>, prefix = ""): string[] {
  return Object.entries(obj).flatMap(([key, value]) => {
    const path = prefix ? `${prefix}.${key}` : key;
    return typeof value === "object" && value !== null
      ? flattenKeys(value as Record<string, unknown>, path)
      : [path];
  });
}

const systemLang = typeof navigator !== "undefined" && navigator.language.toLowerCase().startsWith("zh")
  ? "zh-CN"
  : "en";

const stored = typeof localStorage !== "undefined" ? localStorage.getItem("pulse.language") : null;
const initialLang = stored === "zh-CN" || stored === "en" ? stored : systemLang;

void i18n.use(initReactI18next).init({
  resources,
  lng: initialLang,
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});

export function setLanguage(lang: "zh-CN" | "en"): void {
  void i18n.changeLanguage(lang);
  if (typeof localStorage !== "undefined") localStorage.setItem("pulse.language", lang);
}

export default i18n;
