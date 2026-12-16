//! Unit tests for the parent module.
use super::*;

#[test]
fn the_same_seed_gives_the_same_stream() {
    let (mut a, mut b) = (SeededRng::new(7), SeededRng::new(7));
    for _ in 0..100 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
    let mut c = SeededRng::new(8);
    assert_ne!(SeededRng::new(7).next_u64(), c.next_u64());
}

#[test]
fn floats_stay_in_range_and_spread_evenly() {
    let mut rng = SeededRng::new(1);
    let draws: Vec<f64> = (0..10_000).map(|_| rng.next_f64()).collect();
    assert!(draws.iter().all(|x| (0.0..1.0).contains(x)));
    let mean = draws.iter().sum::<f64>() / draws.len() as f64;
    assert!((mean - 0.5).abs() < 0.02, "mean {mean}");
    // Each tenth of the range gets about a tenth of the draws.
    for bin in 0..10 {
        let lo = f64::from(bin) / 10.0;
        let count = draws.iter().filter(|x| (lo..lo + 0.1).contains(*x)).count();
        assert!((800..1200).contains(&count), "bin {bin}: {count}");
    }
}

#[test]
fn range_scales_into_its_bounds() {
    let mut rng = SeededRng::new(3);
    for _ in 0..1_000 {
        let x = rng.range(-2.0, 5.0);
        assert!((-2.0..5.0).contains(&x));
    }
}

#[test]
fn tree_ids_are_stable_and_distinct() {
    assert_eq!(tree_id(1, 5), tree_id(1, 5));
    assert_ne!(tree_id(1, 5), tree_id(1, 6));
    assert_ne!(tree_id(1, 5), tree_id(2, 5));
    let mut ids: Vec<u64> = (0..1_000).map(|i| tree_id(9, i)).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 1_000);
}

#[test]
fn mix_scrambles_neighbours() {
    // Neighbouring inputs differ in many bits after mixing.
    let diff = (mix(1) ^ mix(2)).count_ones();
    assert!(diff > 16, "{diff}");
}
