//! 采集层与消费层之间的唯一数据契约。
//!
//! 所有动态字段使用 `Option<T>`：`None` 表示"当前不可读取"，与 0 有本质区别。
//! 消费方必须把 `None` 显示为"不可用"，不得填充默认值。

use serde::{Deserialize, Serialize};

/// 数据 schema 版本。新增可选字段不升主版本；删除字段、改字段语义或枚举值含义升主版本。
pub const SCHEMA_VERSION: &str = "1.0.0";

/// 一次采集的硬件快照。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HardwareSnapshot {
    pub schema_version: String,
    /// UNIX  epoch 毫秒，采样组装时刻。
    pub captured_at_ms: u64,
    pub cpu: Option<CpuSnapshot>,
    pub memory: Option<MemorySnapshot>,
    /// `None` = 枚举失败；`Some(vec![])` = 枚举成功但没有磁盘。
    pub disks: Option<Vec<DiskSnapshot>>,
    /// `None` = 枚举失败；`Some(vec![])` = 枚举成功但没有网卡。
    pub networks: Option<Vec<NetworkSnapshot>>,
}

impl HardwareSnapshot {
    /// 构造一份所有动态字段均为 `None` 的空快照。
    pub fn new(captured_at_ms: u64) -> Self {
        Self {
            schema_version: SCHEMA_VERSION.to_string(),
            captured_at_ms,
            cpu: None,
            memory: None,
            disks: None,
            networks: None,
        }
    }

    /// 将某个指标域合并进快照，不触碰其他域。
    pub fn merge(&mut self, fragment: MetricFragment) {
        match fragment {
            MetricFragment::Cpu(v) => self.cpu = Some(v),
            MetricFragment::Memory(v) => self.memory = Some(v),
            MetricFragment::Disks(v) => self.disks = Some(v),
            MetricFragment::Networks(v) => self.networks = Some(v),
        }
    }
}

/// CPU 指标。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CpuSnapshot {
    pub model: Option<String>,
    pub vendor: Option<String>,
    pub physical_cores: Option<u32>,
    pub logical_cores: Option<u32>,
    pub utilization_percent: Option<f32>,
    /// 逐核利用率，与逻辑核心一一对应；单个核心读不到时为 `None`。
    pub per_core_utilization_percent: Option<Vec<Option<f32>>>,
    pub frequency_mhz: Option<u64>,
}

/// 内存指标。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub total_bytes: u64,
    pub used_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub used_percent: Option<f32>,
    pub swap_total_bytes: Option<u64>,
    pub swap_used_bytes: Option<u64>,
}

/// 单块磁盘指标。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiskSnapshot {
    pub name: String,
    pub mount_point: String,
    pub total_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
    pub used_percent: Option<f32>,
    pub read_bytes_per_sec: Option<f64>,
    pub write_bytes_per_sec: Option<f64>,
    /// sysinfo 不暴露读写操作次数，恒为 `None`；不伪造 0。
    pub read_iops: Option<f64>,
    pub write_iops: Option<f64>,
}

/// 单个网络接口指标。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub interface_name: String,
    pub rx_bytes_per_sec: Option<f64>,
    pub tx_bytes_per_sec: Option<f64>,
    pub rx_bytes_total: Option<u64>,
    pub tx_bytes_total: Option<u64>,
}

/// 指标域标识，用于调度频率与失败记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MetricKind {
    Cpu,
    Memory,
    Disk,
    Network,
}

/// provider 采集成功后返回的一个指标域。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MetricFragment {
    Cpu(CpuSnapshot),
    Memory(MemorySnapshot),
    Disks(Vec<DiskSnapshot>),
    Networks(Vec<NetworkSnapshot>),
}

impl MetricFragment {
    /// 该片段所属的指标域。
    pub fn kind(&self) -> MetricKind {
        match self {
            Self::Cpu(_) => MetricKind::Cpu,
            Self::Memory(_) => MetricKind::Memory,
            Self::Disks(_) => MetricKind::Disk,
            Self::Networks(_) => MetricKind::Network,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_memory() -> MemorySnapshot {
        MemorySnapshot {
            total_bytes: 0,
            used_bytes: None,
            available_bytes: None,
            used_percent: None,
            swap_total_bytes: None,
            swap_used_bytes: None,
        }
    }

    #[test]
    fn new_snapshot_带正确版本且所有动态字段为无() {
        let s = HardwareSnapshot::new(1234);
        assert_eq!(s.schema_version, "1.0.0");
        assert_eq!(s.captured_at_ms, 1234);
        assert!(s.cpu.is_none(), "新快照的 CPU 域应为空，不可填充默认值");
        assert!(s.memory.is_none());
        assert!(s.disks.is_none());
        assert!(s.networks.is_none());
    }

    #[test]
    fn 空快照序列化后动态字段为_json_空值而非零() {
        let value = serde_json::to_value(HardwareSnapshot::new(0)).unwrap();
        assert_eq!(value["schema_version"], "1.0.0");
        for field in ["cpu", "memory", "disks", "networks"] {
            assert!(
                value[field].is_null(),
                "{field} 应序列化为 null，不能用 0 冒充不可读取"
            );
        }
    }

    #[test]
    fn 合并一个域只覆盖该域不影响其他域() {
        let mut s = HardwareSnapshot::new(0);
        s.merge(MetricFragment::Memory(empty_memory()));

        assert!(s.memory.is_some(), "合并后内存域应有值");
        assert!(s.cpu.is_none(), "合并内存不应影响 CPU 域");
        assert!(s.disks.is_none());
        assert!(s.networks.is_none());
    }

    #[test]
    fn 指标片段能报告自己所属的域() {
        assert_eq!(MetricFragment::Memory(empty_memory()).kind(), MetricKind::Memory);
        assert_eq!(
            MetricFragment::Disks(vec![]).kind(),
            MetricKind::Disk,
            "空列表仍是成功枚举，域应为磁盘"
        );
    }
}
