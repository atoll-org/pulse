import { beforeEach, describe, expect, it } from "vitest";
import { HISTORY_CAPACITY, createSnapshotStore } from "./snapshotStore";
import type { HardwareSnapshot } from "../types/snapshot";

function snap(n: number): HardwareSnapshot {
  return {
    schema_version: "1.0.0",
    captured_at_ms: n,
    cpu: null,
    memory: null,
    disks: null,
    networks: null,
    gpus: null,
    sensors: null,
  };
}

describe("快照 store", () => {
  let store: ReturnType<typeof createSnapshotStore>;

  beforeEach(() => {
    store = createSnapshotStore();
  });

  it("推入后 latest 与 history 同步更新", () => {
    store.getState().push(snap(1));
    expect(store.getState().latest?.captured_at_ms).toBe(1);
    expect(store.getState().history).toHaveLength(1);
  });

  it("历史缓冲区容量固定，超出后丢弃最旧项", () => {
    for (let i = 0; i < HISTORY_CAPACITY + 10; i += 1) {
      store.getState().push(snap(i));
    }
    const state = store.getState();
    expect(state.history).toHaveLength(HISTORY_CAPACITY);
    expect(state.history[0].captured_at_ms).toBe(10);
    expect(state.latest?.captured_at_ms).toBe(HISTORY_CAPACITY + 9);
  });

  it("reset 清空所有状态", () => {
    store.getState().push(snap(1));
    store.getState().reset();
    expect(store.getState().latest).toBeNull();
    expect(store.getState().history).toEqual([]);
  });
});
