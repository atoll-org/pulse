//! 磁盘采集：容量与吞吐来自 sysinfo，吞吐由累计字节自行差分计算。
//!
//! sysinfo 0.40.4 不暴露读写操作次数，IOPS 恒为 None —— 不伪造 0，也不猜字段名。

use std::collections::HashMap;
use std::sync::Arc;

use sysinfo::{Disk, DiskRefreshKind, Disks};

use crate::clock::Clock;
use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{DiskSnapshot, MetricFragment, MetricKind};

/// 上次采样时刻与累计读写字节，用于算区间吞吐。
type Baseline = (u64, u64, u64);

pub struct DiskProvider<C: Clock> {
    disks: Option<Disks>,
    baselines: HashMap<String, Baseline>,
    clock: Arc<C>,
}

impl<C: Clock> DiskProvider<C> {
    pub fn new(clock: Arc<C>) -> Self {
        let disks = match Disks::new_with_refreshed_list_specifics(DiskRefreshKind::nothing()) {
            Ok(d) => Some(d),
            Err(_) => None,
        };
        Self {
            disks,
            baselines: HashMap::new(),
            clock,
        }
    }

    fn snapshot_of(baselines: &mut HashMap<String, Baseline>, disk: &Disk, now_ms: u64) -> DiskSnapshot {
        let name = disk.name().to_string_lossy().into_owned();
        let mount_point = disk.mount_point().to_string_lossy().into_owned();
        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);
        let used_percent = if total > 0 {
            Some((used as f64 / total as f64 * 100.0) as f32)
        } else {
            None
        };

        let usage = disk.usage();
        let key = format!("{name}|{mount_point}");
        let (rate_read, rate_write) = match baselines.get(&key) {
            Some((prev_read, prev_write, prev_ms)) if *prev_ms < now_ms => {
                let elapsed_s = (now_ms - *prev_ms) as f64 / 1000.0;
                let d_read = usage.total_read_bytes.saturating_sub(*prev_read) as f64;
                let d_write = usage.total_written_bytes.saturating_sub(*prev_write) as f64;
                (Some(d_read / elapsed_s), Some(d_write / elapsed_s))
            }
            _ => (None, None),
        };
        baselines.insert(
            key,
            (usage.total_read_bytes, usage.total_written_bytes, now_ms),
        );

        DiskSnapshot {
            name,
            mount_point,
            total_bytes: Some(total),
            used_bytes: Some(used),
            used_percent,
            read_bytes_per_sec: rate_read,
            write_bytes_per_sec: rate_write,
            // sysinfo 0.40.4 的 DiskUsage 只有累计读写字节，没有操作次数。
            read_iops: None,
            write_iops: None,
        }
    }
}

impl<C: Clock> MetricProvider for DiskProvider<C> {
    fn kind(&self) -> MetricKind {
        MetricKind::Disk
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        let now = self.clock.now_ms();
        let disks = self.disks.as_mut().ok_or(ProviderError::NotAvailable)?;
        disks.refresh(true);

        if disks.is_empty() {
            return Err(ProviderError::NotAvailable);
        }

        let baselines = &mut self.baselines;
        let snapshots = disks
            .iter()
            .map(|disk| Self::snapshot_of(baselines, disk, now))
            .collect::<Vec<_>>();
        Ok(MetricFragment::Disks(snapshots))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::FakeClock;

    #[test]
    fn 枚举到磁盘且容量字段自洽() {
        let clock = Arc::new(FakeClock::new(0));
        let mut provider = DiskProvider::new(clock);
        let fragment = provider.collect().expect("本机应至少有一块磁盘");
        let MetricFragment::Disks(snapshots) = fragment else {
            panic!("磁盘 provider 应返回磁盘片段");
        };

        assert!(!snapshots.is_empty(), "至少枚举出一块磁盘");
        let first = &snapshots[0];
        assert!(first.total_bytes.unwrap_or(0) > 0, "磁盘总容量应大于零");
        let pct = first.used_percent.unwrap_or(0.0);
        assert!((0.0..=100.0).contains(&pct), "使用率应在 0 到 100 之间");
    }

    #[test]
    fn 首次采样吞吐为空推进一秒后可读() {
        let clock = Arc::new(FakeClock::new(0));
        let mut provider = DiskProvider::new(clock.clone());
        let first = provider.collect().expect("磁盘应可采集");
        let MetricFragment::Disks(first_disks) = first else {
            panic!("应为磁盘片段");
        };
        assert!(
            first_disks[0].read_bytes_per_sec.is_none(),
            "首次采样没有基线，吞吐必须为 None 而非 0"
        );

        clock.advance(1000);
        let second = provider.collect().expect("磁盘应可采集");
        let MetricFragment::Disks(second_disks) = second else {
            panic!("应为磁盘片段");
        };
        assert!(
            second_disks[0].read_bytes_per_sec.is_some(),
            "有基线且时间推进后吞吐应可读"
        );
    }

    #[test]
    fn iops_字段恒为空不伪造零() {
        let clock = Arc::new(FakeClock::new(0));
        let mut provider = DiskProvider::new(clock);
        let fragment = provider.collect().expect("磁盘应可采集");
        let MetricFragment::Disks(snapshots) = fragment else {
            panic!("应为磁盘片段");
        };

        for disk in snapshots {
            assert!(disk.read_iops.is_none(), "sysinfo 不提供读 IOPS，必须留空");
            assert!(disk.write_iops.is_none(), "sysinfo 不提供写 IOPS，必须留空");
        }
    }
}
