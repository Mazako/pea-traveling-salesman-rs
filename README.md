# PEA – Traveling Salesman Problem (Rust)

Rust port of the PEA coursework (Politechnika Wrocławska).  
Asymmetric TSP with an interactive TUI menu.

## Algorithms

| Algorithm | Module | Exact? |
|---|---|---|
| Brute Force (Heap) | `solvers::brute_force` | yes |
| Held-Karp (DP bitmask) | `solvers::held_karp` | yes |
| Branch & Bound (DFS / low-cost) | `solvers::branch_and_bound` | yes |
| Greedy (nearest neighbor) | `heuristics::greedy` | no |
| Simulated Annealing | `solvers::simulated_annealing` | no |
| Tabu Search | `solvers::tabu_search` | no |
| Genetic Algorithm (OX / PMX) | `solvers::genetic` | no |

## File formats

| Extension | Format |
|---|---|
| `.txt` | plain matrix: size n, then n×n integers |
| `.atsp` | TSPLIB ATSP (FULL_MATRIX / EXPLICIT) |
| `.xml` | TSPLIB XML (`<travellingSalesmanProblemInstance>`) |

## Build & run

```bash
cargo run --release
```

Requires Rust 2024 edition (`rustup default stable`).

## Tests

```bash
cargo test
```

53 integration tests in `tests/`. No `#[cfg(test)]` in `src/`.

## Default parameters

| Parameter | Value |
|---|---|
| Time limit | 120 s |
| SA tau | 0.2 |
| SA inner loop factor | 1.0 |
| SA cooling factor | 0.995 |
| Tabu max stagnation | 1000 |
| GA population size | 100 |
| GA crossover | OX |
| GA crossing factor | 0.8 |
| GA mutation factor | 0.01 |
