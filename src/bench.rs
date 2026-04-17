use std::fmt;
use std::time::Duration;

use crate::matrix::TspMatrix;
use crate::solution::Deadline;
use crate::solvers::Solver;

pub struct BatchSummary {
    pub total_runs: usize,
    pub successes: usize,
    pub avg_ns: Option<f64>,
    pub std_ns: f64,
}

impl BatchSummary {
    pub fn success_rate(&self) -> f64 {
        if self.total_runs == 0 {
            0.0
        } else {
            self.successes as f64 / self.total_runs as f64
        }
    }
}

impl fmt::Display for BatchSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let avg_ms = self
            .avg_ns
            .map(|ns| ns / 1_000_000.0)
            .unwrap_or(f64::NAN);
        write!(
            f,
            "Ilosc instancji: {}\tSredni czas: {:.6} ms\tOdchylenie standardowe: {:.6} ms\tSukcesow: {:.3}",
            self.total_runs,
            avg_ms,
            self.std_ns / 1_000_000.0,
            self.success_rate()
        )
    }
}

pub fn run_batch<S: Solver + ?Sized>(
    solver: &S,
    matrices: &[TspMatrix],
    limit: Duration,
) -> BatchSummary {
    let times_ns: Vec<f64> = matrices
        .iter()
        .map(|m| {
            solver
                .solve(m, Deadline::after(limit))
                .ok()
                .map(|s| s.elapsed.as_nanos() as f64)
                .unwrap_or(0.0)
        })
        .collect();

    let successes = times_ns.iter().filter(|&&t| t > 0.0).count();
    let total_runs = matrices.len();

    let avg_ns = if successes == 0 {
        None
    } else {
        let sum: f64 = times_ns.iter().filter(|&&t| t > 0.0).sum();
        Some(sum / successes as f64)
    };

    // Matches the C++ variance formula: every run contributes (time - avg)^2,
    // failures counted as 0, divided by (n - 1).
    let std_ns = if total_runs > 1 {
        let avg = avg_ns.unwrap_or(0.0);
        let ss: f64 = times_ns.iter().map(|t| (t - avg).powi(2)).sum();
        (ss / (total_runs - 1) as f64).sqrt()
    } else {
        0.0
    };

    BatchSummary {
        total_runs,
        successes,
        avg_ns,
        std_ns,
    }
}
