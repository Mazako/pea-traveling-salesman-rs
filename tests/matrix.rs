use rand::SeedableRng;
use rand::rngs::StdRng;

use pea_traveling_salesman_rs::matrix::TspMatrix;

#[test]
fn cost_indexes_correctly() {
    // 3x3, row-major: cost(i,j) = i*10 + j
    let m = TspMatrix::new(3, vec![0, 1, 2, 10, 11, 12, 20, 21, 22]);
    assert_eq!(m.cost(0, 2), 2);
    assert_eq!(m.cost(2, 0), 20);
    assert_eq!(m.cost(1, 1), 11);
}

#[test]
fn tour_cost_closes_the_loop() {
    let m = TspMatrix::new(3, vec![0, 5, 9, 5, 0, 4, 9, 4, 0]);
    assert_eq!(m.tour_cost(&[0, 1, 2]), 5 + 4 + 9);
}

#[test]
fn tour_cost_handles_short_paths() {
    let m = TspMatrix::new(3, vec![0, 5, 9, 5, 0, 4, 9, 4, 0]);
    assert_eq!(m.tour_cost(&[]), 0);
    assert_eq!(m.tour_cost(&[0]), 0);
}

#[test]
fn random_with_has_zero_diagonal_and_nonzero_off_diagonal() {
    let mut rng = StdRng::seed_from_u64(42);
    let m = TspMatrix::random_with(8, &mut rng);
    for i in 0..8 {
        assert_eq!(m.cost(i, i), 0, "diagonal must be 0");
        for j in 0..8 {
            if i != j {
                assert!(m.cost(i, j) > 0, "off-diagonal must be > 0");
            }
        }
    }
}

#[test]
fn random_with_is_reproducible() {
    let a = TspMatrix::random_with(5, &mut StdRng::seed_from_u64(7));
    let b = TspMatrix::random_with(5, &mut StdRng::seed_from_u64(7));
    for i in 0..5 {
        for j in 0..5 {
            assert_eq!(a.cost(i, j), b.cost(i, j));
        }
    }
}
