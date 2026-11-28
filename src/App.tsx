import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./App.css";
import "./locales/i18n";
import { CompactBar } from "./components/CompactBar";
import { Dashboard } from "./components/Dashboard";

export type WindowKind = "compact" | "dashboard";

/** 从窗口 label 判断当前形态；非 Tauri 环境（测试/浏览器）默认是仪表盘。 */
export async function detectWindowKind(): Promise<WindowKind> {
  try {
    const label = getCurrentWindow().label;
    return label === "compact" ? "compact" : "dashboard";
  } catch {
    return "dashboard";
  }
}

export default function App() {
  const [kind, setKind] = useState<WindowKind>("dashboard");

  useEffect(() => {
    void detectWindowKind().then(setKind);
  }, []);

  return kind === "compact" ? <CompactBar /> : <Dashboard />;
}
