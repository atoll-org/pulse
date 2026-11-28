import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import type { HardwareSnapshot } from "../types/snapshot";
import { useSnapshotStore } from "../stores/snapshotStore";

export const SNAPSHOT_EVENT = "pulse://snapshot";

/**
 * 订阅 Rust 广播的快照并写入本 WebView 自己的 store。
 * 依赖数组为空：订阅只建立一次，不随渲染重复解绑重绑（AGENTS 坑 #10）。
 */
export function useSnapshotStream(): void {
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    listen<HardwareSnapshot>(SNAPSHOT_EVENT, (event) => {
      if (cancelled) return;
      useSnapshotStore.getState().push(event.payload);
    }).then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);
}
