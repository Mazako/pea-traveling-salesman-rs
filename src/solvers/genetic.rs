//! Generational genetic algorithm for (A)TSP.
//!
//! Pipeline each generation:
//!   1. Rank-based selection (without replacement, pressure = 1.5) picks
//!      ⌈0.75·pop⌉ parents.
//!   2. Mutation phase: with probability `mutation_factor`, perform
//!      ⌈0.125·pop⌉ in-place random swaps scattered across the parent pool.
//!   3. Crossover phase: produce ⌈parents·crossing_factor⌉ children via OX
//!      or PMX from random parent pairs.
//!   4. Build next generation = parents ++ unique children (genotype dedup)
//!      ++ random tours to fill to `population_size`.
//!
//! Stops at `deadline`; returns the best tour seen so far.

use std::collections::HashSet;
use std::time::Instant;

use rand::Rng;
use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::matrix::TspMatrix;
use crate::neighborhood::{random_swap_pair, swap_delta};
use crate::solution::{Deadline, SolveResult, Solution};
use crate::solvers::Solver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossoverMode {
    Ox,
    Pmx,
}

#[derive(Clone, Debug)]
pub struct GeneticAlgorithm {
    pub population_size: usize,
    pub crossover: CrossoverMode,
    pub crossing_factor: f64,
    pub mutation_factor: f64,
}

impl Default for GeneticAlgorithm {
    fn default() -> Self {
        Self {
            population_size: 100,
            crossover: CrossoverMode::Ox,
            crossing_factor: 0.8,
            mutation_factor: 0.01,
        }
    }
}

const SELECTION_PRESSURE: f64 = 1.5;
const PARENTS_FRACTION: f64 = 0.75;
const MUTATION_POP_FRACTION: f64 = 0.125;

#[derive(Clone)]
struct Individual {
    path: Vec<usize>,
    cost: u64,
}

impl Solver for GeneticAlgorithm {
    fn name(&self) -> &'static str {
        "Genetic Algorithm"
    }

    fn solve(&self, m: &TspMatrix, deadline: Deadline) -> SolveResult {
        let started_at = Instant::now();
        let n = m.n();
        let mut rng = thread_rng();

        let pop_size = self.population_size.max(4);
        if n < 2 {
            return Ok(Solution {
                path: (0..n).collect(),
                cost: 0,
                elapsed: started_at.elapsed(),
            });
        }

        let parents_size =
            ((pop_size as f64 * PARENTS_FRACTION).round() as usize).max(2).min(pop_size);
        let mutation_count =
            ((pop_size as f64 * MUTATION_POP_FRACTION).round() as usize).max(1);
        let crossing_count =
            (parents_size as f64 * self.crossing_factor).round() as usize;

        let mut population = random_population(pop_size, m, &mut rng, &deadline);
        population.sort_by_key(|ind| ind.cost);
        let mut best = population[0].clone();

        'generations: loop {
            if deadline.expired() {
                break;
            }

            let mut parents =
                rank_based_selection(&population, parents_size, &mut rng);

            if rng.r#gen::<f64>() < self.mutation_factor {
                for _ in 0..mutation_count {
                    mutate_in_place(&mut parents, m, &mut rng);
                }
            }

            let mut children: Vec<Individual> = Vec::with_capacity(crossing_count);
            for i in 0..crossing_count {
                if parents.len() < 2 {
                    break;
                }
                if i & 0x1F == 0 && deadline.expired() {
                    break 'generations;
                }
                let (ai, bi) = random_swap_pair(parents.len(), &mut rng);
                let child = match self.crossover {
                    CrossoverMode::Ox => {
                        order_crossover(&parents[ai], &parents[bi], m, &mut rng)
                    }
                    CrossoverMode::Pmx => partially_matched_crossover(
                        &parents[ai],
                        &parents[bi],
                        m,
                        &mut rng,
                    ),
                };
                children.push(child);
            }
            if deadline.expired() {
                break;
            }
            children.sort_by_key(|ind| ind.cost);

            let mut seen: HashSet<Vec<usize>> =
                parents.iter().map(|ind| ind.path.clone()).collect();
            let mut next_gen = parents;
            for child in children {
                if next_gen.len() >= pop_size {
                    break;
                }
                if seen.insert(child.path.clone()) {
                    next_gen.push(child);
                }
            }
            let mut fill_guard = 0u32;
            while next_gen.len() < pop_size {
                if deadline.expired() {
                    break 'generations;
                }
                let ind = random_individual(m, &mut rng);
                if seen.insert(ind.path.clone()) {
                    next_gen.push(ind);
                }
                fill_guard += 1;
                if fill_guard > (pop_size as u32).saturating_mul(8) {
                    // Genotype space saturated — accept whatever we have.
                    break;
                }
            }

            next_gen.sort_by_key(|ind| ind.cost);
            if next_gen[0].cost < best.cost {
                best = next_gen[0].clone();
            }
            population = next_gen;
        }

        Ok(Solution {
            path: best.path,
            cost: best.cost,
            elapsed: started_at.elapsed(),
        })
    }
}

fn random_population(
    size: usize,
    m: &TspMatrix,
    rng: &mut impl Rng,
    deadline: &Deadline,
) -> Vec<Individual> {
    let mut out = Vec::with_capacity(size);
    for i in 0..size {
        if i & 0xF == 0 && deadline.expired() && !out.is_empty() {
            break;
        }
        out.push(random_individual(m, rng));
    }
    if out.is_empty() {
        out.push(random_individual(m, rng));
    }
    out
}

fn random_individual(m: &TspMatrix, rng: &mut impl Rng) -> Individual {
    let mut path: Vec<usize> = (0..m.n()).collect();
    path.shuffle(rng);
    let cost = m.tour_cost(&path);
    Individual { path, cost }
}

/// Rank-based selection without replacement. Faithful port of the C++ loop:
/// builds a descending CDF, picks `size` individuals by walking j from the
/// bottom up until cdf[j] ≥ r, then marks cdf[j] = -1 so it can't be
/// re-picked. Falls back to the last valid index encountered if everything
/// has already been chosen.
fn rank_based_selection(
    population: &[Individual],
    size: usize,
    rng: &mut impl Rng,
) -> Vec<Individual> {
    let n = population.len();
    let n_f = n as f64;
    let mut cdf = Vec::with_capacity(n);
    let mut running = 1.0;
    let denom = (n_f * (n_f - 1.0)).max(1.0);
    for i in 0..n {
        let rank = (n - i - 1) as f64;
        let p = (2.0 - SELECTION_PRESSURE) / n_f
            + (2.0 * rank * (SELECTION_PRESSURE - 1.0)) / denom;
        cdf.push(running);
        running -= p;
    }

    let mut parents = Vec::with_capacity(size);
    for _ in 0..size {
        let r: f64 = rng.r#gen();
        let mut j: isize = (n as isize) - 1;
        let mut last_good = j;
        while j >= 0 && cdf[j as usize] < r {
            if cdf[j as usize] >= 0.0 {
                last_good = j;
            }
            j -= 1;
        }
        let idx = if j < 0 {
            last_good.max(0) as usize
        } else {
            cdf[j as usize] = -1.0;
            j as usize
        };
        parents.push(population[idx].clone());
    }
    parents
}

/// Swap two random positions in a random parent, updating its cost in O(1)
/// via `swap_delta`.
fn mutate_in_place(parents: &mut [Individual], m: &TspMatrix, rng: &mut impl Rng) {
    if parents.is_empty() {
        return;
    }
    let idx = rng.gen_range(0..parents.len());
    let n = parents[idx].path.len();
    if n < 2 {
        return;
    }
    let (i, j) = random_swap_pair(n, rng);
    let delta = swap_delta(m, &parents[idx].path, i, j);
    parents[idx].path.swap(i, j);
    parents[idx].cost = (parents[idx].cost as i64 + delta) as u64;
}

/// Order crossover (OX): copy parent1's segment [a..=b] into the child,
/// then fill remaining slots from parent2 in cyclic order starting after b,
/// skipping cities already placed.
fn order_crossover(
    p1: &Individual,
    p2: &Individual,
    m: &TspMatrix,
    rng: &mut impl Rng,
) -> Individual {
    let n = p1.path.len();
    let (x, y) = random_swap_pair(n, rng);
    let (a, b) = if x < y { (x, y) } else { (y, x) };

    let mut new_path = vec![0usize; n];
    let mut been = vec![false; n];
    for i in a..=b {
        new_path[i] = p1.path[i];
        been[p1.path[i]] = true;
    }

    let mut ptr = (b + 1) % n;
    let mut next = ptr;
    while next != a {
        let city = p2.path[ptr];
        if !been[city] {
            new_path[next] = city;
            next = (next + 1) % n;
        }
        ptr = (ptr + 1) % n;
    }

    let cost = m.tour_cost(&new_path);
    Individual { path: new_path, cost }
}

/// Partially matched crossover (PMX). Copies parent1's segment, records
/// parent1[i] ↦ parent2[i] for i in that segment, then places parent2's
/// out-of-segment cities; conflicts resolve by following the mapping chain.
fn partially_matched_crossover(
    p1: &Individual,
    p2: &Individual,
    m: &TspMatrix,
    rng: &mut impl Rng,
) -> Individual {
    let n = p1.path.len();
    let (x, y) = random_swap_pair(n, rng);
    let (a, b) = if x < y { (x, y) } else { (y, x) };

    let mut new_path = vec![0usize; n];
    let mut been = vec![false; n];
    let mut map: Vec<Option<usize>> = vec![None; n];

    for i in a..=b {
        new_path[i] = p1.path[i];
        been[p1.path[i]] = true;
        map[p1.path[i]] = Some(p2.path[i]);
    }

    for i in 0..n {
        if i >= a && i <= b {
            continue;
        }
        let mut element = p2.path[i];
        let mut guard = 0;
        while been[element] {
            element = match map[element] {
                Some(next) => next,
                None => break,
            };
            guard += 1;
            if guard > n {
                // Pathological cyclic chain: fall back to the first unused city
                // so we still emit a valid permutation.
                if let Some(unused) = (0..n).find(|&c| !been[c]) {
                    element = unused;
                }
                break;
            }
        }
        new_path[i] = element;
        been[element] = true;
    }

    let cost = m.tour_cost(&new_path);
    Individual { path: new_path, cost }
}
