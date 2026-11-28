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

pub use clock::{Clock, SystemClock};
pub use provider::{MetricProvider, ProviderError};
pub use providers::{CpuProvider, DiskProvider, MemoryProvider, NetworkProvider};
pub use sampler::{SamplingPolicy, Sampler, StaticPolicy};
pub use sink::EventSink;
pub use snapshot::{HardwareSnapshot, MetricFragment, MetricKind, SCHEMA_VERSION};

/// 用系统时钟装配一条完整的真实采集链路。
pub fn system_sampler<S: EventSink>(
    policy: StaticPolicy,
    sink: S,
) -> Sampler<S, SystemClock> {
    let clock = std::sync::Arc::new(SystemClock);
    let providers: Vec<Box<dyn MetricProvider>> = vec![
        Box::new(CpuProvider::new()),
        Box::new(MemoryProvider::new()),
        Box::new(DiskProvider::new(clock.clone())),
        Box::new(NetworkProvider::new(clock.clone())),
    ];
    Sampler::new(policy, providers, sink, SystemClock)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct CollectingSink(Arc<Mutex<Vec<HardwareSnapshot>>>);

    impl EventSink for CollectingSink {
        fn emit(&self, snapshot: &HardwareSnapshot) {
            self.0.lock().unwrap().push(snapshot.clone());
        }
    }

    #[test]
    fn 采集层脱离tauri输出有效快照() {
        let sink = CollectingSink::default();
        let received = sink.0.clone();
        let mut sampler = system_sampler(StaticPolicy::ac(), sink);

        let snapshot = sampler.sample_once();

        assert_eq!(snapshot.schema_version, SCHEMA_VERSION);
        assert_eq!(snapshot.schema_version, "1.0.0");

        let json = serde_json::to_value(&snapshot).expect("快照必须可序列化");
        for field in ["cpu", "memory", "disks", "networks"] {
            assert!(json.get(field).is_some(), "快照 JSON 应含 {field} 域");
        }
        assert!(
            snapshot.cpu.is_some(),
            "本机的 CPU 域应可采集，不应为空"
        );
        assert!(
            snapshot.memory.as_ref().map(|m| m.total_bytes > 0).unwrap_or(false),
            "内存总量应大于零"
        );
        assert_eq!(received.lock().unwrap().len(), 1, "sink 应收到恰好一个快照");
    }

    #[test]
    fn 快照中不可读取的字段序列化为空值而非零() {
        let sink = CollectingSink::default();
        let mut sampler = system_sampler(StaticPolicy::ac(), sink);
        let snapshot = sampler.sample_once();
        let json = serde_json::to_value(snapshot).unwrap();

        // 检查已知应为空的字段（如磁盘 IOPS），确保 None 没有被写成 0。
        if let Some(disks) = json["disks"].as_array() {
            for disk in disks {
                assert!(disk["read_iops"].is_null(), "read_iops 不可伪造为 0");
                assert!(disk["write_iops"].is_null(), "write_iops 不可伪造为 0");
            }
        }
    }
}
