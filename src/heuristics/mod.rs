//! Construction heuristics: produce a feasible tour quickly. Used to seed
//! local-search algorithms (SA, Tabu) when a non-random initial tour is
//! preferred.

pub mod greedy;

use crate::matrix::TspMatrix;
use crate::solution::Solution;

/// Where to begin building the tour.
#[derive(Clone, Copy, Debug)]
pub enum Start {
    Random,
    Vertex(usize),
}

/// Initial solution strategy for local-search algorithms (SA, Tabu, GA).
#[derive(Clone, Copy, Debug)]
pub enum InitialTour {
    Greedy,
    Random,
}

pub trait Heuristic {
    fn name(&self) -> &'static str;
    fn run(&self, matrix: &TspMatrix, start: Start) -> Solution;
}
