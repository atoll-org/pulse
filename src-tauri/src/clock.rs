//! 时间源抽象，让采样频率与速率计算可在测试中确定性验证。

/// UNIX epoch 毫秒时间源。
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// 生产用系统时钟。
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

#[cfg(test)]
pub(crate) struct FakeClock {
    now_ms: std::sync::atomic::AtomicU64,
}

#[cfg(test)]
impl FakeClock {
    pub(crate) fn new(now_ms: u64) -> Self {
        Self {
            now_ms: std::sync::atomic::AtomicU64::new(now_ms),
        }
    }

    pub(crate) fn advance(&self, delta_ms: u64) {
        self.now_ms
            .fetch_add(delta_ms, std::sync::atomic::Ordering::SeqCst);
    }
}

#[cfg(test)]
impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.now_ms.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 假时钟能按增量推进() {
        let clock = FakeClock::new(1000);
        assert_eq!(clock.now_ms(), 1000);
        clock.advance(500);
        assert_eq!(clock.now_ms(), 1500, "推进后应反映累计时间");
    }

    #[test]
    fn 系统时钟给出非零的_epoch_毫秒() {
        assert!(SystemClock.now_ms() > 1_600_000_000_000, "系统时钟应返回当前年代时间戳");
    }
}
