// 防止 Release 模式额外弹出控制台窗口，不要删除。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod emitter;

use std::sync::atomic::AtomicBool;

use emitter::AppHandleEmitter;

use pulse_core::{platform::BatteryAwarePolicy, system_sampler};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            // 采集层完全独立于 UI，这里只负责把快照经 EventSink 广播给主窗口。
            let emitter = AppHandleEmitter::new(app.handle().clone());
            let mut sampler = system_sampler(BatteryAwarePolicy::new(), emitter);
            let stop = std::sync::Arc::new(AtomicBool::new(false));
            let stop_thread = stop.clone();
            std::thread::Builder::new()
                .name("pulse-sampler".into())
                .spawn(move || sampler.run_loop(&stop_thread))?;

            // 主窗口在 tauri.conf.json 中声明为启动时可见，无需代码干预。
            let _ = &app;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Pulse 启动失败");
}
