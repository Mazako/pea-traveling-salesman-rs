//! Simulated Annealing on the random-2-swap neighborhood.
//!
//! Starts from a greedy or random tour. The initial temperature T0 is
//! calibrated so that the average uphill move would be accepted with
//! probability `tau`. Each temperature level runs `n*(n-1)/2 * inner_loop_factor`
//! swaps, then T is multiplied by `cooling_factor`.
//!
//! When T drops below MIN_TEMP we **reheat**: restart from the best solution
//! found so far with T = T0 and repeat until the deadline. This prevents
//! wasting the remaining time budget on small instances where cooling completes
//! in seconds.

use std::time::Instant;

use rand::Rng;
use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::heuristics::greedy::Greedy;
use crate::heuristics::{Heuristic, InitialTour, Start};
use crate::matrix::TspMatrix;
use crate::neighborhood::{random_swap_pair, swap_delta};
use crate::solution::{Deadline, SolveResult, Solution};
use crate::solvers::Solver;

#[derive(Clone, Copy, Debug)]
pub struct SimulatedAnnealing {
    pub initial: InitialTour,
    /// Probability with which an "average" uphill move should be accepted at
    /// the start (drives the initial temperature).
    pub tau: f64,
    /// Multiplier for the per-temperature swap count (Markov chain length).
    pub inner_loop_factor: f64,
    /// Geometric cooling factor; smaller = faster cooling.
    pub cooling_factor: f64,
}

impl Default for SimulatedAnnealing {
    fn default() -> Self {
        Self {
            initial: InitialTour::Greedy,
            tau: 0.2,
            inner_loop_factor: 1.0,
            cooling_factor: 0.995,
        }
    }
}

const MIN_TEMP: f64 = 1e-7;
const DEADLINE_CHECK_MASK: u32 = 0x3FF; // every 1024 iterations

impl Solver for SimulatedAnnealing {
    fn name(&self) -> &'static str {
        "Simulated Annealing"
    }

    fn solve(&self, m: &TspMatrix, deadline: Deadline) -> SolveResult {
        let started_at = Instant::now();
        let n = m.n();
        let mut rng = thread_rng();

        let mut path: Vec<usize> = match self.initial {
            InitialTour::Greedy => Greedy.run(m, Start::Vertex(0)).path,
            InitialTour::Random => {
                let mut p: Vec<usize> = (0..n).collect();
                p.shuffle(&mut rng);
                p
            }
        };
        let mut current_cost = m.tour_cost(&path) as i64;
        let mut best_path = path.clone();
        let mut best_cost = current_cost;

        if n < 2 {
            return Ok(Solution {
                path: best_path,
                cost: best_cost as u64,
                elapsed: started_at.elapsed(),
            });
        }

        let t0 = estimate_initial_temperature(m, &path, self.tau, &mut rng);
        let inner =
            ((n * (n - 1) / 2) as f64 * self.inner_loop_factor).max(1.0) as usize;

        let mut iter: u32 = 0;
        'outer: loop {
            let mut t = t0;
            while t > MIN_TEMP {
                for _ in 0..inner {
                    iter = iter.wrapping_add(1);
                    if iter & DEADLINE_CHECK_MASK == 0 && deadline.expired() {
                        break 'outer;
                    }

                    let (i, j) = random_swap_pair(n, &mut rng);
                    let delta = swap_delta(m, &path, i, j);

                    let accept = if delta <= 0 {
                        true
                    } else {
                        let prob = (-(delta as f64) / t).exp();
                        rng.r#gen::<f64>() < prob
                    };

                    if accept {
                        path.swap(i, j);
                        current_cost += delta;
                        if current_cost < best_cost {
                            best_cost = current_cost;
                            best_path.copy_from_slice(&path);
                        }
                    }
                }
                t *= self.cooling_factor;
            }

            // Cooling finished — check deadline before reheating.
            if deadline.expired() {
                break;
            }
            // Reheat: restart from best known solution at full temperature.
            path.copy_from_slice(&best_path);
            current_cost = best_cost;
        }

        Ok(Solution {
            path: best_path,
            cost: best_cost as u64,
            elapsed: started_at.elapsed(),
        })
    }
}

fn estimate_initial_temperature(
    m: &TspMatrix,
    path: &[usize],
    tau: f64,
    rng: &mut impl Rng,
) -> f64 {
    let n = path.len();
    if n < 2 {
        return 1.0;
    }
    const SAMPLES: usize = 100;
    let mut sum_abs = 0.0;
    for _ in 0..SAMPLES {
        let (i, j) = random_swap_pair(n, rng);
        sum_abs += swap_delta(m, path, i, j).unsigned_abs() as f64;
    }
    let avg = sum_abs / SAMPLES as f64;
    if avg == 0.0 || tau <= 0.0 || tau >= 1.0 {
        1.0
    } else {
        -avg / tau.ln()
    }
}
