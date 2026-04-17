use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::time::Instant;

use super::Solver;
use crate::matrix::TspMatrix;
use crate::solution::{Deadline, SolveError, SolveResult, Solution};

#[derive(Clone, Copy, Debug)]
pub enum BranchMode {
    Dfs,
    LowCost,
}

pub struct BranchAndBound(pub BranchMode);

/// Sentinel for forbidden transitions in a reduced matrix.
/// Uses u64::MAX so arithmetic with valid cells can't collide.
const BLOCKED: u64 = u64::MAX;

#[derive(Clone)]
struct Node {
    matrix: Vec<u64>,
    lower_bound: u64,
    path: Vec<usize>,
}

impl Solver for BranchAndBound {
    fn name(&self) -> &'static str {
        match self.0 {
            BranchMode::Dfs => "B&B (DFS)",
            BranchMode::LowCost => "B&B (low-cost)",
        }
    }

    fn solve(&self, matrix: &TspMatrix, deadline: Deadline) -> SolveResult {
        match self.0 {
            BranchMode::Dfs => solve_generic::<StackFrontier>(matrix, deadline),
            BranchMode::LowCost => solve_generic::<HeapFrontier>(matrix, deadline),
        }
    }
}

trait Frontier {
    fn new() -> Self;
    fn push(&mut self, node: Node);
    fn pop(&mut self) -> Option<Node>;
}

struct StackFrontier(Vec<Node>);

impl Frontier for StackFrontier {
    fn new() -> Self {
        Self(Vec::new())
    }
    fn push(&mut self, node: Node) {
        self.0.push(node);
    }
    fn pop(&mut self) -> Option<Node> {
        self.0.pop()
    }
}

/// Wrapper so `BinaryHeap` (max-heap) produces the lowest-bound node first.
struct HeapNode(Node);

impl PartialEq for HeapNode {
    fn eq(&self, other: &Self) -> bool {
        self.0.lower_bound == other.0.lower_bound
    }
}
impl Eq for HeapNode {}
impl PartialOrd for HeapNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for HeapNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.lower_bound.cmp(&self.0.lower_bound)
    }
}

struct HeapFrontier(BinaryHeap<HeapNode>);

impl Frontier for HeapFrontier {
    fn new() -> Self {
        Self(BinaryHeap::new())
    }
    fn push(&mut self, node: Node) {
        self.0.push(HeapNode(node));
    }
    fn pop(&mut self) -> Option<Node> {
        self.0.pop().map(|h| h.0)
    }
}

fn solve_generic<F: Frontier>(matrix: &TspMatrix, deadline: Deadline) -> SolveResult {
    let start = Instant::now();
    let n = matrix.n();

    if n <= 1 {
        return Ok(Solution {
            path: (0..n).collect(),
            cost: 0,
            elapsed: start.elapsed(),
        });
    }

    // Build the initial reduced matrix: diagonal is blocked, everything else copied.
    let mut initial = vec![BLOCKED; n * n];
    for i in 0..n {
        for j in 0..n {
            if i != j {
                initial[i * n + j] = matrix.cost(i, j);
            }
        }
    }
    let root_bound = reduce(n, &mut initial);
    let root = Node {
        matrix: initial,
        lower_bound: root_bound,
        path: vec![0],
    };

    let mut frontier = F::new();
    frontier.push(root);

    let mut best: Option<(Vec<usize>, u64)> = None;

    while let Some(current) = frontier.pop() {
        if deadline.expired() {
            return best
                .map(|(path, cost)| Solution {
                    path,
                    cost,
                    elapsed: start.elapsed(),
                })
                .ok_or(SolveError::Timeout);
        }

        if let Some((_, ub)) = &best {
            if current.lower_bound >= *ub {
                continue;
            }
        }

        let last = *current.path.last().unwrap();

        for next in 1..n {
            if current.path.contains(&next) {
                continue;
            }
            let step_cost = current.matrix[last * n + next];
            if step_cost == BLOCKED {
                continue;
            }

            let mut child_matrix = current.matrix.clone();
            block_edge(n, &mut child_matrix, last, next);
            let reduction = reduce(n, &mut child_matrix);
            let child_bound = current.lower_bound + step_cost + reduction;

            if let Some((_, ub)) = &best {
                if child_bound >= *ub {
                    continue;
                }
            }

            let mut child_path = current.path.clone();
            child_path.push(next);

            if child_path.len() == n {
                match &best {
                    Some((_, ub)) if child_bound >= *ub => {}
                    _ => best = Some((child_path, child_bound)),
                }
            } else {
                frontier.push(Node {
                    matrix: child_matrix,
                    lower_bound: child_bound,
                    path: child_path,
                });
            }
        }
    }

    match best {
        Some((path, cost)) => Ok(Solution {
            path,
            cost,
            elapsed: start.elapsed(),
        }),
        None => Err(SolveError::Timeout),
    }
}

/// Mask out row `from`, column `to`, and the (to, 0) return edge.
fn block_edge(n: usize, matrix: &mut [u64], from: usize, to: usize) {
    for k in 0..n {
        matrix[from * n + k] = BLOCKED;
        matrix[k * n + to] = BLOCKED;
    }
    matrix[to * n] = BLOCKED;
}

/// Reduce all rows then all columns, returning the accumulated reduction cost.
fn reduce(n: usize, matrix: &mut [u64]) -> u64 {
    let mut total: u64 = 0;

    for i in 0..n {
        let row = &mut matrix[i * n..(i + 1) * n];
        if let Some(min) = row.iter().copied().filter(|&v| v != BLOCKED).min() {
            if min > 0 {
                total += min;
                for v in row.iter_mut() {
                    if *v != BLOCKED {
                        *v -= min;
                    }
                }
            }
        }
    }

    for j in 0..n {
        let min = (0..n)
            .map(|i| matrix[i * n + j])
            .filter(|&v| v != BLOCKED)
            .min();
        if let Some(min) = min {
            if min > 0 {
                total += min;
                for i in 0..n {
                    let cell = &mut matrix[i * n + j];
                    if *cell != BLOCKED {
                        *cell -= min;
                    }
                }
            }
        }
    }

    total
}
