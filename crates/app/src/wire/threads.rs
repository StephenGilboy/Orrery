//! On which thread something is done.

use std::io;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

/// Something to do, once.
pub(super) type Job = Box<dyn FnOnce() + Send>;

/// Does this on a thread of its own.
pub(super) fn start(name: &str, job: impl FnOnce() + Send + 'static) -> io::Result<()> {
    let thread = thread::Builder::new().name(name.to_owned());
    // Nobody waits for it, since it may never end.
    thread.spawn(job).map(|_| ())
}

/// A thread that does what it is sent, one after the other, until nobody can send any more.
pub(super) fn in_turn(name: &str) -> io::Result<Sender<Job>> {
    let (send, jobs) = channel::<Job>();
    start(name, move || jobs.into_iter().for_each(|job| job()))?;
    Ok(send)
}

/// Does this on a thread of its own, or here and now if the system gives none.
pub(super) fn aside(job: impl FnOnce() + Send + 'static) {
    aside_by(|job| start("aside", job), job);
}

fn aside_by(start: impl FnOnce(Job) -> io::Result<()>, job: impl FnOnce() + Send + 'static) {
    // A thread that isn't given takes what it was to do with it, so it stays in reach from here.
    let mine = Arc::new(Mutex::new(Some(job)));
    let its = mine.clone();
    if start(Box::new(move || run(&its))).is_err() {
        run(&mine);
    }
}

fn run(job: &Mutex<Option<impl FnOnce()>>) {
    let job = job.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(job) = job {
        job();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    #[test]
    fn what_gets_no_thread_is_done_here_and_what_gets_one_only_there() {
        for is_given in [true, false] {
            let times = Arc::<AtomicU32>::default();
            let count = times.clone();
            let start = |job: Job| {
                if is_given {
                    job();
                    return Ok(());
                }
                Err(io::ErrorKind::WouldBlock.into())
            };
            aside_by(start, move || {
                count.fetch_add(1, Ordering::SeqCst);
            });
            assert_eq!(times.load(Ordering::SeqCst), 1, "{is_given}");
        }
    }
}
