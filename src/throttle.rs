use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

/// A queue that lets one caller through at a time, with a pause between them.
///
/// Callers wait in the order they arrived, because the lock is fair. However many tasks ask at
/// once, the server sees an even rate.
pub(crate) struct Throttle {
    pause: Duration,
    next: Mutex<Instant>,
}

impl Throttle {
    pub(crate) fn new(per_second: f64) -> Self {
        let pause = if per_second.is_finite() && per_second > 0.0 {
            Duration::from_secs_f64(1.0 / per_second)
        } else {
            Duration::from_secs(1)
        };

        Self {
            pause,
            next: Mutex::new(Instant::now()),
        }
    }

    /// Waits until it is the caller's turn.
    pub(crate) async fn turn(&self) {
        let mut next = self.next.lock().await;

        tokio::time::sleep_until(*next).await;
        *next = Instant::now() + self.pause;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn callers_are_let_through_one_each_pause() {
        let throttle = Arc::new(Throttle::new(2.0));
        let started = Instant::now();

        let waits = (0..4).map(|_| {
            let throttle = throttle.clone();
            tokio::spawn(async move {
                throttle.turn().await;
                started.elapsed()
            })
        });
        let mut waited = Vec::new();
        for wait in waits {
            waited.push(wait.await.expect("the task").as_millis());
        }
        waited.sort_unstable();

        assert_eq!(waited, [0, 500, 1000, 1500]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_caller_after_a_long_silence_does_not_wait() {
        let throttle = Throttle::new(1.0);

        throttle.turn().await;
        tokio::time::sleep(Duration::from_secs(60)).await;
        let asked = Instant::now();
        throttle.turn().await;

        assert_eq!(asked.elapsed(), Duration::ZERO);
    }
}
