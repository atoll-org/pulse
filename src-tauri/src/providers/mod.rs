//! 各指标域的 sysinfo provider。

pub mod amd;
pub mod cpu;
pub mod disk;
pub mod intel;
pub mod lhm;
pub mod memory;
pub mod network;
pub mod nvidia;

pub use amd::AmdProvider;
pub use cpu::CpuProvider;
pub use disk::DiskProvider;
pub use intel::IntelProvider;
pub use lhm::LhmProvider;
pub use memory::MemoryProvider;
pub use network::NetworkProvider;
pub use nvidia::NvidiaProvider;
