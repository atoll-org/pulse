// 颜色是指标的身份，不是装饰。同一指标在所有视图中固定同一颜色（PRD §7.3）。
// 数字与文档中的色值保持一致，改动需同步更新 PRD。

export const COLORS = {
  background: "#0E1014",
  textPrimary: "#E8EAED",
  textSecondary: "rgba(232, 234, 237, 0.55)",
  cpu: "#5B9CF5",
  gpu: "#F08A4B",
  memory: "#4DB6A0",
  networkUp: "#9B7EDE",
  networkDown: "#4FC3F7",
  disk: "#8899AA",
  warning: "#E6B84C",
  danger: "#E05C5C",
} as const;

// 卡片表面 = 背景 + 5% 亮度；结构线 = 背景 + 12% 亮度。
// 由 CSS 的 color-mix 在样式层计算，这里只保留字面量便于测试引用。
export const SURFACE = {
  cardLift: 0.05,
  borderLift: 0.12,
  radius: 12,
  gap: 16,
  padding: 20,
} as const;

// 数值变化颜色过渡时长（毫秒），不使用计数递增动画。
export const VALUE_TRANSITION_MS = 180;

// 紧凑条高度上限（逻辑像素），三档 DPI 下均不得超过。
export const COMPACT_MAX_HEIGHT = 40;

// 环形/半环图数据色顺序，保证各视图一致。
export const METRIC_COLOR: Record<"cpu" | "gpu" | "memory" | "network", string> = {
  cpu: COLORS.cpu,
  gpu: COLORS.gpu,
  memory: COLORS.memory,
  network: COLORS.networkDown,
};
