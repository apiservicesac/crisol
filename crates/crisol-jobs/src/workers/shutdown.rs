use std::time::Duration;

use tokio::sync::watch;

/// The request to stop, shared by the server and the workers of a process:
/// workers finish the job they run, then claim no other.
#[derive(Clone)]
pub struct Shutdown {
    receiver: watch::Receiver<bool>,
}

impl Shutdown {
    /// A shutdown and the sender that requests it (`send(true)`); dropping
    /// the sender requests it too.
    pub fn channel() -> (watch::Sender<bool>, Self) {
        let (sender, receiver) = watch::channel(false);
        (sender, Self { receiver })
    }

    pub(crate) fn is_requested(&self) -> bool {
        *self.receiver.borrow() || self.receiver.has_changed().is_err()
    }

    /// Waits until the shutdown is requested.
    pub async fn requested(&mut self) {
        while !self.is_requested() {
            if self.receiver.changed().await.is_err() {
                return;
            }
        }
    }

    /// Sleeps for `duration`, less when the shutdown is requested meanwhile.
    pub async fn sleep(&mut self, duration: Duration) {
        tokio::select! {
            _ = tokio::time::sleep(duration) => {}
            _ = self.requested() => {}
        }
    }
}
