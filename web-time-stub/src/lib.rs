//! web-time の代わり。Raphael は計算時間のログにしか使わないので、常に 0 秒を返す。
//! （実際の時間は画面側の JavaScript で測る）
pub use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub struct Instant;

impl Instant {
    pub fn now() -> Self {
        Self
    }

    pub fn elapsed(&self) -> Duration {
        Duration::ZERO
    }
}
