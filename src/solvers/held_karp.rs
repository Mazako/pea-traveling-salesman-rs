use std::time::Instant;

use super::Solver;
use crate::matrix::TspMatrix;
use crate::solution::{Deadline, SolveError, SolveResult, Solution};

pub struct HeldKarp;

const UNSET: u64 = u64::MAX;

impl Solver for HeldKarp {
    fn name(&self) -> &'static str {
        "Held-Karp"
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

        // memo[v][S] = min cost to finish tour from v, visiting remaining set S, returning to 0.
        // S is a bitmask over vertices 1..n (bit (i-1) set == i still to visit).
        let states = 1usize << (n - 1);
        let mut memo = vec![UNSET; n * states];
        let mut parent = vec![usize::MAX; n * states];

        let full_mask = (1u32 << (n - 1)) - 1;
        let mut best_cost = u64::MAX;
        let mut first_after_zero = usize::MAX;

        for i in 1..n {
            let mask = full_mask & !(1u32 << (i - 1));
            let sub = step(matrix, i, mask, &mut memo, &mut parent, states, deadline)?;
            let cand = sub.saturating_add(matrix.cost(0, i));
            if cand < best_cost {
                best_cost = cand;
                first_after_zero = i;
            }
        }

        let mut path = Vec::with_capacity(n);
        path.push(0);
        path.push(first_after_zero);

        let mut s = full_mask;
        let mut current = first_after_zero;
        for _ in 2..n {
            s &= !(1u32 << (current - 1));
            current = parent[current * states + s as usize];
            path.push(current);
        }

        Ok(Solution {
            path,
            cost: best_cost,
            elapsed: start.elapsed(),
        })
    }
}

fn step(
    m: &TspMatrix,
    vertex: usize,
    mask: u32,
    memo: &mut [u64],
    parent: &mut [usize],
    states: usize,
    deadline: Deadline,
) -> Result<u64, SolveError> {
    if mask == 0 {
        return Ok(m.cost(vertex, 0));
    }
    let idx = vertex * states + mask as usize;
    if memo[idx] != UNSET {
        return Ok(memo[idx]);
    }
    if deadline.expired() {
        return Err(SolveError::Timeout);
    }

    let n = m.n();
    let mut best = u64::MAX;
    let mut best_child = usize::MAX;

    for i in 1..n {
        let bit = 1u32 << (i - 1);
        if i != vertex && (mask & bit) != 0 {
            let sub = step(m, i, mask & !bit, memo, parent, states, deadline)?;
            let cand = sub.saturating_add(m.cost(vertex, i));
            if cand < best {
                best = cand;
                best_child = i;
            }
        }
    }

    memo[idx] = best;
    parent[idx] = best_child;
    Ok(best)
}
