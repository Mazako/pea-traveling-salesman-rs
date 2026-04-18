use std::time::Duration;

use rand::SeedableRng;
use rand::rngs::StdRng;

use pea_traveling_salesman_rs::io::read_from_file;
use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::solution::Deadline;
use pea_traveling_salesman_rs::solvers::Solver;
use pea_traveling_salesman_rs::solvers::simulated_annealing::InitialTour;
use pea_traveling_salesman_rs::solvers::tabu_search::TabuSearch;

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
    let m = TspMatrix::random_with(10, &mut StdRng::seed_from_u64(2));
    let ts = TabuSearch::default();
    let sol = ts.solve(&m, Deadline::after(Duration::from_secs(2))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
}

#[test]
fn handles_two_vertex_instance() {
    let m = TspMatrix::new(2, vec![0, 7, 3, 0]);
    let ts = TabuSearch::default();
    let sol = ts.solve(&m, Deadline::after(Duration::from_millis(50))).unwrap();
    assert_eq!(sol.path.len(), 2);
    assert_eq!(sol.cost, 10);
}

#[test]
fn finds_known_optimum_on_tsp_6_1() {
    // Optimum is 132. Tabu on n=6 should find it within seconds.
    let m = read_from_file("graphs/tsp_6_1.txt").unwrap();
    let ts = TabuSearch::default();
    let sol = ts.solve(&m, Deadline::after(Duration::from_secs(5))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
    assert_eq!(sol.cost, 132, "Tabu failed to find optimum on tsp_6_1");
}

#[test]
fn random_initial_also_works() {
    let m = read_from_file("graphs/tsp_10.txt").unwrap();
    let ts = TabuSearch {
        initial: InitialTour::Random,
        ..TabuSearch::default()
    };
    let sol = ts.solve(&m, Deadline::after(Duration::from_secs(5))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
    assert!(sol.cost <= 280, "tabu from random init produced cost {}", sol.cost);
}

#[test]
fn respects_deadline() {
    let m = read_from_file("graphs/tsp_15.txt").unwrap();
    let ts = TabuSearch::default();
    let sol = ts.solve(&m, Deadline::after(Duration::from_millis(200))).unwrap();
    assert_valid_tour(&m, &sol.path, sol.cost);
}
