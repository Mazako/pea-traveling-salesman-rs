use std::time::Duration;

use rand::SeedableRng;
use rand::rngs::StdRng;

use pea_traveling_salesman_rs::io::read_from_file;
use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::solution::Deadline;
use pea_traveling_salesman_rs::solvers::Solver;
use pea_traveling_salesman_rs::heuristics::InitialTour;
use pea_traveling_salesman_rs::solvers::simulated_annealing::SimulatedAnnealing;

fn assert_valid_tour(m: &TspMatrix, path: &[usize], reported: u64) {
    assert_eq!(path.len(), m.n());
    let mut seen = vec![false; m.n()];
    for &v in path {
        assert!(v < m.n());
        assert!(!seen[v]);
        seen[v] = true;
    }
    assert_eq!(m.tour_cost(path), reported);
}

#[test]
fn returns_valid_tour_on_random_instance() {
    let m = TspMatrix::random_with(10, &mut StdRng::seed_from_u64(11));
    let sa = SimulatedAnnealing::default();
    let sol = sa.solve(&m, Deadline::after(Duration::from_secs(2))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
}

#[test]
fn handles_two_vertex_instance() {
    let m = TspMatrix::new(2, vec![0, 7, 3, 0]);
    let sa = SimulatedAnnealing::default();
    let sol = sa.solve(&m, Deadline::after(Duration::from_millis(100))).unwrap();
    assert_eq!(sol.path.len(), 2);
    assert_eq!(sol.cost, 10);
}

#[test]
fn finds_known_optimum_on_tsp_6_1() {
    // Optimum is 132. SA on n=6 with default params should hit it easily.
    let m = read_from_file("graphs/tsp_6_1.txt").unwrap();
    let sa = SimulatedAnnealing::default();
    let sol = sa.solve(&m, Deadline::after(Duration::from_secs(5))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
    assert_eq!(sol.cost, 132, "SA failed to find optimum on tsp_6_1");
}

#[test]
fn random_initial_also_works() {
    let m = read_from_file("graphs/tsp_10.txt").unwrap();
    let sa = SimulatedAnnealing {
        initial: InitialTour::Random,
        ..SimulatedAnnealing::default()
    };
    let sol = sa.solve(&m, Deadline::after(Duration::from_secs(5))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
    // Optimum is 212; SA should at least be in the ballpark.
    assert!(sol.cost <= 300, "SA from random init produced cost {}", sol.cost);
}

#[test]
fn respects_deadline() {
    // tsp_15: n=15, default params give a long run. Cap at 200ms — must
    // still return *some* valid tour without panicking.
    let m = read_from_file("graphs/tsp_15.txt").unwrap();
    let sa = SimulatedAnnealing::default();
    let sol = sa.solve(&m, Deadline::after(Duration::from_millis(200))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
}
