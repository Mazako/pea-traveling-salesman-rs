use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use inquire::{Confirm, CustomType, InquireError, Select, Text};

use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::solution::Deadline;
use pea_traveling_salesman_rs::solvers::Solver;
use pea_traveling_salesman_rs::solvers::branch_and_bound::{BranchAndBound, BranchMode};
use pea_traveling_salesman_rs::solvers::brute_force::BruteForce;
use pea_traveling_salesman_rs::solvers::held_karp::HeldKarp;
use pea_traveling_salesman_rs::{bench, io as tsp_io};

const FILE_MODE_LIMIT: Duration = Duration::from_millis(500_000);
const BATCH_LIMIT: Duration = Duration::from_millis(300_000);
const BATCH_BF_LIMIT: Duration = Duration::from_millis(500_000);

const GRAPHS_DIR: &str = "graphs";

#[derive(Clone, Copy)]
enum MainAction {
    SolveFile,
    RandomTests,
    Quit,
}

impl fmt::Display for MainAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MainAction::SolveFile => "Rozwiaz graf z pliku",
            MainAction::RandomTests => "Przeprowadz testy na losowych instancjach",
            MainAction::Quit => "Wyjdz",
        })
    }
}

#[derive(Clone, Copy)]
enum Method {
    BruteForce,
    BxBLowCost,
    BxBDfs,
    HeldKarp,
    Back,
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Method::BruteForce => "Brute force",
            Method::BxBLowCost => "Branch and bound (low cost)",
            Method::BxBDfs => "Branch and bound (DFS)",
            Method::HeldKarp => "Programowanie dynamiczne (Held-Karp)",
            Method::Back => "Wroc do menu",
        })
    }
}

fn main() {
    let actions = vec![
        MainAction::SolveFile,
        MainAction::RandomTests,
        MainAction::Quit,
    ];

    loop {
        let action = Select::new("Wybierz opcje", actions.clone())
            .with_vim_mode(true)
            .prompt();

        match action {
            Ok(MainAction::SolveFile) => solve_from_file(),
            Ok(MainAction::RandomTests) => random_test(),
            Ok(MainAction::Quit) | Err(_) => break,
        }
    }
}

fn solve_from_file() {
    let Some(path) = pick_graph_file() else { return };

    let matrix = match tsp_io::read_from_file(&path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Blad wczytywania pliku: {e}");
            return;
        }
    };

    println!("Wczytano graf: {} (n = {})", path.display(), matrix.n());

    let methods = vec![
        Method::BruteForce,
        Method::BxBLowCost,
        Method::BxBDfs,
        Method::HeldKarp,
        Method::Back,
    ];

    loop {
        let choice = Select::new("Wybierz metode (limit 500 s)", methods.clone())
            .with_vim_mode(true)
            .prompt();

        let method = match choice {
            Ok(m) => m,
            Err(_) => break,
        };

        match method {
            Method::BruteForce => run_single(&BruteForce, &matrix),
            Method::BxBLowCost => run_single(&BranchAndBound(BranchMode::LowCost), &matrix),
            Method::BxBDfs => run_single(&BranchAndBound(BranchMode::Dfs), &matrix),
            Method::HeldKarp => run_single(&HeldKarp, &matrix),
            Method::Back => break,
        }
    }
}

fn pick_graph_file() -> Option<PathBuf> {
    let mut entries: Vec<String> = fs::read_dir(GRAPHS_DIR)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".txt"))
        .collect();
    entries.sort();

    let manual = "Inny plik (wpisz sciezke)".to_string();
    let back = "Wroc".to_string();
    entries.push(manual.clone());
    entries.push(back.clone());

    let selection = Select::new("Wybierz plik z grafem", entries)
        .with_vim_mode(true)
        .with_page_size(12)
        .prompt()
        .ok()?;

    if selection == back {
        return None;
    }
    if selection == manual {
        let path = Text::new("Podaj sciezke do pliku:").prompt().ok()?;
        return Some(PathBuf::from(path));
    }
    Some(PathBuf::from(GRAPHS_DIR).join(selection))
}

fn run_single<S: Solver>(solver: &S, matrix: &TspMatrix) {
    println!("▶ {}", solver.name());
    match solver.solve(matrix, Deadline::after(FILE_MODE_LIMIT)) {
        Ok(solution) => println!("  {solution}"),
        Err(_) => println!("  Ilosc wierzcholkow: {}\t PORAZKA", matrix.n()),
    }
}

fn random_test() {
    let graph_size = match prompt_positive_usize("Podaj wielkosc macierzy") {
        Some(v) => v,
        None => return,
    };
    let instance_count = match prompt_positive_usize("Podaj ilosc macierzy") {
        Some(v) => v,
        None => return,
    };
    let with_bf = match Confirm::new("Uwzglednic brute force?")
        .with_default(false)
        .prompt()
    {
        Ok(v) => v,
        Err(_) => return,
    };

    performance_test(instance_count, graph_size, with_bf);
}

fn prompt_positive_usize(message: &str) -> Option<usize> {
    loop {
        let result = CustomType::<usize>::new(message)
            .with_error_message("Musi byc liczba calkowita > 0")
            .prompt();
        match result {
            Ok(0) => eprintln!("Wartosc musi byc > 0"),
            Ok(v) => return Some(v),
            Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => {
                return None;
            }
            Err(e) => {
                eprintln!("Blad: {e}");
                return None;
            }
        }
    }
}

fn performance_test(instance_count: usize, graph_size: usize, with_brute_force: bool) {
    println!("─ GRAPH SIZE: {graph_size}   INSTANCE COUNT: {instance_count} ─");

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
    println!("▶ {}", solver.name());
    println!("  {}", bench::run_batch(solver, matrices, limit));
}
