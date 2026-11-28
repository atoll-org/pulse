import { useEffect, useRef } from "react";
import uPlot from "uplot";

/**
 * 管理 uPlot 命令式 API 的生命周期：创建、数据更新、resize、销毁（PRD §4.4）。
 * 数据更新走 setData 而非重建实例，避免高频采样时反复分配 Canvas。
 *
 * 宽高都必须跟随容器：只同步宽度会让图表在固定高度的卡片里错位。
 */
export function useUPlot(
  options: () => uPlot.Options,
  data: () => uPlot.AlignedData,
  deps: unknown[],
): React.RefObject<HTMLDivElement | null> {
  const hostRef = useRef<HTMLDivElement>(null);
  const plotRef = useRef<uPlot | null>(null);
  const optionsRef = useRef(options);
  const dataRef = useRef(data);
  optionsRef.current = options;
  dataRef.current = data;

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    const opts = optionsRef.current();
    const plot = new uPlot(opts, dataRef.current(), host);
    plotRef.current = plot;

    const observer = new ResizeObserver((entries) => {
      const rect = entries[0]?.contentRect;
      if (!rect || rect.width <= 0 || rect.height <= 0) return;
      const current = plotRef.current;
      if (!current) return;
      // 尺寸未变时不重建，避免每秒采样都触发一次重绘抖动。
      if (Math.abs(current.width - rect.width) < 1 && Math.abs(current.height - rect.height) < 1) return;
      current.setSize({ width: Math.floor(rect.width), height: Math.floor(rect.height) });
    });
    observer.observe(host);

    return () => {
      observer.disconnect();
      plot.destroy();
      plotRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    // resetScales 必须为 true：x 轴由固定 60 秒 range 函数控制，不重置会让坐标
    // 停留在首次单点时刻，后续数据点全被裁到可视范围外，表现为曲线永远不出现。
    plotRef.current?.setData(dataRef.current(), true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);

  return hostRef;
}
