//! 各指标域的 sysinfo provider。

pub mod cpu;
pub mod disk;
pub mod memory;

pub use cpu::CpuProvider;
pub use disk::DiskProvider;
pub use memory::MemoryProvider;
