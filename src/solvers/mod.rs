pub mod branch_and_bound;
pub mod brute_force;
pub mod genetic;
pub mod held_karp;
pub mod simulated_annealing;
pub mod tabu_search;

use crate::matrix::TspMatrix;
use crate::solution::{Deadline, SolveResult};

pub trait Solver {
    fn name(&self) -> &'static str;
    fn solve(&self, matrix: &TspMatrix, deadline: Deadline) -> SolveResult;
}
