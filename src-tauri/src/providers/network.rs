//! 网络采集：速率是两次累计值的差值，首次采样必须返回 None 而非 0。
//!
//! PRD §3.3：把"还没有差值"误报为"零流量"会让用户误判网络空闲。

use std::collections::HashMap;
use std::sync::Arc;

use sysinfo::Networks;

use crate::clock::Clock;
use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{MetricFragment, MetricKind, NetworkSnapshot};

/// 上次采样的累计收发字节与时刻。
type Baseline = (u64, u64, u64);

/// 可注入的最小数据源，让速率计算能在测试中确定性验证，不依赖真实网卡流量。
pub trait NetworkSource: Send {
    fn sample(&mut self) -> Vec<(String, u64, u64)>;
}

/// 基于 sysinfo 的真实数据源。
struct SysinfoSource {
    networks: Option<Networks>,
}

impl SysinfoSource {
    fn new() -> Self {
        match Networks::new_with_refreshed_list() {
            Ok(n) => Self { networks: Some(n) },
            Err(_) => Self { networks: None },
        }
    }
}

impl NetworkSource for SysinfoSource {
    fn sample(&mut self) -> Vec<(String, u64, u64)> {
        let Some(networks) = self.networks.as_mut() else {
            return vec![];
        };
        networks.refresh(true);
        networks
            .iter()
            .map(|(name, data)| {
                (
                    name.to_string_lossy().into_owned(),
                    data.total_received(),
                    data.total_transmitted(),
                )
            })
            .collect()
    }
}

pub struct NetworkProvider<C: Clock> {
    source: Box<dyn NetworkSource>,
    baselines: HashMap<String, Baseline>,
    clock: Arc<C>,
}

impl<C: Clock> NetworkProvider<C> {
    pub fn new(clock: Arc<C>) -> Self {
        Self {
            source: Box::new(SysinfoSource::new()),
            baselines: HashMap::new(),
            clock,
        }
    }

    /// 测试用：注入自定义数据源，避免依赖真实网卡。
    #[cfg(test)]
    fn with_source(clock: Arc<C>, source: Box<dyn NetworkSource>) -> Self {
        Self {
            source,
            baselines: HashMap::new(),
            clock,
        }
    }

    fn snapshot_of(
        baselines: &mut HashMap<String, Baseline>,
        name: String,
        rx_total: u64,
        tx_total: u64,
        now_ms: u64,
    ) -> NetworkSnapshot {
        let baseline = baselines.get(&name).copied();
        let (rx_rate, tx_rate) = match baseline {
            // 累计值倒退说明接口被重置，重建基线，不产生负速率。
            Some((prev_rx, prev_tx, prev_ms))
                if rx_total < prev_rx || tx_total < prev_tx || prev_ms >= now_ms =>
            {
                (None, None)
            }
            Some((prev_rx, prev_tx, prev_ms)) => {
                let elapsed_s = (now_ms - prev_ms) as f64 / 1000.0;
                (
                    Some(rx_total.saturating_sub(prev_rx) as f64 / elapsed_s),
                    Some(tx_total.saturating_sub(prev_tx) as f64 / elapsed_s),
                )
            }
            // 首次见到该接口：累计值可读，速率没有差值必须留空。
            None => (None, None),
        };

        baselines.insert(name.clone(), (rx_total, tx_total, now_ms));
        NetworkSnapshot {
            interface_name: name,
            rx_bytes_per_sec: rx_rate,
            tx_bytes_per_sec: tx_rate,
            rx_bytes_total: Some(rx_total),
            tx_bytes_total: Some(tx_total),
        }
    }
}

impl<C: Clock> MetricProvider for NetworkProvider<C> {
    fn kind(&self) -> MetricKind {
        MetricKind::Network
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        let now = self.clock.now_ms();
        let samples = self.source.sample();
        if samples.is_empty() {
            return Err(ProviderError::NotAvailable);
        }

        let baselines = &mut self.baselines;
        // 移除已消失接口的基线，避免接口重置后误用旧累计值。
        let live: Vec<String> = samples.iter().map(|(name, _, _)| name.clone()).collect();
        baselines.retain(|name, _| live.contains(name));

        let snapshots = samples
            .into_iter()
            .map(|(name, rx, tx)| Self::snapshot_of(baselines, name, rx, tx, now))
            .collect();
        Ok(MetricFragment::Networks(snapshots))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::FakeClock;
    use std::sync::Mutex;

    /// 按调用次数返回预设累计值，模拟流量增长与接口重置。
    struct ScriptedSource {
        script: Vec<Vec<(String, u64, u64)>>,
        index: usize,
        calls: Arc<Mutex<usize>>,
    }

    impl NetworkSource for ScriptedSource {
        fn sample(&mut self) -> Vec<(String, u64, u64)> {
            *self.calls.lock().unwrap() += 1;
            let result = self
                .script
                .get(self.index)
                .cloned()
                .unwrap_or_else(|| self.script.last().cloned().unwrap_or_default());
            self.index += 1;
            result
        }
    }

    #[test]
    fn 首次采样速率为空但累计值可读() {
        let clock = Arc::new(FakeClock::new(0));
        let source = Box::new(ScriptedSource {
            script: vec![vec![("eth0".into(), 1000, 2000)]],
            index: 0,
            calls: Arc::new(Mutex::new(0)),
        });
        let mut provider = NetworkProvider::with_source(clock, source);

        let fragment = provider.collect().expect("应采集到接口");
        let MetricFragment::Networks(snapshots) = fragment else {
            panic!("网络 provider 应返回网络片段");
        };

        let s = &snapshots[0];
        assert!(
            s.rx_bytes_per_sec.is_none() && s.tx_bytes_per_sec.is_none(),
            "首次采样没有差值，速率必须是 None 而不是 0"
        );
        assert_eq!(s.rx_bytes_total, Some(1000), "累计值应可读");
        assert_eq!(s.tx_bytes_total, Some(2000));
    }

    #[test]
    fn 第二次采样按时间差算出速率() {
        let clock = Arc::new(FakeClock::new(0));
        let source = Box::new(ScriptedSource {
            script: vec![
                vec![("eth0".into(), 1000, 2000)],
                vec![("eth0".into(), 3048, 4096)],
            ],
            index: 0,
            calls: Arc::new(Mutex::new(0)),
        });
        let mut provider = NetworkProvider::with_source(clock.clone(), source);

        provider.collect().expect("首次采集");
        clock.advance(1000);
        let fragment = provider.collect().expect("二次采集");
        let MetricFragment::Networks(snapshots) = fragment else {
            panic!("应为网络片段");
        };

        let s = &snapshots[0];
        let rx = s.rx_bytes_per_sec.expect("二次采样速率应可读");
        assert!((rx - 2048.0).abs() < 0.001, "2048 字节 / 1 秒应等于 2048.0 字节每秒");
    }

    #[test]
    fn 两秒间隔按实际时间计算速率而非固定一秒() {
        let clock = Arc::new(FakeClock::new(0));
        let source = Box::new(ScriptedSource {
            script: vec![
                vec![("eth0".into(), 1000, 2000)],
                vec![("eth0".into(), 5000, 6000)],
            ],
            index: 0,
            calls: Arc::new(Mutex::new(0)),
        });
        let mut provider = NetworkProvider::with_source(clock.clone(), source);

        provider.collect().expect("首次采集");
        clock.advance(2000);
        let fragment = provider.collect().expect("二次采集");
        let MetricFragment::Networks(snapshots) = fragment else {
            panic!("应为网络片段");
        };

        let rx = snapshots[0].rx_bytes_per_sec.expect("速率应可读");
        assert!(
            (rx - 2000.0).abs() < 0.001,
            "4000 字节 / 2 秒应等于 2000.0，固定除数 1 会错误算出 4000"
        );
    }

    #[test]
    fn 累计值倒退时速率回空不产生负数() {
        let clock = Arc::new(FakeClock::new(0));
        let source = Box::new(ScriptedSource {
            script: vec![
                vec![("eth0".into(), 1000, 2000)],
                vec![("eth0".into(), 500, 1000)],
            ],
            index: 0,
            calls: Arc::new(Mutex::new(0)),
        });
        let mut provider = NetworkProvider::with_source(clock.clone(), source);

        provider.collect().expect("首次采集");
        clock.advance(1000);
        let fragment = provider.collect().expect("二次采集");
        let MetricFragment::Networks(snapshots) = fragment else {
            panic!("应为网络片段");
        };

        assert!(
            snapshots[0].rx_bytes_per_sec.is_none(),
            "累计值倒退说明接口重置，速率应回空而非给出负数"
        );
    }
}
