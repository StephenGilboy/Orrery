//! Work that calls itself for each level of a File, on a stack that is deep enough for it.

use std::panic::resume_unwind;
use std::thread;

/// Does the work on a thread of its own with a stack of so many bytes, and panics if it does.
/// None if no thread was to be had (FU-0030). What is not used of the stack takes no memory.
pub(crate) fn on_a_stack_of<T: Send>(bytes: usize, work: impl FnOnce() -> T + Send) -> Option<T> {
    thread::scope(|scope| {
        let deep = thread::Builder::new().stack_size(bytes);
        let working = deep.spawn_scoped(scope, work).ok()?;
        Some(working.join().unwrap_or_else(|panic| resume_unwind(panic)))
    })
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use super::on_a_stack_of;

    /// Takes at least 256 bytes of stack for each call.
    fn deep(calls: usize) -> usize {
        let kept = black_box([calls; 32]);
        if calls == 0 {
            0
        } else {
            deep(calls - 1) + kept.len()
        }
    }

    #[test]
    fn the_stack_is_as_deep_as_asked_for() {
        // At least 10 MB, where a usual thread has 2.
        let stack = 26_000_000;
        assert_eq!(on_a_stack_of(stack, || deep(40_000)), Some(1_280_000));
    }

    #[test]
    #[should_panic(expected = "a fault in the walk")]
    fn a_panic_on_the_deep_stack_reaches_the_caller() {
        on_a_stack_of(1 << 20, || panic!("a fault in the walk"));
    }
}
