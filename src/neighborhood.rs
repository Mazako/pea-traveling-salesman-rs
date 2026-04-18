//! Tour-permutation neighborhoods used by SA and Tabu Search.
//!
//! The "swap" move exchanges the cities at two tour positions. Costs are
//! evaluated via [`swap_delta`] in O(1): only the (up to four) edges adjacent
//! to the swapped positions change, so we don't need to walk the whole tour.

use rand::Rng;

use crate::matrix::TspMatrix;

/// Pick two distinct positions in `0..n`. Panics if `n < 2`.
pub fn random_swap_pair<R: Rng>(n: usize, rng: &mut R) -> (usize, usize) {
    assert!(n >= 2, "swap needs at least 2 vertices");
    let i = rng.gen_range(0..n);
    let mut j = rng.gen_range(0..n - 1);
    if j >= i {
        j += 1;
    }
    (i, j)
}

/// Cost change if we swap `path[i]` and `path[j]`. Positive means worse.
///
/// Handles the three cyclic cases (general, adjacent, wraparound) without
/// ever mutating `path`.
pub fn swap_delta(m: &TspMatrix, path: &[usize], i: usize, j: usize) -> i64 {
    debug_assert_ne!(i, j);
    let n = path.len();
    // For n <= 2 the closed cycle has only two edges that get traversed in
    // both directions; swapping the only two cities leaves total cost
    // unchanged.
    if n <= 2 {
        return 0;
    }
    let (i, j) = if i < j { (i, j) } else { (j, i) };

    let pi = path[i];
    let pj = path[j];
    let prev_i = path[(i + n - 1) % n];
    let next_i = path[(i + 1) % n];
    let prev_j = path[(j + n - 1) % n];
    let next_j = path[(j + 1) % n];

    let (rm, ad) = if j == i + 1 {
        // a -> pi -> pj -> d  becomes  a -> pj -> pi -> d
        (
            m.cost(prev_i, pi) + m.cost(pi, pj) + m.cost(pj, next_j),
            m.cost(prev_i, pj) + m.cost(pj, pi) + m.cost(pi, next_j),
        )
    } else if i == 0 && j == n - 1 {
        // c -> pj -> pi -> b  becomes  c -> pi -> pj -> b
        (
            m.cost(prev_j, pj) + m.cost(pj, pi) + m.cost(pi, next_i),
            m.cost(prev_j, pi) + m.cost(pi, pj) + m.cost(pj, next_i),
        )
    } else {
        (
            m.cost(prev_i, pi)
                + m.cost(pi, next_i)
                + m.cost(prev_j, pj)
                + m.cost(pj, next_j),
            m.cost(prev_i, pj)
                + m.cost(pj, next_i)
                + m.cost(prev_j, pi)
                + m.cost(pi, next_j),
        )
    };

    ad as i64 - rm as i64
}
