# Pulse

[![version](https://img.shields.io/badge/version-0.1.0-blue.svg)](https://github.com/atoll-org/pulse)

Pulse 是一个原生轻量、以图表为核心的 Windows 硬件监控软件，同时是 [Atoll](https://github.com/atoll-org/atoll) 生态的标准化硬件数据供给层。

采集数据仅在本机处理，不上传、不遥测。

## 当前状态

v0.1 开发中。已交付：

- 独立的 Rust 采集层（`pulse-core`），无 Tauri 依赖，可在无窗口环境下测试
- Tauri 2 双窗口壳：紧凑置顶条 + 完整仪表盘
- React + TypeScript 前端：环形卡片、uPlot 趋势图、逐核热力矩阵、传感器表
- 中英双语界面（跟随系统语言，可在设置中切换）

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
