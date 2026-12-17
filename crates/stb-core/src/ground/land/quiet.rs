//! Runs work that may panic without the panic message reaching the terminal.
//!
//! `spade` panics when it splits constraints that almost coincide, and the land turns that
//! into an error. The default panic hook would still print a backtrace-style message first,
//! which reads like a crash. One hook, installed once, skips the message only on a thread
//! that is inside [`quiet_catch`], so panics anywhere else still print.

use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;

thread_local! {
    /// Whether this thread is inside [`quiet_catch`], so its panics are expected.
    static EXPECTING: Cell<bool> = const { Cell::new(false) };
}

/// Guards the one-time install of the hook.
static INSTALL: Once = Once::new();

/// Puts in a hook that hands every panic to the previous hook, except an expected one.
fn install_hook() {
    INSTALL.call_once(|| {
        // Step 1: keep whatever hook was there (the default, or the host's).
        let previous = panic::take_hook();
        // Step 2: pass on every panic this thread did not expect.
        panic::set_hook(Box::new(move |info| {
            if !EXPECTING.with(Cell::get) {
                previous(info);
            }
        }));
    });
}

/// `work`'s result, or `None` if it panicked; the panic prints nothing.
pub(super) fn quiet_catch<T>(work: impl FnOnce() -> T) -> Option<T> {
    // Step 1: make sure the hook is there, then mark this thread, remembering the old mark.
    install_hook();
    let outer = EXPECTING.with(|flag| flag.replace(true));
    // Step 2: run the work, catching a panic.
    let result = panic::catch_unwind(AssertUnwindSafe(work)).ok();
    // Step 3: put the mark back.
    EXPECTING.with(|flag| flag.set(outer));
    result
}

/// Whether this thread is inside [`quiet_catch`] right now.
#[cfg(test)]
pub(super) fn expecting() -> bool {
    EXPECTING.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_result_or_none_on_a_panic() {
        assert_eq!(quiet_catch(|| 7), Some(7));
        assert_eq!(quiet_catch(|| -> u8 { panic!("expected") }), None);
    }

    #[test]
    fn marks_the_thread_only_while_running_and_nests() {
        assert!(!expecting());
        let inside = quiet_catch(|| (expecting(), quiet_catch(expecting), expecting()));
        assert_eq!(inside, Some((true, Some(true), true)));
        assert!(!expecting());
        // A panic leaves the thread unmarked again.
        assert_eq!(quiet_catch(|| -> u8 { panic!("expected") }), None);
        assert!(!expecting());
    }

    #[test]
    fn install_hook_is_safe_to_call_again() {
        install_hook();
        install_hook();
        assert_eq!(quiet_catch(|| 1), Some(1));
    }
}
