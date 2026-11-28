//! 指标采集 provider 的统一抽象。

use crate::snapshot::MetricKind;

/// provider 失败原因。错误码使用稳定的英文标识，便于写日志与搜索。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    /// 硬件不存在或驱动不可用，不是异常。
    NotAvailable,
    /// 读取失败，参数为稳定错误标识。
    ReadFailed(&'static str),
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAvailable => write!(f, "not_available"),
            Self::ReadFailed(code) => write!(f, "read_failed:{code}"),
        }
    }
}

impl std::error::Error for ProviderError {}

/// 一个指标域的采集器。
///
/// 返回 `MetricFragment` 而非直接写快照：失败时可以原子地不写入该域，
/// 由采样循环把对应字段留在 `None`，不会留下半更新的数据。
pub trait MetricProvider: Send {
    fn kind(&self) -> MetricKind;
    fn collect(&mut self) -> Result<crate::snapshot::MetricFragment, ProviderError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 错误标识含稳定的英文原因() {
        assert_eq!(ProviderError::NotAvailable.to_string(), "not_available");
        let msg = ProviderError::ReadFailed("disk").to_string();
        assert!(msg.contains("disk"), "错误应含稳定标识 disk，便于搜索");
        assert!(msg.contains("read_failed"), "错误应区分读取失败与硬件缺失");
    }

    #[test]
    fn provider_可作为trait对象存入容器() {
        struct Fake;
        impl MetricProvider for Fake {
            fn kind(&self) -> MetricKind {
                MetricKind::Cpu
            }
            fn collect(&mut self) -> Result<crate::snapshot::MetricFragment, ProviderError> {
                Err(ProviderError::NotAvailable)
            }
        }

        let mut providers: Vec<Box<dyn MetricProvider>> = vec![Box::new(Fake)];
        assert_eq!(providers[0].kind(), MetricKind::Cpu);
        assert!(providers[0].collect().is_err(), "缺失硬件应返回错误而非 panic");
    }
}
