//! Tabu Search with the best-improvement 2-swap neighborhood.
//!
//! Each iteration scans every (i, j) swap, picks the one with the smallest
//! delta whose move is not currently tabu (or whose result beats the global
//! best — the aspiration criterion), applies it, and marks it tabu for TTL ≈
//! √n iterations. After `max_stagnation` iterations without improvement we
//! restart from the best of 100 random tours.
//!
//! Tabu expiry is tracked with a epocheration counter: `tabu[i*n+j]` stores the
//! epocheration at which that move *expires* (i.e. is no longer tabu). Checking
//! is O(1), and there is no O(n²) decay loop — incrementing `epoch` is enough.

use std::time::Instant;

use rand::Rng;
use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::heuristics::greedy::Greedy;
use crate::heuristics::{Heuristic, InitialTour, Start};
use crate::matrix::TspMatrix;
use crate::neighborhood::swap_delta;
use crate::solution::{Deadline, SolveResult, Solution};
use crate::solvers::Solver;

#[derive(Clone, Copy, Debug)]
pub struct TabuSearch {
    pub initial: InitialTour,
    /// Iterations without improvement before restarting.
    pub max_stagnation: usize,
}

impl Default for TabuSearch {
    fn default() -> Self {
        Self {
            initial: InitialTour::Greedy,
            max_stagnation: 1000,
        }
    }
}

const RESTART_SAMPLES: usize = 100;
const DEADLINE_CHECK_EVERY: usize = 8;

impl Solver for TabuSearch {
    fn name(&self) -> &'static str {
        "Tabu Search"
    }

    fn solve(&self, m: &TspMatrix, deadline: Deadline) -> SolveResult {
        let started_at = Instant::now();
        let n = m.n();
        let mut rng = thread_rng();

        let mut path = initial_tour(self.initial, m, &mut rng);
        let mut current_cost = m.tour_cost(&path) as i64;
        let mut best_path = path.clone();
        let mut best_cost = current_cost;

        if n < 3 {
            return Ok(Solution {
                path: best_path,
                cost: best_cost as u64,
                elapsed: started_at.elapsed(),
            });
        }

        let ttl = (n as f64).sqrt().round().max(1.0) as u32;
        // tabu[i*n+j] = epocheration at which this move expires (0 = never tabu)
        let mut tabu = vec![0u32; n * n];
        let mut epoch: u32 = 0;
        let mut stagnation = 0usize;
        let mut iter = 0usize;

        loop {
            iter += 1;
            epoch = epoch.wrapping_add(1);

            if iter.is_multiple_of(DEADLINE_CHECK_EVERY) && deadline.expired() {
                break;
            }

            let mut best_move: Option<(usize, usize, i64)> = None;
            for i in 0..n {
                for j in (i + 1)..n {
                    let delta = swap_delta(m, &path, i, j);
                    let is_tabu = tabu[i * n + j] > epoch;
                    let aspires = current_cost + delta < best_cost;
                    if is_tabu && !aspires {
                        continue;
                    }
                    if best_move.is_none_or(|(_, _, d)| delta < d) {
                        best_move = Some((i, j, delta));
                    }
                }
            }

            let Some((bi, bj, bdelta)) = best_move else {
                break;
            };

            path.swap(bi, bj);
            current_cost += bdelta;
            tabu[bi * n + bj] = epoch.wrapping_add(ttl);

            if current_cost < best_cost {
                best_cost = current_cost;
                best_path.copy_from_slice(&path);
                stagnation = 0;
            } else {
                stagnation += 1;
            }

            if stagnation >= self.max_stagnation {
                if deadline.expired() {
                    break;
                }
                path = best_random_tour(n, RESTART_SAMPLES, m, &mut rng);
                current_cost = m.tour_cost(&path) as i64;
                if current_cost < best_cost {
                    best_cost = current_cost;
                    best_path.copy_from_slice(&path);
                }
                // Jump epoch forward to invalidate all active tabu entries instantly.
                epoch = epoch.wrapping_add(ttl + 1);
                stagnation = 0;
            }
        }

        Ok(Solution {
            path: best_path,
            cost: best_cost as u64,
            elapsed: started_at.elapsed(),
        })
    }
}

fn initial_tour(kind: InitialTour, m: &TspMatrix, rng: &mut impl Rng) -> Vec<usize> {
    match kind {
        InitialTour::Greedy => Greedy.run(m, Start::Vertex(0)).path,
        InitialTour::Random => {
            let mut p: Vec<usize> = (0..m.n()).collect();
            p.shuffle(rng);
            p
        }
    }
}

fn best_random_tour(
    n: usize,
    samples: usize,
    m: &TspMatrix,
    rng: &mut impl Rng,
) -> Vec<usize> {
    let mut best_path: Vec<usize> = (0..n).collect();
    best_path.shuffle(rng);
    let mut best_cost = m.tour_cost(&best_path);
    let mut candidate: Vec<usize> = (0..n).collect();
    for _ in 1..samples {
        candidate.shuffle(rng);
        let c = m.tour_cost(&candidate);
        if c < best_cost {
            best_cost = c;
            best_path.copy_from_slice(&candidate);
        }
    }
    best_path
}
