import { useEffect, useRef } from "react";
import uPlot from "uplot";

/**
 * 管理 uPlot 命令式 API 的生命周期：创建、数据更新、resize、销毁（PRD §4.4）。
 * 数据更新走 setData 而非重建实例，避免高频采样时反复分配 Canvas。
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
      const width = entries[0]?.contentRect.width;
      if (width && width > 0) plot.setSize({ width, height: opts.height });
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
    plotRef.current?.setData(dataRef.current(), false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);

  return hostRef;
}
