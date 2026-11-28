// 镜像 Rust 侧 HardwareSnapshot 的 JSON 结构（serde camelCase 未启用，字段名保持 snake_case）。
// 所有可空字段用 null 表示"不可读取"，绝不当作 0。

export interface CpuSnapshot {
  model: string | null;
  vendor: string | null;
  physical_cores: number | null;
  logical_cores: number | null;
  utilization_percent: number | null;
  per_core_utilization_percent: (number | null)[] | null;
  frequency_mhz: number | null;
}

export interface MemorySnapshot {
  total_bytes: number;
  used_bytes: number | null;
  available_bytes: number | null;
  used_percent: number | null;
  swap_total_bytes: number | null;
  swap_used_bytes: number | null;
}

export interface DiskSnapshot {
  name: string;
  mount_point: string;
  total_bytes: number | null;
  used_bytes: number | null;
  used_percent: number | null;
  read_bytes_per_sec: number | null;
  write_bytes_per_sec: number | null;
  read_iops: number | null;
  write_iops: number | null;
}

export interface NetworkSnapshot {
  interface_name: string;
  rx_bytes_per_sec: number | null;
  tx_bytes_per_sec: number | null;
  rx_bytes_total: number | null;
  tx_bytes_total: number | null;
}

export type GpuVendor = "Nvidia" | "Amd" | "Intel";

export interface GpuCapabilities {
  utilization: boolean;
  temperature: boolean;
  hotspot_temperature: boolean;
  intake_temperature: boolean;
  core_frequency: boolean;
  memory_frequency: boolean;
  power: boolean;
  board_power: boolean;
  voltage: boolean;
  fan_speed: boolean;
  vram: boolean;
  encoder: boolean;
  decoder: boolean;
}

export interface GpuSnapshot {
  id: string;
  name: string;
  vendor: GpuVendor;
  capabilities: GpuCapabilities;
  utilization_percent: number | null;
  temperature_celsius: number | null;
  hotspot_temperature_celsius: number | null;
  intake_temperature_celsius: number | null;
  core_frequency_mhz: number | null;
  memory_frequency_mhz: number | null;
  power_watts: number | null;
  board_power_watts: number | null;
  voltage_volts: number | null;
  fan_speed_rpm: number | null;
  memory_used_bytes: number | null;
  memory_total_bytes: number | null;
  memory_utilization_percent: number | null;
  encoder_utilization_percent: number | null;
  decoder_utilization_percent: number | null;
}

export interface SensorSnapshot {
  id: string;
  value: number | null;
  unit: string;
}

export interface HardwareSnapshot {
  schema_version: string;
  captured_at_ms: number;
  cpu: CpuSnapshot | null;
  memory: MemorySnapshot | null;
  disks: DiskSnapshot[] | null;
  networks: NetworkSnapshot[] | null;
  gpus: GpuSnapshot[] | null;
  sensors: SensorSnapshot[] | null;
}
