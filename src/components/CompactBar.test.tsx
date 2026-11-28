import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { CompactBar } from "./CompactBar";

// mock Tauri API：测试中不应真正访问窗口/事件系统（AGENTS §5.2）。
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(() => Promise.resolve(() => {})) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  WebviewWindow: { getByLabel: vi.fn(() => Promise.resolve(null)) },
}));

describe("紧凑置顶条", () => {
  it("四个核心指标位置均显示占位符而非零", () => {
    render(<CompactBar />);
    expect(screen.getByTestId("compact-bar")).toBeDefined();
    for (const label of ["CPU", "MEM", "GPU", "NET"]) {
      expect(screen.getByTestId(`compact-${label}`).textContent).toBe("—");
    }
  });

  it("高度上限为 40 逻辑像素", () => {
    const { container } = render(<CompactBar />);
    const bar = container.querySelector("[data-testid='compact-bar']") as HTMLElement;
    expect(bar.style.maxHeight).toBe("40px");
  });
});
