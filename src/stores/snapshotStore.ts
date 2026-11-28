import { create } from "zustand";
import type { HardwareSnapshot } from "../types/snapshot";

// 固定容量环形缓冲区：长时间运行不堆积内存（PRD 非功能需求）。
export const HISTORY_CAPACITY = 600; // 60 秒 × 1Hz，足够覆盖默认 60 秒时间轴

export interface SnapshotState {
  latest: HardwareSnapshot | null;
  history: HardwareSnapshot[];
  push: (snapshot: HardwareSnapshot) => void;
  reset: () => void;
}

export const createSnapshotStore = () =>
  create<SnapshotState>((set) => ({
    latest: null,
    history: [],
    push: (snapshot) =>
      set((state) => {
        const history = [...state.history, snapshot];
        if (history.length > HISTORY_CAPACITY) history.shift();
        return { latest: snapshot, history };
      }),
    reset: () => set({ latest: null, history: [] }),
  }));

// 每个 WebView 各自持有一个实例，不跨窗口共享。
export const useSnapshotStore = createSnapshotStore();
