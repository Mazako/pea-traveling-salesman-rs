use rand::SeedableRng;
use rand::rngs::StdRng;

use pea_traveling_salesman_rs::heuristics::greedy::Greedy;
use pea_traveling_salesman_rs::heuristics::{Heuristic, Start};
use pea_traveling_salesman_rs::io::read_from_file;
use pea_traveling_salesman_rs::matrix::TspMatrix;

fn assert_valid_tour(m: &TspMatrix, path: &[usize], reported: u64) {
    assert_eq!(path.len(), m.n(), "must visit every vertex");
    let mut seen = vec![false; m.n()];
    for &v in path {
        assert!(v < m.n());
        assert!(!seen[v], "vertex {v} visited twice");
        seen[v] = true;
    }
    assert_eq!(m.tour_cost(path), reported, "reported cost mismatch");
}

#[test]
fn greedy_with_fixed_start_is_deterministic() {
    let m = TspMatrix::random_with(10, &mut StdRng::seed_from_u64(123));
    let a = Greedy.run(&m, Start::Vertex(0));
    let b = Greedy.run(&m, Start::Vertex(0));
    assert_eq!(a.path, b.path);
    assert_eq!(a.cost, b.cost);
}

#[test]
fn greedy_returns_valid_hamiltonian_tour() {
    let m = TspMatrix::random_with(15, &mut StdRng::seed_from_u64(7));
    let sol = Greedy.run(&m, Start::Vertex(3));
    assert_eq!(sol.path[0], 3);
    assert_valid_tour(&m, &sol.path, sol.cost);
}

#[test]
fn greedy_handles_two_vertex_instance() {
    let m = TspMatrix::new(2, vec![0, 7, 3, 0]);
    let sol = Greedy.run(&m, Start::Vertex(0));
    assert_eq!(sol.path, vec![0, 1]);
    assert_eq!(sol.cost, 10);
}

#[test]
fn greedy_finds_known_optimum_when_lucky() {
    // tsp_6_1 has known optimum 132. Greedy may or may not find it from
    // every start, but at least one start should be in the right ballpark.
    let m = read_from_file("graphs/tsp_6_1.txt").unwrap();
    let mut best = u64::MAX;
    for v in 0..m.n() {
        let sol = Greedy.run(&m, Start::Vertex(v));
        assert_valid_tour(&m, &sol.path, sol.cost);
        best = best.min(sol.cost);
    }
    // Optimum is 132; greedy should be within ~50% of optimum on this small instance.
    assert!(best <= 200, "greedy best from any start was {best}, expected <=200");
}
