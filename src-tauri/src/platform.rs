//! Windows 平台相关能力：电源状态检测与 Win32 窗口样式。
//!
//! 所有 OS 相关调用集中于此，采集层其余部分保持平台无关（PRD §6.1）。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use wmi::{COMLibrary, WMIConnection};

use crate::sampler::{SamplingPolicy, StaticPolicy};
use crate::snapshot::MetricKind;

#[derive(Deserialize, Debug)]
#[serde(rename = "Win32_Battery")]
struct Battery {
    #[serde(rename = "BatteryStatus")]
    status: Option<u16>,
}

/// 查询是否正在使用电池。BatteryStatus = 2 表示交流供电。
fn query_on_battery() -> bool {
    std::thread::spawn(|| -> Result<bool, ()> {
        let com = COMLibrary::new().map_err(|_| ())?;
        let wmi = WMIConnection::new(com).map_err(|_| ())?;
        let batteries: Vec<Battery> = wmi.query().map_err(|_| ())?;
        // 没有电池（台式机）或状态为 2（插电）都视为非电池供电。
        Ok(batteries
            .iter()
            .any(|b| b.status.map(|s| s != 2).unwrap_or(false)))
    })
    .join()
    .unwrap_or(Ok(false)) // 线程 panic 时保守按插电处理
    .unwrap_or(false)
}

/// 根据电源状态自动切换采样频率的策略。
///
/// 持有一个共享的电池状态标志，后台线程每 30 秒刷新；interval() 只读原子值，
/// 不阻塞采样循环。
pub struct BatteryAwarePolicy {
    on_battery: Arc<AtomicBool>,
    ac: StaticPolicy,
    battery: StaticPolicy,
}

impl Default for BatteryAwarePolicy {
    fn default() -> Self {
        Self::new()
    }
}

impl BatteryAwarePolicy {
    pub fn new() -> Self {
        let on_battery = Arc::new(AtomicBool::new(query_on_battery()));
        let flag = on_battery.clone();
        std::thread::Builder::new()
            .name("pulse-power".into())
            .spawn(move || loop {
                std::thread::sleep(Duration::from_secs(30));
                flag.store(query_on_battery(), Ordering::Relaxed);
            })
            .ok();
        Self {
            on_battery,
            ac: StaticPolicy::ac(),
            battery: StaticPolicy::battery(),
        }
    }

    /// 测试用：直接注入电源状态，避免依赖真实 WMI。
    #[cfg(test)]
    fn with_state(on_battery: bool) -> Self {
        Self {
            on_battery: Arc::new(AtomicBool::new(on_battery)),
            ac: StaticPolicy::ac(),
            battery: StaticPolicy::battery(),
        }
    }
}

impl SamplingPolicy for BatteryAwarePolicy {
    fn interval(&self, kind: MetricKind) -> Duration {
        let policy = if self.on_battery.load(Ordering::Relaxed) {
            &self.battery
        } else {
            &self.ac
        };
        policy.interval(kind)
    }

    fn tick(&self) -> Duration {
        Duration::from_millis(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 电池与插电状态返回不同采样间隔() {
        let ac = BatteryAwarePolicy::with_state(false);
        let battery = BatteryAwarePolicy::with_state(true);

        assert_eq!(ac.interval(MetricKind::Cpu), Duration::from_secs(1));
        assert_eq!(battery.interval(MetricKind::Cpu), Duration::from_secs(2));
        assert_eq!(battery.interval(MetricKind::Disk), Duration::from_secs(10));
    }

    #[test]
    fn 网络在两种电源状态下都保持一秒() {
        assert_eq!(
            BatteryAwarePolicy::with_state(true).interval(MetricKind::Network),
            Duration::from_secs(1)
        );
    }
}
