use rand::SeedableRng;
use rand::rngs::StdRng;

use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::neighborhood::{random_swap_pair, swap_delta};

fn sample_matrix() -> TspMatrix {
    let mut rng = StdRng::seed_from_u64(99);
    TspMatrix::random_with(8, &mut rng)
}

#[test]
fn random_swap_pair_returns_distinct_in_range() {
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..1000 {
        let (i, j) = random_swap_pair(7, &mut rng);
        assert_ne!(i, j);
        assert!(i < 7);
        assert!(j < 7);
    }
}

#[test]
fn swap_delta_matches_full_recompute_general() {
    let m = sample_matrix();
    let path: Vec<usize> = (0..m.n()).collect();
    let before = m.tour_cost(&path) as i64;
    let delta = swap_delta(&m, &path, 1, 5);
    let mut p2 = path.clone();
    p2.swap(1, 5);
    let after = m.tour_cost(&p2) as i64;
    assert_eq!(after - before, delta);
}

#[test]
fn swap_delta_handles_adjacent_positions() {
    let m = sample_matrix();
    let path: Vec<usize> = (0..m.n()).collect();
    let before = m.tour_cost(&path) as i64;
    let delta = swap_delta(&m, &path, 3, 4);
    let mut p2 = path.clone();
    p2.swap(3, 4);
    let after = m.tour_cost(&p2) as i64;
    assert_eq!(after - before, delta);
}

#[test]
fn swap_delta_handles_wraparound() {
    let m = sample_matrix();
    let path: Vec<usize> = (0..m.n()).collect();
    let before = m.tour_cost(&path) as i64;
    let delta = swap_delta(&m, &path, 0, m.n() - 1);
    let mut p2 = path.clone();
    p2.swap(0, m.n() - 1);
    let after = m.tour_cost(&p2) as i64;
    assert_eq!(after - before, delta);
}

#[test]
fn swap_delta_exhaustive_small() {
    let m = sample_matrix();
    let path: Vec<usize> = (0..m.n()).collect();
    let before = m.tour_cost(&path) as i64;
    for i in 0..m.n() {
        for j in (i + 1)..m.n() {
            let delta = swap_delta(&m, &path, i, j);
            let mut p2 = path.clone();
            p2.swap(i, j);
            let after = m.tour_cost(&p2) as i64;
            assert_eq!(
                after - before,
                delta,
                "delta mismatch at swap ({i},{j})"
            );
        }
    }
}
