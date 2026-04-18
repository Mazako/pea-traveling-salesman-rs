use std::time::Duration;

use pea_traveling_salesman_rs::bench::run_batch;
use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::solution::{Deadline, SolveError, SolveResult, Solution};
use pea_traveling_salesman_rs::solvers::Solver;

struct AlwaysOk(Duration);
impl Solver for AlwaysOk {
    fn name(&self) -> &'static str {
        "fake-ok"
    }
    fn solve(&self, m: &TspMatrix, _: Deadline) -> SolveResult {
        Ok(Solution {
            path: (0..m.n()).collect(),
            cost: 0,
            elapsed: self.0,
        })
    }
}

struct AlwaysTimeout;
impl Solver for AlwaysTimeout {
    fn name(&self) -> &'static str {
        "fake-timeout"
    }
    fn solve(&self, _: &TspMatrix, _: Deadline) -> SolveResult {
        Err(SolveError::Timeout)
    }
}

fn three_matrices() -> Vec<TspMatrix> {
    (0..3).map(|_| TspMatrix::new(2, vec![0, 1, 1, 0])).collect()
}

#[test]
fn full_success_gives_full_rate_and_avg() {
    let solver = AlwaysOk(Duration::from_millis(10));
    let s = run_batch(&solver, &three_matrices(), Duration::from_secs(1));
    assert_eq!(s.total_runs, 3);
    assert_eq!(s.successes, 3);
    assert_eq!(s.success_rate(), 1.0);
    assert!((s.avg_ns.unwrap() - 10_000_000.0).abs() < 1.0);
}

#[test]
fn all_timeouts_give_zero_rate() {
    let s = run_batch(&AlwaysTimeout, &three_matrices(), Duration::from_secs(1));
    assert_eq!(s.successes, 0);
    assert!(s.avg_ns.is_none());
    assert_eq!(s.success_rate(), 0.0);
}

#[test]
fn empty_input_gives_zero_rate() {
    let s = run_batch(&AlwaysTimeout, &[], Duration::from_secs(1));
    assert_eq!(s.total_runs, 0);
    assert_eq!(s.success_rate(), 0.0);
}
