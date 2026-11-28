//! Pulse 硬件采集层。
//!
//! 本 crate 完全独立于 Tauri / UI / WebView，可在无窗口环境下单独编译与测试。
//! 采集数据通过 EventSink 推送，UI 层是未来的一个 sink 实现。

pub mod clock;
pub mod provider;
pub mod providers;
pub mod sampler;
pub mod sink;
pub mod snapshot;
