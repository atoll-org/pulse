//! NVIDIA GPU 采集：NVML 运行时动态加载系统 nvml.dll，不要求编译机装 CUDA。

use std::sync::Arc;

use nvml_wrapper::enum_wrappers::device::{Clock, TemperatureSensor};
use nvml_wrapper::Nvml;

use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{GpuCapabilities, GpuSnapshot, GpuVendor, MetricFragment, MetricKind};

/// 单块 NVIDIA GPU 的 provider。构造时按索引绑定设备。
pub struct NvidiaProvider {
    /// Nvml 是线程安全的句柄，多块 GPU 共享同一个实例。
    nvml: Arc<Nvml>,
    index: u32,
    id: String,
    name: String,
}

impl NvidiaProvider {
    /// 枚举所有 NVIDIA GPU，每块生成一个独立 provider。
    /// 无驱动 / 无设备时返回空 Vec，不阻塞其他 provider。
    pub fn enumerate() -> Vec<Self> {
        let Ok(nvml) = Nvml::init() else {
            return vec![];
        };
        let nvml = Arc::new(nvml);
        let Ok(count) = nvml.device_count() else {
            return vec![];
        };
        let mut result = Vec::new();
        for index in 0..count {
            let Ok(device) = nvml.device_by_index(index) else {
                continue;
            };
            let name = device.name().unwrap_or_else(|_| format!("NVIDIA GPU {index}"));
            result.push(Self {
                nvml: nvml.clone(),
                index,
                id: format!("nvidia-{index}"),
                name,
            });
        }
        result
    }

}

impl MetricProvider for NvidiaProvider {
    fn kind(&self) -> MetricKind {
        MetricKind::Gpu
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        let device = self
            .nvml
            .device_by_index(self.index)
            .map_err(|_| ProviderError::NotAvailable)?;

        // NVML 的能力探测通过逐个读取实现：读失败就把该字段留空，不填 0。
        let mut caps = GpuCapabilities::none();
        let mut gpu = GpuSnapshot::new(
            self.id.clone(),
            self.name.clone(),
            GpuVendor::Nvidia,
            GpuCapabilities::none(),
        );

        if let Ok(util) = device.utilization_rates() {
            caps.utilization = true;
            gpu.utilization_percent = Some(util.gpu as f32);
            gpu.memory_utilization_percent = Some(util.memory as f32);
        }
        if let Ok(temp) = device.temperature(TemperatureSensor::Gpu) {
            caps.temperature = true;
            gpu.temperature_celsius = Some(temp as f32);
        }
        if let Ok(mem) = device.memory_info() {
            caps.vram = true;
            gpu.memory_used_bytes = Some(mem.used);
            gpu.memory_total_bytes = Some(mem.total);
        }
        if let Ok(power_mw) = device.power_usage() {
            caps.power = true;
            gpu.power_watts = Some(power_mw as f32 / 1000.0);
        }
        if let Ok(clock) = device.clock(Clock::Graphics, nvml_wrapper::enum_wrappers::device::ClockId::Current) {
            caps.core_frequency = true;
            gpu.core_frequency_mhz = Some(clock as u64);
        }
        if let Ok(clock) = device.clock(Clock::Memory, nvml_wrapper::enum_wrappers::device::ClockId::Current) {
            caps.memory_frequency = true;
            gpu.memory_frequency_mhz = Some(clock as u64);
        }
        if let Ok(rpm) = device.fan_speed_rpm(0) {
            caps.fan_speed = true;
            gpu.fan_speed_rpm = Some(rpm);
        }

        gpu.capabilities = caps;
        Ok(MetricFragment::Gpu(gpu))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 无驱动环境下枚举报空而不是panic() {
        // 本机没有 NVIDIA 驱动时 Nvml::init 返回 Err，enumerate 必须优雅返回空。
        // 有驱动时本测试仍成立（只断言不 panic）。
        let providers = NvidiaProvider::enumerate();
        // 枚举结果数量应等于实际设备数，不做硬断言。
        for p in providers {
            assert!(p.id.starts_with("nvidia-"), "GPU id 应使用英文稳定标识");
        }
    }
}
