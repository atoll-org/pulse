import type { ReactNode } from "react";
import { formatCelsius } from "../lib/format";
import { SURFACE, VALUE_TRANSITION_MS } from "../lib/tokens";

interface RingCardProps {
  label: string;
  value: number | null;
  /** 环中心显示的内容；数值或自定义多行结构。 */
  displayValue: ReactNode;
  color: string;
  sublabel?: string;
  /** GPU 卡片显示温度。 */
  temperature?: number | null;
  /** 数值字号，网络卡片这类长文本用更小字号。 */
  valueSize?: number;
}

const RADIUS = 42;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

/**
 * 环形仪表卡片。布局纪律：数值只落在环的内圈，型号/温度等元信息放在环下方，
 * 两者不重叠（早期版本用 absolute inset:0 覆盖整卡，导致文字压在环上）。
 */
export function RingCard({
  label,
  value,
  displayValue,
  color,
  sublabel,
  temperature,
  valueSize = 24,
}: RingCardProps) {
  const clamped = value === null ? 0 : Math.max(0, Math.min(100, value));
  const dash = (clamped / 100) * CIRCUMFERENCE;

  return (
    <div
      className="ring-card"
      data-testid={`ring-${label}`}
      style={{
        backgroundColor: `color-mix(in srgb, var(--bg-base) ${100 - SURFACE.cardLift * 100}%, white)`,
        border: `1px solid color-mix(in srgb, var(--bg-base) ${100 - SURFACE.borderLift * 100}%, white)`,
        borderRadius: SURFACE.radius,
        padding: SURFACE.padding,
      }}
    >
      <div className="ring-card-label">{label}</div>
      <div className="ring-visual">
        <svg viewBox="0 0 100 100" className="ring-svg" aria-hidden="true">
          <circle cx="50" cy="50" r={RADIUS} className="ring-track" />
          <circle
            cx="50"
            cy="50"
            r={RADIUS}
            className="ring-value"
            stroke={color}
            strokeDasharray={`${dash} ${CIRCUMFERENCE - dash}`}
            style={{ transition: `stroke-dasharray ${VALUE_TRANSITION_MS}ms` }}
          />
        </svg>
        <div className="ring-card-center">
          <span
            className="ring-card-value"
            style={{ color, fontSize: valueSize }}
            data-testid={`ring-value-${label}`}
          >
            {displayValue}
          </span>
        </div>
      </div>
      <div className="ring-card-meta">
        {temperature !== undefined && (
          <span className="ring-card-sub">{formatCelsius(temperature)}</span>
        )}
        {sublabel && (
          <span className="ring-card-sub" title={sublabel}>
            {sublabel}
          </span>
        )}
      </div>
    </div>
  );
}
