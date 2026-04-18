//! Nearest-neighbor heuristic. From a chosen start vertex, repeatedly walk
//! to the cheapest unvisited city. O(n²) — fast and good enough as an
//! initial solution for SA/Tabu.

use std::time::Instant;

use rand::Rng;
use rand::thread_rng;

use crate::heuristics::{Heuristic, Start};
use crate::matrix::TspMatrix;
use crate::solution::Solution;

pub struct Greedy;

impl Heuristic for Greedy {
    fn name(&self) -> &'static str {
        "Greedy"
    }

    fn run(&self, m: &TspMatrix, start: Start) -> Solution {
        let n = m.n();
        let start_vertex = match start {
            Start::Vertex(v) => v.min(n - 1),
            Start::Random => thread_rng().gen_range(0..n),
        };
        nearest_neighbor(m, start_vertex)
    }
}

fn nearest_neighbor(m: &TspMatrix, start: usize) -> Solution {
    let started_at = Instant::now();
    let n = m.n();
    let mut path = Vec::with_capacity(n);
    let mut visited = vec![false; n];
    path.push(start);
    visited[start] = true;
    let mut current = start;
    let mut cost: u64 = 0;

    for _ in 1..n {
        let mut best_next = usize::MAX;
        let mut best_cost = u64::MAX;
        for j in 0..n {
            if !visited[j] {
                let c = m.cost(current, j);
                if c < best_cost {
                    best_cost = c;
                    best_next = j;
                }
            }
        }
        path.push(best_next);
        visited[best_next] = true;
        cost += best_cost;
        current = best_next;
    }
    cost += m.cost(current, start);

    Solution {
        path,
        cost,
        elapsed: started_at.elapsed(),
    }
}
