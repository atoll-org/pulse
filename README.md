# Pulse

[![version](https://img.shields.io/badge/version-0.1.0-blue.svg)](https://github.com/atoll-org/pulse)

Pulse 是一个原生轻量、以图表为核心的 Windows 硬件监控软件，同时是 [Atoll](https://github.com/atoll-org/atoll) 生态的标准化硬件数据供给层。

采集数据仅在本机处理，不上传、不遥测。

## 界面

单一主窗口的全面监控台：一个标准窗口内以图表呈现全部指标域，不是侧边栏或悬浮小窗。

- 四张环形状态卡片：CPU、GPU、内存、网络
- 2×2 时间序列图表（uPlot）：CPU 利用率、GPU 利用率与温度、内存历史、网络吞吐
- 详情区：逐核热力矩阵、GPU 逐卡详情、磁盘列表与吞吐、网络接口、传感器全表
- 中英双语（跟随系统语言，可在设置中切换）、深色主题、等宽数字

## 技术栈

- Rust 采集层（`pulse-core`）：独立于 Tauri，可在无窗口环境下测试；sysinfo + NVML + ADLX + WMI + LHM 命名管道
- Tauri 2 单窗口壳：推送驱动 IPC，通过 `EventSink` 广播 `HardwareSnapshot`
- React + TypeScript + Zustand + uPlot

## 本地开发

```bash
pnpm install

# 三条门禁
cargo test --lib --manifest-path src-tauri/Cargo.toml
pnpm test
npx tsc --noEmit

# 启动应用
pnpm tauri dev
```

> Windows 上若 cargo 报 `CRYPT_E_REVOCATION_OFFLINE`，设置环境变量 `CARGO_HTTP_CHECK_REVOKE=false`。

## 许可证

[MIT](LICENSE)
