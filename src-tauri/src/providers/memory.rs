//! 内存采集：容量与交换分区来自 sysinfo。不把 ZFS ARC 计入已用。

use sysinfo::{MemoryRefreshKind, RefreshKind, System};

use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{MemorySnapshot, MetricFragment, MetricKind};

pub struct MemoryProvider {
    /// 构造失败时留空，让 collect 走降级路径。
    sys: Option<System>,
}

impl MemoryProvider {
    pub fn new() -> Self {
        match System::new_with_specifics(
            RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
        ) {
            Ok(sys) => Self { sys: Some(sys) },
            Err(_) => Self { sys: None },
        }
    }
}

impl Default for MemoryProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricProvider for MemoryProvider {
    fn kind(&self) -> MetricKind {
        MetricKind::Memory
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        let sys = self.sys.as_mut().ok_or(ProviderError::NotAvailable)?;
        sys.refresh_memory();

        let total = sys.total_memory();
        if total == 0 {
            return Err(ProviderError::NotAvailable);
        }

        let used = sys.used_memory();
        let available = sys.available_memory();
        let used_percent = (used as f64 / total as f64 * 100.0) as f32;

        Ok(MetricFragment::Memory(MemorySnapshot {
            total_bytes: total,
            used_bytes: Some(used),
            available_bytes: Some(available),
            used_percent: Some(used_percent),
            swap_total_bytes: Some(sys.total_swap()),
            swap_used_bytes: Some(sys.used_swap()),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 内存账目自洽且交换分区字段可读() {
        let mut provider = MemoryProvider::new();
        let fragment = provider.collect().expect("本机内存应可采集");
        let MetricFragment::Memory(s) = fragment else {
            panic!("内存 provider 应返回内存片段");
        };

        assert!(s.total_bytes > 0, "物理内存总量应大于零");
        let pct = s.used_percent.expect("使用率应可读");
        assert!((0.0..=100.0).contains(&pct), "使用率应在 0 到 100 之间");
        assert!(s.swap_total_bytes.is_some(), "交换分区总量字段应可读");
        assert!(s.swap_used_bytes.is_some(), "交换分区已用字段应可读");
        assert!(
            s.swap_used_bytes.unwrap() <= s.swap_total_bytes.unwrap(),
            "交换分区已用不应超过总量；字段对调会破坏这一语义"
        );
        let used = s.used_bytes.unwrap();
        let available = s.available_bytes.unwrap();
        assert!(
            used + available <= s.total_bytes,
            "已用加可用不应超过总量（允许 sysinfo 口径差异）"
        );
    }

    #[test]
    fn 系统对象缺失时返回错误而不是伪造零() {
        let mut provider = MemoryProvider::new();
        provider.sys = None;
        assert!(provider.collect().is_err(), "无系统信息时应返回错误");
    }
}
