//! CPU 采集：型号、核心数、总体与逐核利用率、频率全部来自 sysinfo。
//! 温度与功耗依赖 LHM 桥接，不在本 provider 范围。

use sysinfo::{CpuRefreshKind, RefreshKind, System};

use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{CpuSnapshot, MetricFragment, MetricKind};

pub struct CpuProvider {
    /// 构造失败时保留 None，让 collect 走降级路径而不是 panic。
    sys: Option<System>,
    /// sysinfo 的利用率是两次刷新的差值，首次读数没有基线，必须留空而不是伪造 0。
    baseline_ready: bool,
}

impl CpuProvider {
    pub fn new() -> Self {
        match System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
        ) {
            Ok(mut sys) => {
                // 构造时建立基线；之后 collect 只刷新利用率即可。
                sys.refresh_cpu_usage();
                Self {
                    sys: Some(sys),
                    baseline_ready: true,
                }
            }
            Err(_) => Self {
                sys: None,
                baseline_ready: false,
            },
        }
    }
}

impl Default for CpuProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricProvider for CpuProvider {
    fn kind(&self) -> MetricKind {
        MetricKind::Cpu
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        if !self.baseline_ready {
            return Err(ProviderError::ReadFailed("cpu_baseline"));
        }
        let sys = self.sys.as_mut().ok_or(ProviderError::NotAvailable)?;
        sys.refresh_cpu_usage();

        let cpus = sys.cpus();
        if cpus.is_empty() {
            return Err(ProviderError::NotAvailable);
        }

        let model = {
            let brand = cpus[0].brand().trim();
            if brand.is_empty() {
                None
            } else {
                Some(brand.to_string())
            }
        };
        let vendor = {
            let id = cpus[0].vendor_id().trim();
            if id.is_empty() {
                None
            } else {
                Some(id.to_string())
            }
        };
        let physical_cores = System::physical_core_count()
            .ok()
            .and_then(|n| u32::try_from(n).ok());
        let logical_cores = u32::try_from(cpus.len()).ok();

        let per_core: Vec<Option<f32>> = cpus
            .iter()
            .map(|c| {
                let usage = c.usage();
                if usage.is_finite() {
                    Some(usage)
                } else {
                    None
                }
            })
            .collect();

        // 频率取逐核最大值：超频/降频时单核峰值比算术平均更能代表当前性能状态。
        let frequency_mhz = cpus.iter().map(|c| c.frequency()).max().filter(|f| *f > 0);

        Ok(MetricFragment::Cpu(CpuSnapshot {
            model,
            vendor,
            physical_cores,
            logical_cores,
            utilization_percent: Some(sys.global_cpu_usage()),
            per_core_utilization_percent: Some(per_core),
            frequency_mhz,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 采集到型号与核心数且逐核数量与逻辑核一致() {
        let mut provider = CpuProvider::new();
        let fragment = provider.collect().expect("本机 CPU 应可采集");
        let MetricFragment::Cpu(snapshot) = fragment else {
            panic!("CPU provider 应返回 CPU 片段");
        };

        assert!(snapshot.model.is_some(), "CPU 型号应可读");
        assert!(snapshot.logical_cores.unwrap_or(0) > 0, "逻辑核心数应大于零");
        let core_count = snapshot.logical_cores.unwrap() as usize;
        assert_eq!(
            snapshot.per_core_utilization_percent.expect("逐核数据应存在").len(),
            core_count,
            "逐核利用率数量必须与逻辑核一致"
        );
        assert!(snapshot.frequency_mhz.is_some(), "主频应可读");
    }

    #[test]
    fn 未建立基线时返回失败而不是伪造利用率() {
        let mut provider = CpuProvider::new();
        provider.baseline_ready = false;
        let result = provider.collect();

        assert!(result.is_err(), "无基线时必须返回错误，不能给出虚假的 0% 利用率");
    }
}
