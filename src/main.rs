mod bench;
mod io;
mod matrix;
mod solution;
mod solvers;

use std::io::{BufRead, Write, stdin, stdout};
use std::time::Duration;

use crate::matrix::TspMatrix;
use crate::solution::Deadline;
use crate::solvers::Solver;
use crate::solvers::branch_and_bound::{BranchAndBound, BranchMode};
use crate::solvers::brute_force::BruteForce;
use crate::solvers::held_karp::HeldKarp;

const FILE_MODE_LIMIT: Duration = Duration::from_millis(500_000);
const BATCH_LIMIT: Duration = Duration::from_millis(300_000);
const BATCH_BF_LIMIT: Duration = Duration::from_millis(500_000);

fn main() {
    loop {
        println!("Wybierz opcje: ");
        println!("1) Rozwiaz graf z pliku");
        println!("2) Przeprowadz testy na losowych instancjach");
        println!("3) Wyjdz");

        let Some(option) = prompt_int() else {
            println!("Nie ma takiej opcji");
            continue;
        };

        match option {
            1 => solve_from_file(),
            2 => random_test(),
            3 => break,
            _ => println!("Nie ma takiej opcji"),
        }
    }
}

fn solve_from_file() {
    print!("Podaj nazwe pliku: ");
    let _ = stdout().flush();
    let filename = read_line();

    let matrix = match io::read_from_file(&filename) {
        Ok(m) => m,
        Err(e) => {
            println!("Blad wczytywania pliku: {e}");
            return;
        }
    };

    loop {
        println!("Wybierz metode (limit 500 s)");
        println!("1) Brute force");
        println!("2) Branch and bound (low cost)");
        println!("3) Branch and bound (DFS)");
        println!("4) Programowanie dynamiczne");
        println!("5) Zakoncz testy");

        let Some(option) = prompt_int() else {
            println!("Nie ma takiej opcji");
            continue;
        };

        match option {
            1 => run_single(&BruteForce, &matrix),
            2 => run_single(&BranchAndBound(BranchMode::LowCost), &matrix),
            3 => run_single(&BranchAndBound(BranchMode::Dfs), &matrix),
            4 => run_single(&HeldKarp, &matrix),
            5 => break,
            _ => println!("Nie ma takiej opcji"),
        }
    }
}

fn run_single<S: Solver>(solver: &S, matrix: &TspMatrix) {
    match solver.solve(matrix, Deadline::after(FILE_MODE_LIMIT)) {
        Ok(solution) => println!("{solution}"),
        Err(_) => println!("Ilosc wierzcholkow: {}\t PORAZKA", matrix.n()),
    }
}

fn random_test() {
    print!("Podaj wielkosc macierzy: ");
    let _ = stdout().flush();
    let Some(graph_size) = prompt_int() else {
        return;
    };
    print!("Podaj ilosc macierzy: ");
    let _ = stdout().flush();
    let Some(instance_count) = prompt_int() else {
        return;
    };
    print!("Uwzglednic brute force (1 - tak, 2 - nie): ");
    let _ = stdout().flush();
    let Some(bf_flag) = prompt_int() else {
        return;
    };

    if graph_size < 1 || instance_count < 1 {
        println!("Nieprawidlowe wartosci");
        return;
    }

    performance_test(
        instance_count as usize,
        graph_size as usize,
        bf_flag == 1,
    );
}

fn performance_test(instance_count: usize, graph_size: usize, with_brute_force: bool) {
    println!("GRAPH SIZE: {graph_size}");
    println!("INSTANCE SIZE: {instance_count}");

    let matrices: Vec<TspMatrix> = (0..instance_count)
        .map(|_| TspMatrix::random(graph_size))
        .collect();

    if with_brute_force {
        run_bench(&BruteForce, &matrices, BATCH_BF_LIMIT);
    }
    run_bench(&BranchAndBound(BranchMode::LowCost), &matrices, BATCH_LIMIT);
    run_bench(&BranchAndBound(BranchMode::Dfs), &matrices, BATCH_LIMIT);
    run_bench(&HeldKarp, &matrices, BATCH_LIMIT);
}

fn run_bench<S: Solver>(solver: &S, matrices: &[TspMatrix], limit: Duration) {
    println!("{}", solver.name());
    println!("{}", bench::run_batch(solver, matrices, limit));
}

fn prompt_int() -> Option<i64> {
    read_line().trim().parse().ok()
}

fn read_line() -> String {
    let mut s = String::new();
    stdin().lock().read_line(&mut s).ok();
    s.trim().to_string()
}
