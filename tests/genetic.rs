use std::time::Duration;

use rand::SeedableRng;
use rand::rngs::StdRng;

use pea_traveling_salesman_rs::io::read_from_file;
use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::solution::Deadline;
use pea_traveling_salesman_rs::solvers::Solver;
use pea_traveling_salesman_rs::solvers::genetic::{CrossoverMode, GeneticAlgorithm};

fn assert_valid_tour(m: &TspMatrix, path: &[usize], reported: u64) {
    assert_eq!(path.len(), m.n(), "path length mismatch");
    let mut seen = vec![false; m.n()];
    for &v in path {
        assert!(v < m.n(), "vertex {v} out of range");
        assert!(!seen[v], "vertex {v} visited twice");
        seen[v] = true;
    }
    assert_eq!(m.tour_cost(path), reported, "reported cost disagrees");
}

#[test]
fn returns_valid_tour_on_random_instance() {
    let m = TspMatrix::random_with(10, &mut StdRng::seed_from_u64(17));
    let ga = GeneticAlgorithm::default();
    let sol = ga.solve(&m, Deadline::after(Duration::from_secs(2))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
}

#[test]
fn handles_two_vertex_instance() {
    let m = TspMatrix::new(2, vec![0, 7, 3, 0]);
    let ga = GeneticAlgorithm::default();
    let sol = ga.solve(&m, Deadline::after(Duration::from_millis(100))).unwrap();
    assert_eq!(sol.path.len(), 2);
    assert_eq!(sol.cost, 10);
}

#[test]
fn ox_finds_optimum_on_tsp_6_1() {
    let m = read_from_file("graphs/tsp_6_1.txt").unwrap();
    let ga = GeneticAlgorithm {
        crossover: CrossoverMode::Ox,
        ..GeneticAlgorithm::default()
    };
    let sol = ga.solve(&m, Deadline::after(Duration::from_secs(5))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
    assert_eq!(sol.cost, 132, "OX GA failed to find optimum on tsp_6_1");
}

#[test]
fn pmx_finds_optimum_on_tsp_6_1() {
    let m = read_from_file("graphs/tsp_6_1.txt").unwrap();
    let ga = GeneticAlgorithm {
        crossover: CrossoverMode::Pmx,
        ..GeneticAlgorithm::default()
    };
    let sol = ga.solve(&m, Deadline::after(Duration::from_secs(5))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
    assert_eq!(sol.cost, 132, "PMX GA failed to find optimum on tsp_6_1");
}

#[test]
fn respects_deadline() {
    let m = read_from_file("graphs/tsp_15.txt").unwrap();
    let ga = GeneticAlgorithm::default();
    let sol = ga.solve(&m, Deadline::after(Duration::from_millis(200))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
}

#[test]
fn stops_close_to_deadline_on_large_instance() {
    // ftv170 (n=171) is big enough that a naive GA could blow past a short
    // deadline by seconds. Verify we stop within a reasonable slack.
    let m = read_from_file("graphs/ftv170.atsp").unwrap();
    let ga = GeneticAlgorithm::default();
    let start = std::time::Instant::now();
    let sol = ga.solve(&m, Deadline::after(Duration::from_millis(500))).unwrap();
    let elapsed = start.elapsed();
    assert_valid_tour(&m, &sol.path, sol.cost);
    assert!(
        elapsed < Duration::from_millis(1500),
        "GA ran for {elapsed:?}, expected <1.5s on a 500ms deadline"
    );
}

#[test]
fn improves_over_random() {
    // Sanity: GA output should be meaningfully better than a single random tour.
    let m = read_from_file("graphs/tsp_10.txt").unwrap();
    let ga = GeneticAlgorithm::default();
    let sol = ga.solve(&m, Deadline::after(Duration::from_secs(3))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
    // tsp_10 optimum is 212; GA with 3s should easily beat 400.
    assert!(sol.cost <= 400, "GA produced cost {}, expected <=400", sol.cost);
}

#[test]
fn with_mutation_factor_one_still_produces_valid_tours() {
    // mutation_factor=1.0 means every generation triggers the mutation phase.
    let m = read_from_file("graphs/tsp_6_1.txt").unwrap();
    let ga = GeneticAlgorithm {
        mutation_factor: 1.0,
        ..GeneticAlgorithm::default()
    };
    let sol = ga.solve(&m, Deadline::after(Duration::from_secs(2))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
}
