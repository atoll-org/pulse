import { useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";

export type UpdateStatus = "idle" | "checking" | "available" | "upToDate" | "networkError";

/**
 * 更新检查三段式：check 拿到 update 句柄，confirm 由 UI 决定，install 复用同一句柄。
 * 关键：install 内部绝不再次调用 check（AGENTS 坑 #21），否则第二次网络失败会被误报为安装失败。
 */
export function useUpdater() {
  const [status, setStatus] = useState<UpdateStatus>("idle");
  const [pending, setPending] = useState<Update | null>(null);
  const [error, setError] = useState("");

  const checkForUpdate = async () => {
    setStatus("checking");
    setError("");
    try {
      const update = await check();
      if (update) {
        setPending(update);
        setStatus("available");
      } else {
        setPending(null);
        setStatus("upToDate");
      }
    } catch (e) {
      // 区分网络失败与"已是最新"，不把网络故障误报为最新（PRD §8.5）。
      setError(String(e));
      setStatus("networkError");
    }
  };

  const installPending = async () => {
    if (!pending) return;
    try {
      await pending.downloadAndInstall();
    } catch (e) {
      setError(String(e));
    }
  };

  return { status, error, checkForUpdate, installPending };
}
