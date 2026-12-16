//! Unit tests for the parent module.
use super::*;
use std::cell::Cell;

/// Each key's length, counting the keys it was asked to make in `calls`.
fn lengths(calls: &Cell<usize>) -> impl Fn(&[&String]) -> Vec<usize> + '_ {
    move |keys| {
        calls.set(calls.get() + keys.len());
        keys.iter().map(|k| k.len()).collect()
    }
}

/// Owned strings from string slices.
fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|&k| k.to_owned()).collect()
}

#[test]
fn default_is_empty_and_has_changed_nothing() {
    let set: MemoSet<String, usize> = MemoSet::default();
    assert_eq!(set.changes(), 0);
}

#[test]
fn get_all_makes_only_the_new_keys() {
    let set: MemoSet<String, usize> = MemoSet::default();
    let calls = Cell::new(0);
    assert_eq!(set.get_all(keys(&["a", "bb"]), lengths(&calls)), vec![1, 2]);
    assert_eq!((calls.get(), set.changes()), (2, 1));
    // The same keys again make nothing and change nothing.
    assert_eq!(set.get_all(keys(&["a", "bb"]), lengths(&calls)), vec![1, 2]);
    assert_eq!((calls.get(), set.changes()), (2, 1));
    // One new key is the only one made.
    assert_eq!(
        set.get_all(keys(&["a", "ccc"]), lengths(&calls)),
        vec![1, 3]
    );
    assert_eq!((calls.get(), set.changes()), (3, 2));
}

#[test]
fn dropping_or_reordering_a_key_counts_as_a_change() {
    let set: MemoSet<String, usize> = MemoSet::default();
    let calls = Cell::new(0);
    set.get_all(keys(&["a", "bb"]), lengths(&calls));
    // A key gone: nothing made, but the results changed.
    assert_eq!(set.get_all(keys(&["a"]), lengths(&calls)), vec![1]);
    assert_eq!((calls.get(), set.changes()), (2, 2));
    // The dropped key is not kept, so it is made again.
    set.get_all(keys(&["bb", "a"]), lengths(&calls));
    assert_eq!((calls.get(), set.changes()), (3, 3));
    // The same keys in a new order: nothing made, but a change.
    assert_eq!(set.get_all(keys(&["a", "bb"]), lengths(&calls)), vec![1, 2]);
    assert_eq!((calls.get(), set.changes()), (3, 4));
}

#[test]
fn equal_keys_each_get_a_result() {
    // Two equal keys in one call: one is kept from last time, the other made.
    let set: MemoSet<String, usize> = MemoSet::default();
    let calls = Cell::new(0);
    set.get_all(keys(&["a"]), lengths(&calls));
    assert_eq!(set.get_all(keys(&["a", "a"]), lengths(&calls)), vec![1, 1]);
    assert_eq!(calls.get(), 2);
}

#[test]
#[should_panic(expected = "one result per new key")]
fn a_maker_returning_the_wrong_count_panics() {
    let set: MemoSet<u32, u32> = MemoSet::default();
    set.get_all(vec![1, 2], |_| vec![0]);
}

#[test]
fn get_all_may_read_the_cache_while_making() {
    // `make` looking at the same cache must not panic on a held borrow.
    let set: MemoSet<u32, u64> = MemoSet::default();
    assert_eq!(set.get_all(vec![1], |_| vec![set.changes()]), vec![0]);
}

#[test]
fn a_clone_keeps_the_results() {
    let set: MemoSet<String, usize> = MemoSet::default();
    let calls = Cell::new(0);
    set.get_all(keys(&["a"]), lengths(&calls));
    let copy = set.clone();
    assert_eq!(copy.kept_values(), vec![1]);
    assert_eq!(copy.get_all(keys(&["a"]), lengths(&calls)), vec![1]);
    assert_eq!((calls.get(), copy.changes()), (1, 1));
}
