//! One Function at a time for whoever asks over the socket (D-210).

use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use crate::api::lock;

/// Lets one in at a time. Unlike at a lock, nobody has to wait for good.
#[derive(Default)]
pub(super) struct Gate {
    taken: Mutex<bool>,
    free: Condvar,
}

/// Whoever is in. The next one can go in once this is dropped, also by a panic.
pub(super) struct Inside<'a>(&'a Gate);

impl Gate {
    /// None if somebody else was in for all of this time.
    pub(super) fn enter(&self, wait: Duration) -> Option<Inside<'_>> {
        let taken = lock(&self.taken);
        let waited = self.free.wait_timeout_while(taken, wait, |taken| *taken);
        let (mut taken, _) = waited.unwrap_or_else(PoisonError::into_inner);
        if *taken {
            return None;
        }
        *taken = true;
        Some(Inside(self))
    }
}

impl Drop for Inside<'_> {
    fn drop(&mut self) {
        *lock(&self.0.taken) = false;
        self.0.free.notify_one();
    }
}
