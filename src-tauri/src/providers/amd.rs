//! AMD GPU 采集：ADLX SDK v1.5 安全封装，逐指标能力探测。
//!
//! 旧驱动上 ADLX 1.5 新增接口返回 NOT_SUPPORTED，这里如实把字段留空，不伪造。

use std::sync::Arc;

use adlx_lite::{AdlxHelper, Gpu, GpuMetrics, GpuMetricsSupport};

use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{GpuCapabilities, GpuSnapshot, GpuVendor, MetricFragment, MetricKind};

/// 单块 AMD GPU 的 provider。
pub struct AmdProvider {
    /// Helper 必须在 Gpu 存活期间保持；多块 GPU 共享同一实例。
    helper: Arc<AdlxHelper>,
    gpu: Gpu,
    id: String,
    name: String,
}

impl AmdProvider {
    /// 枚举所有 AMD GPU。无 ADLX 驱动 / 无 AMD 设备时返回空 Vec。
    pub fn enumerate() -> Vec<Self> {
        let Ok(helper) = AdlxHelper::new() else {
            return vec![];
        };
        let Ok(gpus) = helper.system().gpus() else {
            return vec![];
        };
        let helper = Arc::new(helper);
        let mut result = Vec::new();
        for (index, gpu) in gpus.iter().enumerate() {
            let name = match gpu.name() {
                Ok(n) => n.to_string(),
                Err(_) => continue,
            };
            result.push(Self {
                helper: helper.clone(),
                gpu,
                id: format!("amd-{index}"),
                name,
            });
        }
        result
    }
}

impl MetricProvider for AmdProvider {
    fn kind(&self) -> MetricKind {
        MetricKind::Gpu
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        let monitoring = self
            .helper
            .system()
            .performance_monitoring_services()
            .map_err(|_| ProviderError::NotAvailable)?;
        let support: GpuMetricsSupport = monitoring
            .supported_gpu_metrics(&self.gpu)
            .map_err(|_| ProviderError::NotAvailable)?;
        let metrics: GpuMetrics = monitoring
            .current_gpu_metrics(&self.gpu)
            .map_err(|_| ProviderError::NotAvailable)?;

        // 能力标记来自逐指标探测（PRD §3.2 硬要求），不是"假设全部可用"。
        let caps = GpuCapabilities {
            utilization: support.is_supported_gpu_usage().unwrap_or(false),
            temperature: support.is_supported_gpu_temperature().unwrap_or(false),
            hotspot_temperature: support.is_supported_gpu_hotspot_temperature().unwrap_or(false),
            intake_temperature: support.is_supported_gpu_intake_temperature().unwrap_or(false),
            core_frequency: support.is_supported_gpu_clock_speed().unwrap_or(false),
            memory_frequency: support.is_supported_gpu_vram_clock_speed().unwrap_or(false),
            power: support.is_supported_gpu_power().unwrap_or(false),
            board_power: support.is_supported_gpu_total_board_power().unwrap_or(false),
            voltage: support.is_supported_gpu_voltage().unwrap_or(false),
            fan_speed: support.is_supported_gpu_fan_speed().unwrap_or(false),
            vram: support.is_supported_gpu_vram().unwrap_or(false),
            encoder: false,
            decoder: false,
        };

        let mut gpu = GpuSnapshot::new(self.id.clone(), self.name.clone(), GpuVendor::Amd, caps);

        // 只有能力探测为真时才尝试读取；读失败自然留空，不填 0。
        if caps.utilization {
            gpu.utilization_percent = metrics.usage().ok().map(|v| v as f32);
        }
        if caps.temperature {
            gpu.temperature_celsius = metrics.temperature().ok().map(|v| v as f32);
        }
        if caps.hotspot_temperature {
            gpu.hotspot_temperature_celsius = metrics.hotspot_temperature().ok().map(|v| v as f32);
        }
        if caps.intake_temperature {
            gpu.intake_temperature_celsius = metrics.intake_temperature().ok().map(|v| v as f32);
        }
        if caps.core_frequency {
            gpu.core_frequency_mhz = metrics.clock_speed().ok().map(|v| v.max(0) as u64);
        }
        if caps.memory_frequency {
            gpu.memory_frequency_mhz = metrics.vram_clock_speed().ok().map(|v| v.max(0) as u64);
        }
        if caps.power {
            gpu.power_watts = metrics.power().ok().map(|v| v as f32);
        }
        if caps.board_power {
            gpu.board_power_watts = metrics.total_board_power().ok().map(|v| v as f32);
        }
        if caps.voltage {
            // ADLX 电压单位是毫伏，转换为伏特。
            gpu.voltage_volts = metrics.voltage().ok().map(|v| v as f32 / 1000.0);
        }
        if caps.fan_speed {
            gpu.fan_speed_rpm = metrics.fan_speed().ok().map(|v| v.max(0) as u32);
        }
        if caps.vram {
            gpu.memory_used_bytes = metrics.vram().ok().map(|v| v.max(0) as u64);
        }

        Ok(MetricFragment::Gpu(gpu))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 无adlx环境下枚举报空而不是panic() {
        let providers = AmdProvider::enumerate();
        for p in providers {
            assert!(p.id.starts_with("amd-"), "GPU id 应使用英文稳定标识");
        }
    }
}
