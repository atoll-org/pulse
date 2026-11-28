//! 快照出口抽象。
//!
//! 同步 trait 是刻意选择：Tauri 2 的 `AppHandle::emit` 可从工作线程安全调用，
//! 不需要异步运行时。若未来确需异步出口，新增适配器即可，不改 provider 与快照模型。

use crate::snapshot::HardwareSnapshot;

/// 消费快照的端点。Tauri 事件发射器、命名管道、测试收集器都是它的实现。
pub trait EventSink: Send + Sync {
    fn emit(&self, snapshot: &HardwareSnapshot);
}

/// 让装箱的 sink 仍可作为 sink 使用，便于 `Sampler<S>` 接收 `Box<dyn EventSink>`。
impl<S: EventSink + ?Sized> EventSink for Box<S> {
    fn emit(&self, snapshot: &HardwareSnapshot) {
        (**self).emit(snapshot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Counter(Arc<Mutex<usize>>);

    impl EventSink for Counter {
        fn emit(&self, _snapshot: &HardwareSnapshot) {
            *self.0.lock().unwrap() += 1;
        }
    }

    // 泛型参数位置无法自动解引用，只有 Box<S> 真的实现了 EventSink 才能通过编译。
    fn emit_as_generic<T: EventSink>(sink: &T, snapshot: &HardwareSnapshot) {
        sink.emit(snapshot);
    }

    #[test]
    fn 装箱的sink作为泛型参数时仍能发射快照() {
        let count = Arc::new(Mutex::new(0));
        let boxed: Box<dyn EventSink> = Box::new(Counter(count.clone()));

        emit_as_generic(&boxed, &HardwareSnapshot::new(0));
        emit_as_generic(&boxed, &HardwareSnapshot::new(1));

        assert_eq!(*count.lock().unwrap(), 2, "Box<dyn EventSink> 应透传两次发射");
    }
}
