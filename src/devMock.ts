// 仅开发期使用：在非 Tauri 环境（纯浏览器预览）注入模拟快照，
// 用于验证布局在有真实数值时是否溢出/重叠。生产构建不包含此文件。
import { useSnapshotStore } from "./stores/snapshotStore";
import type { HardwareSnapshot } from "./types/snapshot";

function snapshot(i: number): HardwareSnapshot {
  const t = Date.now();
  const cores = [12.5, 4.2, 33.8, 8.1, 61.4, 22.0, 5.5, 47.2];
  return {
    schema_version: "1.0.0",
    captured_at_ms: t,
    cpu: {
      model: "Intel(R) Core(TM) Ultra 7 265F",
      vendor: "GenuineIntel",
      physical_cores: 8,
      logical_cores: 8,
      utilization_percent: 4.2 + Math.abs(Math.sin(i / 4)) * 26,
      per_core_utilization_percent: cores,
      frequency_mhz: 3200,
    },
    memory: {
      total_bytes: 34_359_738_368,
      used_bytes: 10_400_000_000,
      available_bytes: 23_900_000_000,
      used_percent: 30.5,
      swap_total_bytes: 4_294_967_296,
      swap_used_bytes: 512_000_000,
    },
    disks: [
      {
        name: "C:",
        mount_point: "C:\\",
        total_bytes: 1_000_204_886_016,
        used_bytes: 640_000_000_000,
        used_percent: 64.0,
        read_bytes_per_sec: 12_500_000,
        write_bytes_per_sec: 3_400_000,
        read_iops: null,
        write_iops: null,
      },
      {
        name: "D:",
        mount_point: "D:\\",
        total_bytes: 2_000_409_772_032,
        used_bytes: 1_100_000_000_000,
        used_percent: 55.0,
        read_bytes_per_sec: 0,
        write_bytes_per_sec: 0,
        read_iops: null,
        write_iops: null,
      },
    ],
    networks: [
      {
        interface_name: "以太网",
        rx_bytes_per_sec: 2_600,
        tx_bytes_per_sec: 1_400,
        rx_bytes_total: 8_000_000_000,
        tx_bytes_total: 3_000_000_000,
      },
    ],
    gpus: [
      {
        id: "nvidia-0",
        name: "NVIDIA GeForce RTX 5060 Ti",
        vendor: "Nvidia",
        capabilities: {
          utilization: true,
          temperature: true,
          hotspot_temperature: false,
          intake_temperature: false,
          core_frequency: true,
          memory_frequency: true,
          power: true,
          board_power: false,
          voltage: false,
          fan_speed: true,
          vram: true,
          encoder: false,
          decoder: false,
        },
        utilization_percent: 0.0,
        temperature_celsius: 28.0,
        hotspot_temperature_celsius: null,
        intake_temperature_celsius: null,
        core_frequency_mhz: 210,
        memory_frequency_mhz: 7000,
        power_watts: 18.4,
        board_power_watts: null,
        voltage_volts: null,
        fan_speed_rpm: 0,
        memory_used_bytes: 1_200_000_000,
        memory_total_bytes: 17_179_869_184,
        memory_utilization_percent: 7.0,
        encoder_utilization_percent: null,
        decoder_utilization_percent: null,
      },
    ],
    sensors: [
      { id: "cpu_package_temperature", value: 45.0, unit: "°C" },
      { id: "cpu_package_power", value: 28.5, unit: "W" },
      { id: "nvme_0_temperature", value: 38.0, unit: "°C" },
    ],
  };
}

export function startDevMock(): void {
  let i = 0;
  const tick = () => {
    useSnapshotStore.getState().push(snapshot(i));
    i += 1;
  };
  tick();
  setInterval(tick, 500);
}
