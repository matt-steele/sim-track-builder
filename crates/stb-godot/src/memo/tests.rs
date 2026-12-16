//! Unit tests for the parent module.
use super::*;
use std::cell::Cell;

#[test]
fn default_is_empty_and_has_made_nothing() {
    let memo: Memo<u32, String> = Memo::default();
    assert_eq!(memo.made(), 0);
}

#[test]
fn get_or_makes_once_per_input_and_reuses_the_result() {
    let memo: Memo<Vec<u32>, usize> = Memo::default();
    let calls = Cell::new(0);
    let sum = |key: &Vec<u32>| {
        calls.set(calls.get() + 1);
        key.iter().sum::<u32>() as usize
    };
    // The same input twice makes one result.
    assert_eq!(memo.get_or(vec![1, 2], sum), 3);
    assert_eq!(memo.get_or(vec![1, 2], sum), 3);
    assert_eq!((calls.get(), memo.made()), (1, 1));
    // A new input replaces it; going back makes it again, since one entry is kept.
    assert_eq!(memo.get_or(vec![5], sum), 5);
    assert_eq!(memo.get_or(vec![1, 2], sum), 3);
    assert_eq!((calls.get(), memo.made()), (3, 3));
}

#[test]
fn get_or_may_read_the_cache_while_making() {
    // `make` looking at the same cache must not panic on a held borrow.
    let memo: Memo<u32, u64> = Memo::default();
    assert_eq!(memo.get_or(1, |_| memo.made()), 0);
    assert_eq!(memo.made(), 1);
}

/// Twice the input; a named function, so no test holds a closure that never runs.
/// `Memo::get_or` hands its maker the key by reference, whatever the key's size.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn double(key: &u32) -> u32 {
    key * 2
}

#[test]
fn a_clone_keeps_the_result_and_counts_on_its_own() {
    let memo: Memo<u32, u32> = Memo::default();
    memo.get_or(4, double);
    // The copy answers the kept input without making anything.
    let copy = memo.clone();
    assert_eq!((copy.get_or(4, double), copy.made()), (8, 1));
    copy.get_or(5, double);
    assert_eq!((memo.made(), copy.made()), (1, 2));
}
