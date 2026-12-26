//! The newest of what is asked for, handed to one thread.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// Holds the one that was asked for last, until it is taken. Older ones are dropped.
pub(super) struct Newest<T> {
    now: Mutex<Now<T>>,
    changed: Condvar,
}

struct Now<T> {
    wanted: Option<T>,
    /// How many have begun to take them. Only the last of them goes on.
    takers: u64,
}

impl<T> Default for Newest<T> {
    fn default() -> Self {
        let now = Now {
            wanted: None,
            takers: 0,
        };
        Self {
            now: Mutex::new(now),
            changed: Condvar::new(),
        }
    }
}

impl<T> Newest<T> {
    pub(super) fn put(&self, wanted: T) {
        self.lock().wanted = Some(wanted);
        self.changed.notify_all();
    }

    /// Hands on each one that isn't dropped by then. It goes on until somebody else calls this,
    /// or until it is closed.
    pub(super) fn take_each(&self, mut take: impl FnMut(T)) {
        let mut now = self.lock();
        now.takers += 1;
        let mine = now.takers;
        self.changed.notify_all();
        loop {
            if now.takers != mine {
                return;
            }
            if let Some(wanted) = now.wanted.take() {
                drop(now);
                take(wanted);
                now = self.lock();
            } else {
                let waited = self.changed.wait(now);
                now = waited.unwrap_or_else(PoisonError::into_inner);
            }
        }
    }

    /// Nothing is taken any more.
    pub(super) fn close(&self) {
        self.lock().takers += 1;
        self.changed.notify_all();
    }

    fn lock(&self) -> MutexGuard<'_, Now<T>> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::thread;

    use super::*;

    #[test]
    fn only_the_newest_is_taken_and_none_once_it_is_closed() {
        let newest = Newest::default();
        for wanted in 1..=3 {
            newest.put(wanted);
        }
        let mut taken = Vec::new();
        newest.take_each(|wanted| {
            taken.push(wanted);
            if wanted == 3 {
                newest.put(4);
            } else {
                newest.put(5);
                newest.close();
            }
        });
        assert_eq!(taken, [3, 4]);
    }

    #[test]
    fn whoever_takes_them_last_goes_on_while_the_one_before_is_busy_or_waits() {
        for is_busy in [true, false] {
            let newest = Newest::default();
            let (told, tells) = channel();
            let (let_go, held) = channel::<()>();
            thread::scope(|scope| {
                let first = scope.spawn(|| {
                    let told = told.clone();
                    newest.take_each(move |wanted| {
                        told.send(("first", wanted)).unwrap();
                        let _ = held.recv();
                    });
                });
                newest.put(1);
                assert_eq!(tells.recv().unwrap(), ("first", 1));
                if !is_busy {
                    let_go.send(()).unwrap();
                }
                scope.spawn(|| {
                    newest.take_each(|wanted| {
                        told.send(("second", wanted)).unwrap();
                        newest.close();
                    });
                });
                // The first one ends by itself, once it is no longer busy.
                while newest.lock().takers < 2 {
                    thread::yield_now();
                }
                drop(let_go);
                first.join().unwrap();
                newest.put(2);
                assert_eq!(tells.recv().unwrap(), ("second", 2));
            });
        }
    }
}
