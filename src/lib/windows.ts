// 窗口操作封装，测试时可 mock @tauri-apps/api 底层模块（AGENTS §5.2）。
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

/** 唤起仪表盘：已存在则聚焦，不存在则创建。 */
export async function openDashboard(): Promise<void> {
  const existing = await WebviewWindow.getByLabel("dashboard");
  if (existing) {
    await existing.setFocus();
    return;
  }
  // 窗口已在 tauri.conf.json 声明但未显示，这里只显示，不重复创建。
  const window = await WebviewWindow.getByLabel("dashboard");
  if (window) await window.show();
}
