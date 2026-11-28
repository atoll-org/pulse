# Pulse

[![version](https://img.shields.io/badge/version-0.1.0-blue.svg)](https://github.com/atoll-org/pulse)

Pulse 是一个原生轻量、以图表为核心的 Windows 硬件监控软件，同时是 [Atoll](https://github.com/atoll-org/atoll) 生态的标准化硬件数据供给层。

采集数据仅在本机处理，不上传、不遥测。

## 当前状态

v0.1 开发中。当前阶段交付独立的 Rust 采集层（`pulse-core`），不依赖 Tauri 或任何 UI，可在无窗口环境下独立运行与测试。

## 本地开发

```bash
# Rust 采集层测试
cargo test --lib --manifest-path src-tauri/Cargo.toml
```

## 许可证

[MIT](LICENSE)
