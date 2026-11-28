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
    /// UNIX epoch 毫秒，采样组装时刻。
    pub captured_at_ms: u64,
    pub cpu: Option<CpuSnapshot>,
    pub memory: Option<MemorySnapshot>,
    /// `None` = 枚举失败；`Some(vec![])` = 枚举成功但没有磁盘。
    pub disks: Option<Vec<DiskSnapshot>>,
    /// `None` = 枚举失败；`Some(vec![])` = 枚举成功但没有网卡。
    pub networks: Option<Vec<NetworkSnapshot>>,
    /// 每块 GPU 一个元素；`None` = 枚举未执行。
    pub gpus: Option<Vec<GpuSnapshot>>,
    /// LHM 桥接提供的传感器温度/功耗；`None` = 桥接不可用。
    pub sensors: Option<Vec<SensorSnapshot>>,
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
            gpus: None,
            sensors: None,
        }
    }

    /// 将某个指标域合并进快照，不触碰其他域。
    pub fn merge(&mut self, fragment: MetricFragment) {
        match fragment {
            MetricFragment::Cpu(v) => self.cpu = Some(v),
            MetricFragment::Memory(v) => self.memory = Some(v),
            MetricFragment::Disks(v) => self.disks = Some(v),
            MetricFragment::Networks(v) => self.networks = Some(v),
            // 每块 GPU 各是一个 provider 实例，采用追加而非覆盖。
            MetricFragment::Gpu(v) => self.gpus.get_or_insert_with(Vec::new).push(v),
            MetricFragment::Sensors(v) => self.sensors = Some(v),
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

/// GPU 厂商，英文标识符，不随 UI 语言变化。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
}

/// GPU 能力标记：由 provider 在读取前探测驱动是否支持，UI 据此显示字段或"不可用"。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuCapabilities {
    pub utilization: bool,
    pub temperature: bool,
    pub hotspot_temperature: bool,
    pub intake_temperature: bool,
    pub core_frequency: bool,
    pub memory_frequency: bool,
    pub power: bool,
    pub board_power: bool,
    pub voltage: bool,
    pub fan_speed: bool,
    pub vram: bool,
    pub encoder: bool,
    pub decoder: bool,
}

impl GpuCapabilities {
    /// 全部能力均不支持时用于"硬件存在但驱动不暴露深度指标"的场景。
    pub fn none() -> Self {
        Self {
            utilization: false,
            temperature: false,
            hotspot_temperature: false,
            intake_temperature: false,
            core_frequency: false,
            memory_frequency: false,
            power: false,
            board_power: false,
            voltage: false,
            fan_speed: false,
            vram: false,
            encoder: false,
            decoder: false,
        }
    }
}

/// 单块 GPU 的指标。所有动态字段是 `Option`，不可用就是 `None`，不填 0。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GpuSnapshot {
    pub id: String,
    pub name: String,
    pub vendor: GpuVendor,
    pub capabilities: GpuCapabilities,
    pub utilization_percent: Option<f32>,
    /// 边缘温度。
    pub temperature_celsius: Option<f32>,
    /// 热点温度，仅 AMD 等支持时可读。
    pub hotspot_temperature_celsius: Option<f32>,
    pub intake_temperature_celsius: Option<f32>,
    pub core_frequency_mhz: Option<u64>,
    pub memory_frequency_mhz: Option<u64>,
    pub power_watts: Option<f32>,
    pub board_power_watts: Option<f32>,
    pub voltage_volts: Option<f32>,
    pub fan_speed_rpm: Option<u32>,
    pub memory_used_bytes: Option<u64>,
    pub memory_total_bytes: Option<u64>,
    pub memory_utilization_percent: Option<f32>,
    pub encoder_utilization_percent: Option<f32>,
    pub decoder_utilization_percent: Option<f32>,
}

impl GpuSnapshot {
    /// 构造一块只有标识信息的 GPU，所有读数留空。
    pub fn new(id: String, name: String, vendor: GpuVendor, capabilities: GpuCapabilities) -> Self {
        Self {
            id,
            name,
            vendor,
            capabilities,
            utilization_percent: None,
            temperature_celsius: None,
            hotspot_temperature_celsius: None,
            intake_temperature_celsius: None,
            core_frequency_mhz: None,
            memory_frequency_mhz: None,
            power_watts: None,
            board_power_watts: None,
            voltage_volts: None,
            fan_speed_rpm: None,
            memory_used_bytes: None,
            memory_total_bytes: None,
            memory_utilization_percent: None,
            encoder_utilization_percent: None,
            decoder_utilization_percent: None,
        }
    }
}

/// LHM 桥接提供的单个传感器读数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorSnapshot {
    /// 稳定英文标识，例如 `cpu_package_temperature`。
    pub id: String,
    pub value: Option<f32>,
    pub unit: String,
}

/// 指标域标识，用于调度频率与失败记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MetricKind {
    Cpu,
    Memory,
    Disk,
    Network,
    Gpu,
    /// LHM 桥接传感器，采集频率 3-5 秒。
    Sensors,
}

/// provider 采集成功后返回的一个指标域。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MetricFragment {
    Cpu(CpuSnapshot),
    Memory(MemorySnapshot),
    Disks(Vec<DiskSnapshot>),
    Networks(Vec<NetworkSnapshot>),
    /// 单块 GPU；多卡时由 sampler 逐块追加。
    Gpu(GpuSnapshot),
    Sensors(Vec<SensorSnapshot>),
}

impl MetricFragment {
    /// 该片段所属的指标域。
    pub fn kind(&self) -> MetricKind {
        match self {
            Self::Cpu(_) => MetricKind::Cpu,
            Self::Memory(_) => MetricKind::Memory,
            Self::Disks(_) => MetricKind::Disk,
            Self::Networks(_) => MetricKind::Network,
            Self::Gpu(_) => MetricKind::Gpu,
            Self::Sensors(_) => MetricKind::Sensors,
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
        assert!(s.gpus.is_none(), "GPU 域应为空，不可伪造硬件");
        assert!(s.sensors.is_none());
    }

    #[test]
    fn 空快照序列化后动态字段为_json_空值而非零() {
        let value = serde_json::to_value(HardwareSnapshot::new(0)).unwrap();
        assert_eq!(value["schema_version"], "1.0.0");
        for field in ["cpu", "memory", "disks", "networks", "gpus", "sensors"] {
            assert!(
                value[field].is_null(),
                "{field} 应序列化为 null，不能用 0 冒充不可读取"
            );
        }
    }

    fn fake_gpu(id: &str) -> GpuSnapshot {
        GpuSnapshot::new(id.into(), id.into(), GpuVendor::Nvidia, GpuCapabilities::none())
    }

    #[test]
    fn 多块gpu由多个provider逐块追加而非互相覆盖() {
        let mut s = HardwareSnapshot::new(0);
        s.merge(MetricFragment::Gpu(fake_gpu("gpu-0")));
        s.merge(MetricFragment::Gpu(fake_gpu("gpu-1")));

        let gpus = s.gpus.expect("GPU 域应有值");
        assert_eq!(gpus.len(), 2, "两块 GPU 必须都保留，覆盖会丢失一块");
        assert_eq!(gpus[0].id, "gpu-0");
        assert_eq!(gpus[1].id, "gpu-1");
    }

    #[test]
    fn gpu不可用字段序列化为空值而非零() {
        let mut s = HardwareSnapshot::new(0);
        s.merge(MetricFragment::Gpu(fake_gpu("gpu-0")));
        let value = serde_json::to_value(s).unwrap();

        assert!(value["gpus"][0]["temperature_celsius"].is_null());
        assert!(value["gpus"][0]["power_watts"].is_null());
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
