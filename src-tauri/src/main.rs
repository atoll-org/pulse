// 防止 Release 模式额外弹出控制台窗口，不要删除。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod emitter;

use std::sync::atomic::AtomicBool;

use emitter::{AppHandleEmitter, SNAPSHOT_EVENT};
use tauri::Manager;

use pulse_core::{sampler::StaticPolicy, system_sampler};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // 采集层完全独立于 UI，这里只负责把快照经 EventSink 广播出去。
            let emitter = AppHandleEmitter::new(app.handle().clone());
            let mut sampler = system_sampler(StaticPolicy::ac(), emitter);
            let stop = std::sync::Arc::new(AtomicBool::new(false));
            let stop_thread = stop.clone();
            std::thread::Builder::new()
                .name("pulse-sampler".into())
                .spawn(move || sampler.run_loop(&stop_thread))?;

            // 仪表盘按需展开：启动时显示紧凑条，仪表盘隐藏。
            if let Some(compact) = app.get_webview_window("compact") {
                let _ = compact.show();
            }
            let _ = SNAPSHOT_EVENT;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Pulse 启动失败");
}
