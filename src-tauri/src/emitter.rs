//! Tauri 事件出口：把采集层的快照广播给两个 WebView。
//!
//! 这是 EventSink 的一个实现；采集层本身不依赖 Tauri。

use tauri::{AppHandle, Emitter};

use pulse_core::sink::EventSink;
use pulse_core::snapshot::HardwareSnapshot;

pub const SNAPSHOT_EVENT: &str = "pulse://snapshot";

pub struct AppHandleEmitter {
    app: AppHandle,
}

impl AppHandleEmitter {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl EventSink for AppHandleEmitter {
    fn emit(&self, snapshot: &HardwareSnapshot) {
        // emit 可从工作线程安全调用；失败只记录，不影响采样循环。
        if let Err(err) = self.app.emit(SNAPSHOT_EVENT, snapshot) {
            eprintln!("[pulse] 快照广播失败: {err}");
        }
    }
}
