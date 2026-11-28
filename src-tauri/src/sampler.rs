//! 采样循环：按策略调度各 provider，把结果合并为快照后经 sink 推送。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::clock::{Clock, SystemClock};
use crate::provider::MetricProvider;
use crate::snapshot::{HardwareSnapshot, MetricFragment, MetricKind};
use crate::sink::EventSink;

/// 决定每个指标域多久采一次，以及主循环的空转间隔。
///
/// 频率逻辑放在策略里而非 provider 内，后续接电池状态时只需新增一个实现，
/// 采样循环与 provider 都不用改。
pub trait SamplingPolicy: Send {
    fn interval(&self, kind: MetricKind) -> Duration;
    fn tick(&self) -> Duration;
}

/// 固定间隔策略。
#[derive(Debug, Clone, Copy)]
pub struct StaticPolicy {
    cpu: Duration,
    memory: Duration,
    network: Duration,
    disk: Duration,
    gpu: Duration,
    sensors: Duration,
    tick: Duration,
}

impl StaticPolicy {
    /// 构造自定义间隔（测试用）。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cpu: Duration,
        memory: Duration,
        network: Duration,
        disk: Duration,
        gpu: Duration,
        sensors: Duration,
        tick: Duration,
    ) -> Self {
        Self {
            cpu,
            memory,
            network,
            disk,
            gpu,
            sensors,
            tick,
        }
    }

    /// 插电默认：CPU / 内存 / 网络 1 秒，GPU 2 秒，磁盘与 LHM 桥接 5 秒，主循环 100 毫秒。
    pub fn ac() -> Self {
        Self::new(
            Duration::from_secs(1),
            Duration::from_secs(1),
            Duration::from_secs(1),
            Duration::from_secs(5),
            Duration::from_secs(2),
            Duration::from_secs(5),
            Duration::from_millis(100),
        )
    }

    /// 电池降频：CPU / 内存 2 秒，GPU 5 秒，磁盘与 LHM 桥接 10 秒；网络保持 1 秒。
    pub fn battery() -> Self {
        Self::new(
            Duration::from_secs(2),
            Duration::from_secs(2),
            Duration::from_secs(1),
            Duration::from_secs(10),
            Duration::from_secs(5),
            Duration::from_secs(10),
            Duration::from_millis(100),
        )
    }
}

impl SamplingPolicy for StaticPolicy {
    fn interval(&self, kind: MetricKind) -> Duration {
        match kind {
            MetricKind::Cpu => self.cpu,
            MetricKind::Memory => self.memory,
            MetricKind::Network => self.network,
            MetricKind::Disk => self.disk,
            MetricKind::Gpu => self.gpu,
            MetricKind::Sensors => self.sensors,
        }
    }

    fn tick(&self) -> Duration {
        self.tick
    }
}

/// 持有一组 provider，按策略采样并推送快照。
pub struct Sampler<S: EventSink, C: Clock = SystemClock, P: SamplingPolicy = StaticPolicy> {
    policy: P,
    providers: Vec<Box<dyn MetricProvider>>,
    sink: S,
    clock: C,
    /// 按 provider 索引而非指标域记录上次采样：多块 GPU 是同 kind 的多个实例，
    /// 若按 kind 记录，第二块永远不会到期。
    last_ms: HashMap<usize, u64>,
    /// 每个 provider 最近一次成功采集的结果。
    ///
    /// 主循环节奏（100ms）远快于各域采样间隔（1–10s）。若每次都用空快照组装，
    /// 未到期的域会在两次采样之间变成 `None`，前端表现为数值闪空、曲线断裂、
    /// 每秒十次重渲染。这里缓存最近结果，保证每次推送都是完整视图。
    last_fragments: HashMap<usize, MetricFragment>,
}

impl<S: EventSink, C: Clock, P: SamplingPolicy> Sampler<S, C, P> {
    pub fn new(policy: P, providers: Vec<Box<dyn MetricProvider>>, sink: S, clock: C) -> Self {
        Self {
            policy,
            providers,
            sink,
            clock,
            last_ms: HashMap::new(),
            last_fragments: HashMap::new(),
        }
    }

    /// 按各域间隔采样，组装完整快照。
    ///
    /// 只有本轮确实有 provider 到期并执行采集时才推送；100ms 空转不打扰前端。
    /// provider 失败时移除其缓存，该域如实为空，不沿用陈旧值。
    pub fn sample_once(&mut self) -> HardwareSnapshot {
        let now = self.clock.now_ms();
        let mut collected = false;

        for (index, provider) in self.providers.iter_mut().enumerate() {
            let kind = provider.kind();
            let wait_ms = self.policy.interval(kind).as_millis() as u64;
            let due = match self.last_ms.get(&index) {
                // 用 >= 而非 >：间隔刚好到达时必须采样。
                Some(last) => now.saturating_sub(*last) >= wait_ms,
                None => true,
            };
            if !due {
                continue;
            }

            // 成功与失败都更新时间戳，避免持续捶打一个失败的 provider。
            self.last_ms.insert(index, now);
            collected = true;
            match provider.collect() {
                Ok(fragment) => {
                    self.last_fragments.insert(index, fragment);
                }
                Err(err) => {
                    let _ = err; // 错误码留给后续日志层，本阶段只保证不中断其他 provider。
                    self.last_fragments.remove(&index);
                }
            }
        }

        let snapshot = self.assemble(now);
        if collected {
            self.sink.emit(&snapshot);
        }
        snapshot
    }

    /// 用各 provider 最近一次成功的结果组装完整快照。
    ///
    /// 按 provider 索引排序而非直接遍历 HashMap：后者顺序不稳定，多 GPU 时会让
    /// 卡片顺序在每次刷新间跳动。
    fn assemble(&self, captured_at_ms: u64) -> HardwareSnapshot {
        let mut snapshot = HardwareSnapshot::new(captured_at_ms);
        let mut indexes: Vec<usize> = self.last_fragments.keys().copied().collect();
        indexes.sort_unstable();
        for index in indexes {
            if let Some(fragment) = self.last_fragments.get(&index) {
                snapshot.merge(fragment.clone());
            }
        }
        snapshot
    }

    /// 持续采样直到 `stop` 被置位。
    pub fn run_loop(&mut self, stop: &AtomicBool) {
        while !stop.load(Ordering::Relaxed) {
            self.sample_once();
            std::thread::sleep(self.policy.tick());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::FakeClock;
    use crate::provider::ProviderError;
    use crate::snapshot::{CpuSnapshot, DiskSnapshot, MemorySnapshot, NetworkSnapshot};
    use crate::sink::EventSink;
    use std::sync::{Arc, Mutex};

    #[derive(Clone)]
    struct CollectingSink(Arc<Mutex<Vec<HardwareSnapshot>>>);

    impl EventSink for CollectingSink {
        fn emit(&self, snapshot: &HardwareSnapshot) {
            self.0.lock().unwrap().push(snapshot.clone());
        }
    }

    struct FakeProvider {
        kind: MetricKind,
        calls: Arc<Mutex<usize>>,
        fail: bool,
    }

    impl FakeProvider {
        fn new(kind: MetricKind, calls: Arc<Mutex<usize>>, fail: bool) -> Self {
            Self { kind, calls, fail }
        }
    }

    impl MetricProvider for FakeProvider {
        fn kind(&self) -> MetricKind {
            self.kind
        }

        fn collect(&mut self) -> Result<crate::snapshot::MetricFragment, ProviderError> {
            *self.calls.lock().unwrap() += 1;
            if self.fail {
                return Err(ProviderError::ReadFailed("fake"));
            }
            Ok(match self.kind {
                MetricKind::Cpu => crate::snapshot::MetricFragment::Cpu(CpuSnapshot {
                    model: None,
                    vendor: None,
                    physical_cores: None,
                    logical_cores: None,
                    utilization_percent: Some(1.0),
                    per_core_utilization_percent: None,
                    frequency_mhz: None,
                }),
                MetricKind::Memory => crate::snapshot::MetricFragment::Memory(MemorySnapshot {
                    total_bytes: 100,
                    used_bytes: None,
                    available_bytes: None,
                    used_percent: None,
                    swap_total_bytes: None,
                    swap_used_bytes: None,
                }),
                MetricKind::Disk => crate::snapshot::MetricFragment::Disks(vec![DiskSnapshot {
                    name: "C:".into(),
                    mount_point: "C:\\".into(),
                    total_bytes: None,
                    used_bytes: None,
                    used_percent: None,
                    read_bytes_per_sec: None,
                    write_bytes_per_sec: None,
                    read_iops: None,
                    write_iops: None,
                }]),
                MetricKind::Network => {
                    crate::snapshot::MetricFragment::Networks(vec![NetworkSnapshot {
                        interface_name: "eth0".into(),
                        rx_bytes_per_sec: None,
                        tx_bytes_per_sec: None,
                        rx_bytes_total: None,
                        tx_bytes_total: None,
                    }])
                }
                MetricKind::Gpu => {
                    use crate::snapshot::{GpuCapabilities, GpuSnapshot, GpuVendor};
                    crate::snapshot::MetricFragment::Gpu(GpuSnapshot::new(
                        "fake-gpu".into(),
                        "Fake GPU".into(),
                        GpuVendor::Nvidia,
                        GpuCapabilities::none(),
                    ))
                }
                MetricKind::Sensors => {
                    return Err(ProviderError::NotAvailable);
                }
            })
        }
    }

    fn all_providers(
        calls: &[Arc<Mutex<usize>>],
    ) -> Vec<Box<dyn MetricProvider>> {
        let kinds = [
            MetricKind::Cpu,
            MetricKind::Memory,
            MetricKind::Disk,
            MetricKind::Network,
        ];
        kinds
            .iter()
            .zip(calls)
            .map(|(kind, count)| {
                Box::new(FakeProvider::new(*kind, count.clone(), false)) as Box<dyn MetricProvider>
            })
            .collect()
    }

    #[test]
    fn 首次采样调用全部provider() {
        let calls: Vec<_> = (0..4).map(|_| Arc::new(Mutex::new(0))).collect();
        let clock = FakeClock::new(0);
        let mut sampler = Sampler::new(StaticPolicy::ac(), all_providers(&calls), CollectingSink(Arc::new(Mutex::new(vec![]))), clock);

        sampler.sample_once();

        for (i, count) in calls.iter().enumerate() {
            assert_eq!(*count.lock().unwrap(), 1, "第 {i} 个 provider 首次应被调用一次");
        }
    }

    #[test]
    fn 一秒后仅cpu内存网络到期磁盘未到期() {
        let calls: Vec<_> = (0..4).map(|_| Arc::new(Mutex::new(0))).collect();
        let clock = FakeClock::new(0);
        let mut sampler = Sampler::new(StaticPolicy::ac(), all_providers(&calls), CollectingSink(Arc::new(Mutex::new(vec![]))), clock);

        sampler.sample_once();
        sampler.clock.advance(1000);
        sampler.sample_once();

        let counts: Vec<_> = calls.iter().map(|c| *c.lock().unwrap()).collect();
        assert_eq!(counts[0], 2, "CPU 间隔 1 秒，边界应到期");
        assert_eq!(counts[1], 2, "内存间隔 1 秒，边界应到期");
        assert_eq!(counts[2], 1, "磁盘间隔 5 秒，1 秒时不应到期");
        assert_eq!(counts[3], 2, "网络间隔 1 秒，边界应到期");
    }

    #[test]
    fn 五秒后磁盘到期() {
        let calls: Vec<_> = (0..4).map(|_| Arc::new(Mutex::new(0))).collect();
        let clock = FakeClock::new(0);
        let mut sampler = Sampler::new(StaticPolicy::ac(), all_providers(&calls), CollectingSink(Arc::new(Mutex::new(vec![]))), clock);

        sampler.sample_once();
        sampler.clock.advance(5000);
        let snapshot = sampler.sample_once();

        assert_eq!(*calls[2].lock().unwrap(), 2, "磁盘间隔 5 秒，边界应到期");
        assert!(snapshot.disks.is_some(), "磁盘到期后快照应包含磁盘域");
    }

    #[test]
    fn 电池策略下cpu两秒磁盘十秒网络仍一秒() {
        let calls: Vec<_> = (0..4).map(|_| Arc::new(Mutex::new(0))).collect();
        let clock = FakeClock::new(0);
        let mut sampler = Sampler::new(StaticPolicy::battery(), all_providers(&calls), CollectingSink(Arc::new(Mutex::new(vec![]))), clock);

        sampler.sample_once();
        sampler.clock.advance(1000);
        sampler.sample_once();
        let after_1s: Vec<_> = calls.iter().map(|c| *c.lock().unwrap()).collect();
        assert_eq!(after_1s[0], 1, "电池下 CPU 2 秒，1 秒时不应到期");
        assert_eq!(after_1s[1], 1, "电池下内存 2 秒，1 秒时不应到期");
        assert_eq!(after_1s[2], 1, "电池下磁盘 10 秒，1 秒时不应到期");
        assert_eq!(after_1s[3], 2, "网络降频清单未包含，仍为 1 秒");

        sampler.clock.advance(1000);
        sampler.sample_once();
        assert_eq!(*calls[0].lock().unwrap(), 2, "电池下 CPU 满 2 秒应到期");
    }

    #[test]
    fn provider失败时该域保持空且其他域正常输出() {
        let failed_call = Arc::new(Mutex::new(0));
        let ok_call = Arc::new(Mutex::new(0));
        let providers: Vec<Box<dyn MetricProvider>> = vec![
            Box::new(FakeProvider::new(MetricKind::Cpu, failed_call.clone(), true)),
            Box::new(FakeProvider::new(MetricKind::Memory, ok_call.clone(), false)),
        ];
        let mut sampler = Sampler::new(StaticPolicy::ac(), providers, CollectingSink(Arc::new(Mutex::new(vec![]))), FakeClock::new(0));

        let snapshot = sampler.sample_once();

        assert!(snapshot.cpu.is_none(), "采集失败的 CPU 域必须保持 None，不能填 0");
        assert!(snapshot.memory.is_some(), "另一个 provider 不应被失败影响");
        assert_eq!(*failed_call.lock().unwrap(), 1);
        assert_eq!(*ok_call.lock().unwrap(), 1);
    }

    #[test]
    fn 同一指标域的两块gpu各自独立采样() {
        // 回归钉住：调度键必须按 provider 索引，按 kind 会让第二块 GPU 永远不被采集。
        let calls: Vec<_> = (0..2).map(|_| Arc::new(Mutex::new(0))).collect();
        let providers: Vec<Box<dyn MetricProvider>> = calls
            .iter()
            .map(|c| Box::new(FakeProvider::new(MetricKind::Gpu, c.clone(), false)) as Box<dyn MetricProvider>)
            .collect();
        let mut sampler = Sampler::new(
            StaticPolicy::ac(),
            providers,
            CollectingSink(Arc::new(Mutex::new(vec![]))),
            FakeClock::new(0),
        );

        let snapshot = sampler.sample_once();

        assert_eq!(*calls[0].lock().unwrap(), 1, "第一块 GPU 应被采样");
        assert_eq!(*calls[1].lock().unwrap(), 1, "第二块 GPU 也独立采样，不能被第一块遮挡");
        assert_eq!(
            snapshot.gpus.expect("GPU 域应有值").len(),
            2,
            "两块 GPU 都应进入快照，不能互相覆盖"
        );
    }

    #[test]
    fn 未到期的域沿用上次采样值而不是变空() {
        // 回归钉住用户反馈的"桌面窗口一直刷新、显示不连续"：
        // 主循环 100ms 一次，若每次都用空快照组装，CPU/磁盘会在两次采样之间闪空。
        let calls: Vec<_> = (0..4).map(|_| Arc::new(Mutex::new(0))).collect();
        let mut sampler = Sampler::new(
            StaticPolicy::ac(),
            all_providers(&calls),
            CollectingSink(Arc::new(Mutex::new(vec![]))),
            FakeClock::new(0),
        );

        let first = sampler.sample_once();
        assert!(first.cpu.is_some() && first.disks.is_some(), "首次采样应填满所有域");

        // 推进 100ms：没有任何 provider 到期。
        sampler.clock.advance(100);
        let second = sampler.sample_once();

        assert!(second.cpu.is_some(), "CPU 未到期，必须沿用上次值，不能变空");
        assert!(second.disks.is_some(), "磁盘 5 秒才采一次，中间必须沿用上次值");
        assert_eq!(second.captured_at_ms, 100, "时间戳应反映本次组装时刻");
    }

    #[test]
    fn 没有provider到期时不推送空快照() {
        let sink = CollectingSink(Arc::new(Mutex::new(vec![])));
        let received = sink.0.clone();
        let mut sampler = Sampler::new(
            StaticPolicy::ac(),
            all_providers(&(0..4).map(|_| Arc::new(Mutex::new(0))).collect::<Vec<_>>()),
            sink,
            FakeClock::new(0),
        );

        sampler.sample_once(); // 首次全部到期，推送一次
        sampler.sample_once(); // 同一时刻无到期，不推送

        assert_eq!(
            received.lock().unwrap().len(),
            1,
            "没有新数据时不应推送，否则前端每秒收到十次相同快照"
        );
    }

    #[test]
    fn 每秒推送一次完整快照() {
        let sink = CollectingSink(Arc::new(Mutex::new(vec![])));
        let received = sink.0.clone();
        let mut sampler = Sampler::new(
            StaticPolicy::ac(),
            all_providers(&(0..4).map(|_| Arc::new(Mutex::new(0))).collect::<Vec<_>>()),
            sink,
            FakeClock::new(0),
        );

        // 模拟 3 秒的主循环：每 100ms 一次。
        for _ in 0..30 {
            sampler.sample_once();
            sampler.clock.advance(100);
        }

        let snapshots = received.lock().unwrap();
        // 第 0、1、2、3 秒各一次，共约 4 次；关键是不能是 30 次。
        assert!(
            snapshots.len() <= 5,
            "3 秒内推送 {} 次，应约为 4 次；过多说明空转也在推送",
            snapshots.len()
        );
        assert!(
            snapshots.iter().all(|s| s.cpu.is_some() && s.disks.is_some()),
            "每次推送都必须是完整快照，不能有域缺失"
        );
    }
}
