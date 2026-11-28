//! Intel GPU 采集：Windows WMI 基础集。
//!
//! Intel 在 Windows 上的深度传感器暴露程度低于 N/A 厂商，热点温度/风扇/功耗
//! 取决于驱动与硬件世代。这里只取稳定可读的基础字段，其余如实留空（PRD §3.2）。
//!
//! COM 是线程亲和的，WMIConnection 不能跨线程存活；provider 只存标识，
//! 每次 collect 在独立线程内完成 COM 初始化与查询，结果回传。

use serde::Deserialize;
use wmi::{COMLibrary, WMIConnection};

use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{GpuCapabilities, GpuSnapshot, GpuVendor, MetricFragment, MetricKind};

#[derive(Deserialize, Debug)]
#[serde(rename = "Win32_VideoController")]
struct VideoController {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "AdapterRAM")]
    adapter_ram: Option<u32>,
}

/// 单块 Intel GPU 的 provider。
pub struct IntelProvider {
    index: u32,
    id: String,
    name: String,
}

impl IntelProvider {
    /// 枚举 Intel 核显。WMI 查询失败时返回空 Vec，不阻塞其他 provider。
    pub fn enumerate() -> Vec<Self> {
        let controllers = query_controllers().unwrap_or_default();
        controllers
            .into_iter()
            .enumerate()
            .filter(|(_, c)| {
                c.name
                    .as_deref()
                    .map(|n| n.to_lowercase().contains("intel"))
                    .unwrap_or(false)
            })
            .map(|(index, c)| Self {
                index: index as u32,
                id: format!("intel-{index}"),
                name: c.name.unwrap_or_else(|| "Intel GPU".into()),
            })
            .collect()
    }
}

fn query_controllers() -> Result<Vec<VideoController>, ProviderError> {
    // COM 必须在同一个线程内初始化与释放，用 scoped thread 把结果搬回。
    std::thread::spawn(|| -> Result<Vec<VideoController>, String> {
        let com = COMLibrary::new().map_err(|e| e.to_string())?;
        let wmi = WMIConnection::new(com).map_err(|e| e.to_string())?;
        wmi.query::<VideoController>().map_err(|e| e.to_string())
    })
    .join()
    .map_err(|_| ProviderError::ReadFailed("intel_wmi_thread"))?
    .map_err(|_| ProviderError::ReadFailed("intel_wmi"))
}

impl MetricProvider for IntelProvider {
    fn kind(&self) -> MetricKind {
        MetricKind::Gpu
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        let controllers = query_controllers()?;
        let controller = controllers.get(self.index as usize).ok_or(ProviderError::NotAvailable)?;

        let caps = GpuCapabilities {
            vram: controller.adapter_ram.is_some(),
            ..GpuCapabilities::none()
        };
        let mut gpu = GpuSnapshot::new(self.id.clone(), self.name.clone(), GpuVendor::Intel, caps);

        // WMI 的稳定基础集：显存容量。利用率/温度在多数 Intel 驱动上不通过
        // Win32_VideoController 暴露，保持 None，不在 v0.1 承诺。
        if let Some(ram) = controller.adapter_ram {
            gpu.memory_total_bytes = Some(ram as u64);
        }

        Ok(MetricFragment::Gpu(gpu))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wmi不可用时枚举报空而不是panic() {
        let providers = IntelProvider::enumerate();
        for p in providers {
            assert!(p.id.starts_with("intel-"));
        }
    }
}
