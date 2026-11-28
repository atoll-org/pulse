//! 各指标域的 sysinfo provider。

pub mod cpu;
pub mod memory;

pub use cpu::CpuProvider;
pub use memory::MemoryProvider;
