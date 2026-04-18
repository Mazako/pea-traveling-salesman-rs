use std::time::Instant;

use super::Solver;
use crate::matrix::TspMatrix;
use crate::solution::{Deadline, SolveError, SolveResult, Solution};

pub struct BruteForce;

impl Solver for BruteForce {
    fn name(&self) -> &'static str {
        "Brute force"
    }

    fn solve(&self, matrix: &TspMatrix, deadline: Deadline) -> SolveResult {
        let start = Instant::now();
        let n = matrix.n();

        if n <= 1 {
            return Ok(Solution {
                path: (0..n).collect(),
                cost: 0,
                elapsed: start.elapsed(),
            });
        }

        // Fix vertex 0, permute {1..n}. Heap's algorithm, in place.
        let mut perm: Vec<usize> = (1..n).collect();
        let m = perm.len();
        let mut c = vec![0usize; m];

        let mut best_cost = tour_cost_with_zero(matrix, &perm);
        let mut best: Vec<usize> = perm.clone();

        let mut i = 0usize;
        let mut iter: u64 = 0;
        while i < m {
            if c[i] < i {
                if i.is_multiple_of(2) {
                    perm.swap(0, i);
                } else {
                    perm.swap(c[i], i);
                }
                let cost = tour_cost_with_zero(matrix, &perm);
                if cost < best_cost {
                    best_cost = cost;
                    best.copy_from_slice(&perm);
                }
                c[i] += 1;
                i = 0;

                // Deadline checks are not free; batch them.
                iter = iter.wrapping_add(1);
                if iter & 0x3FFF == 0 && deadline.expired() {
                    return Err(SolveError::Timeout);
                }
            } else {
                c[i] = 0;
                i += 1;
            }
        }

        let mut path = Vec::with_capacity(n);
        path.push(0);
        path.extend_from_slice(&best);
        Ok(Solution {
            path,
            cost: best_cost,
            elapsed: start.elapsed(),
        })
    }
}

#[inline]
fn tour_cost_with_zero(matrix: &TspMatrix, tail: &[usize]) -> u64 {
    // Tour: 0 -> tail[0] -> ... -> tail[last] -> 0
    let mut total = matrix.cost(0, tail[0]);
    for w in tail.windows(2) {
        total += matrix.cost(w[0], w[1]);
    }
    total += matrix.cost(*tail.last().unwrap(), 0);
    total
}
