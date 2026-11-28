//! LHM 传感器桥接：命名管道客户端。
//!
//! 桥接服务（lhm-service）在后台运行 LibreHardwareMonitor，通过命名管道
//! 暴露硬件传感器。本客户端只读不写，服务未安装/未运行时返回 Err，
//! 由采样循环降级处理，不影响其他指标（PRD §3.4）。

use std::fs::OpenOptions;
use std::io::{BufRead, BufReader};

use crate::provider::{MetricProvider, ProviderError};
use crate::snapshot::{MetricFragment, MetricKind, SensorSnapshot};

/// 桥接服务使用的管道名。与实际 lhm-service 实现约定，改动需同步。
pub const LHM_PIPE: &str = r"\\.\pipe\pulse-lhm";

#[derive(serde::Deserialize)]
struct WireSensor {
    id: String,
    value: Option<f32>,
    unit: String,
}

pub struct LhmProvider {
    pipe_path: String,
}

impl Default for LhmProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl LhmProvider {
    pub fn new() -> Self {
        Self {
            pipe_path: LHM_PIPE.to_string(),
        }
    }

    /// 测试用：注入自定义管道路径。
    #[cfg(test)]
    fn with_pipe(path: String) -> Self {
        Self { pipe_path: path }
    }

    fn read_sensors(&self) -> Result<Vec<SensorSnapshot>, ProviderError> {
        // 只读打开，不请求写权限；服务未安装时 open 失败，走降级。
        let file = OpenOptions::new()
            .read(true)
            .open(&self.pipe_path)
            .map_err(|_| ProviderError::NotAvailable)?;

        let mut sensors = Vec::new();
        for line in BufReader::new(file).lines() {
            let line = line.map_err(|_| ProviderError::ReadFailed("lhm_read"))?;
            if line.trim().is_empty() {
                continue;
            }
            let wire: WireSensor =
                serde_json::from_str(&line).map_err(|_| ProviderError::ReadFailed("lhm_json"))?;
            sensors.push(SensorSnapshot {
                id: wire.id,
                value: wire.value,
                unit: wire.unit,
            });
        }
        Ok(sensors)
    }
}

impl MetricProvider for LhmProvider {
    fn kind(&self) -> MetricKind {
        MetricKind::Sensors
    }

    fn collect(&mut self) -> Result<MetricFragment, ProviderError> {
        let sensors = self.read_sensors()?;
        // 桥接已连接但无传感器，仍返回空列表（Some(vec![])），与"桥接不可用"区分。
        Ok(MetricFragment::Sensors(sensors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 管道不存在时返回不可用而不是panic() {
        let mut provider = LhmProvider::with_pipe(r"\\.\pipe\pulse-lhm-does-not-exist".into());
        let result = provider.collect();
        assert!(result.is_err(), "桥接缺失时应返回错误，走采样降级路径");
    }
}
