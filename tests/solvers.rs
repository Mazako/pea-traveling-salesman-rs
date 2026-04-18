//! Integration tests: cross-check that all solvers find the same optimum.
//!
//! Held-Karp and Brute Force are both exact, so any disagreement points to a
//! bug. We exercise them on the bundled graph files (with known optimal costs)
//! and on seeded random instances.

use std::time::Duration;

use rand::SeedableRng;
use rand::rngs::StdRng;

use pea_traveling_salesman_rs::io::read_from_file;
use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::solution::{Deadline, Solution};
use pea_traveling_salesman_rs::solvers::Solver;
use pea_traveling_salesman_rs::solvers::branch_and_bound::{BranchAndBound, BranchMode};
use pea_traveling_salesman_rs::solvers::brute_force::BruteForce;
use pea_traveling_salesman_rs::solvers::held_karp::HeldKarp;

const TIMEOUT: Duration = Duration::from_secs(30);

fn solve(solver: &dyn Solver, m: &TspMatrix) -> Solution {
    solver
        .solve(m, Deadline::after(TIMEOUT))
        .unwrap_or_else(|_| panic!("{} timed out", solver.name()))
}

/// Verifies the returned path is a valid Hamiltonian tour and that its
/// reported cost matches what the matrix calculates from scratch.
fn assert_valid_solution(m: &TspMatrix, sol: &Solution) {
    assert_eq!(sol.path.len(), m.n(), "path must visit every vertex");
    let mut seen = vec![false; m.n()];
    for &v in &sol.path {
        assert!(v < m.n(), "vertex out of range: {v}");
        assert!(!seen[v], "vertex visited twice: {v}");
        seen[v] = true;
    }
    assert_eq!(
        m.tour_cost(&sol.path),
        sol.cost,
        "reported cost disagrees with recomputed cost"
    );
}

fn all_solvers() -> Vec<Box<dyn Solver>> {
    vec![
        Box::new(BruteForce),
        Box::new(HeldKarp),
        Box::new(BranchAndBound(BranchMode::LowCost)),
        Box::new(BranchAndBound(BranchMode::Dfs)),
    ]
}

fn fast_solvers() -> Vec<Box<dyn Solver>> {
    // Without brute force — for graphs where BF is too slow.
    vec![
        Box::new(HeldKarp),
        Box::new(BranchAndBound(BranchMode::LowCost)),
        Box::new(BranchAndBound(BranchMode::Dfs)),
    ]
}

#[test]
fn known_optimum_tsp_6_1() {
    let m = read_from_file("graphs/tsp_6_1.txt").unwrap();
    for s in all_solvers() {
        let sol = solve(&*s, &m);
        assert_valid_solution(&m, &sol);
        assert_eq!(sol.cost, 132, "{} found wrong optimum", s.name());
    }
}

#[test]
fn known_optimum_tsp_10() {
    let m = read_from_file("graphs/tsp_10.txt").unwrap();
    for s in all_solvers() {
        let sol = solve(&*s, &m);
        assert_valid_solution(&m, &sol);
        assert_eq!(sol.cost, 212, "{} found wrong optimum", s.name());
    }
}

#[test]
fn known_optimum_tsp_15() {
    // Brute force on n=15 takes ~2 minutes — skip BF here.
    let m = read_from_file("graphs/tsp_15.txt").unwrap();
    for s in fast_solvers() {
        let sol = solve(&*s, &m);
        assert_valid_solution(&m, &sol);
        assert_eq!(sol.cost, 291, "{} found wrong optimum", s.name());
    }
}

#[test]
fn all_solvers_agree_on_random_small_instance() {
    // Seeded RNG so failures are reproducible.
    let mut rng = StdRng::seed_from_u64(0xC0FFEE);
    let m = TspMatrix::random_with(8, &mut rng);

    let solvers = all_solvers();
    let mut iter = solvers.iter();
    let first = iter.next().unwrap();
    let baseline = solve(&**first, &m);
    assert_valid_solution(&m, &baseline);

    for s in iter {
        let sol = solve(&**s, &m);
        assert_valid_solution(&m, &sol);
        assert_eq!(
            sol.cost,
            baseline.cost,
            "{} disagrees with {}",
            s.name(),
            first.name()
        );
    }
}

#[test]
fn solvers_agree_across_many_random_seeds() {
    // Cross-check on a handful of small instances. Skip BF (only HK + B&B).
    for seed in [1u64, 2, 3, 5, 8, 13] {
        let mut rng = StdRng::seed_from_u64(seed);
        let m = TspMatrix::random_with(7, &mut rng);

        let solvers = fast_solvers();
        let baseline = solve(&*solvers[0], &m);
        assert_valid_solution(&m, &baseline);

        for s in solvers.iter().skip(1) {
            let sol = solve(&**s, &m);
            assert_valid_solution(&m, &sol);
            assert_eq!(
                sol.cost,
                baseline.cost,
                "seed {seed}: {} disagrees with {}",
                s.name(),
                solvers[0].name()
            );
        }
    }
}

#[test]
fn handles_trivial_two_vertex_instance() {
    // 0 -> 1 -> 0 is the only tour. Any cost > 0 should work.
    let m = TspMatrix::new(2, vec![0, 7, 3, 0]);
    for s in all_solvers() {
        let sol = solve(&*s, &m);
        assert_valid_solution(&m, &sol);
        assert_eq!(sol.cost, 10, "{} found wrong cost on n=2", s.name());
    }
}
