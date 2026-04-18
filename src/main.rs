use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use inquire::{Confirm, CustomType, InquireError, Select, Text};

use pea_traveling_salesman_rs::heuristics::greedy::Greedy;
use pea_traveling_salesman_rs::heuristics::{Heuristic, Start};
use pea_traveling_salesman_rs::matrix::TspMatrix;
use pea_traveling_salesman_rs::solution::Deadline;
use pea_traveling_salesman_rs::solvers::Solver;
use pea_traveling_salesman_rs::solvers::branch_and_bound::{BranchAndBound, BranchMode};
use pea_traveling_salesman_rs::solvers::brute_force::BruteForce;
use pea_traveling_salesman_rs::solvers::held_karp::HeldKarp;
use pea_traveling_salesman_rs::solvers::simulated_annealing::{
    InitialTour, SimulatedAnnealing,
};
use pea_traveling_salesman_rs::solvers::tabu_search::TabuSearch;
use pea_traveling_salesman_rs::{bench, io as tsp_io};

const GRAPHS_DIR: &str = "graphs";

#[derive(Clone)]
struct Settings {
    time_limit: Duration,
    initial: InitialTour,
    sa_tau: f64,
    sa_inner_factor: f64,
    sa_cooling: f64,
    ts_max_stagnation: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            time_limit: Duration::from_secs(120),
            initial: InitialTour::Greedy,
            sa_tau: 0.2,
            sa_inner_factor: 1.0,
            sa_cooling: 0.995,
            ts_max_stagnation: 1000,
        }
    }
}

struct App {
    matrix: Option<TspMatrix>,
    settings: Settings,
}

#[derive(Clone, Copy)]
enum MainAction {
    LoadFile,
    GenerateRandom,
    SolveCurrent,
    Benchmark,
    EditSettings,
    Quit,
}

impl fmt::Display for MainAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MainAction::LoadFile => "Wczytaj graf z pliku",
            MainAction::GenerateRandom => "Wygeneruj losowy graf",
            MainAction::SolveCurrent => "Rozwiaz aktualny graf",
            MainAction::Benchmark => "Testy losowe (benchmark)",
            MainAction::EditSettings => "Ustawienia",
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
    Greedy,
    SimulatedAnnealing,
    TabuSearch,
    Back,
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Method::BruteForce => "Brute force",
            Method::BxBLowCost => "Branch and bound (low cost)",
            Method::BxBDfs => "Branch and bound (DFS)",
            Method::HeldKarp => "Programowanie dynamiczne (Held-Karp)",
            Method::Greedy => "Greedy (najblizszy sasiad)",
            Method::SimulatedAnnealing => "Symulowane wyzarzanie",
            Method::TabuSearch => "Tabu search",
            Method::Back => "Wroc do menu",
        })
    }
}

#[derive(Clone, Copy)]
enum SettingItem {
    TimeLimit,
    InitialTour,
    Tau,
    InnerFactor,
    Cooling,
    Stagnation,
    Back,
}

impl SettingItem {
    fn label(&self, s: &Settings) -> String {
        match self {
            SettingItem::TimeLimit => {
                format!("Limit czasu: {} s", s.time_limit.as_secs_f64())
            }
            SettingItem::InitialTour => format!(
                "Punkt startowy SA/Tabu: {}",
                match s.initial {
                    InitialTour::Greedy => "greedy",
                    InitialTour::Random => "random",
                }
            ),
            SettingItem::Tau => format!("Tau (SA): {}", s.sa_tau),
            SettingItem::InnerFactor => {
                format!("Inner loop factor (SA): {}", s.sa_inner_factor)
            }
            SettingItem::Cooling => format!("Cooling factor (SA): {}", s.sa_cooling),
            SettingItem::Stagnation => {
                format!("Max iteracji bez poprawy (Tabu): {}", s.ts_max_stagnation)
            }
            SettingItem::Back => "Wroc do menu".into(),
        }
    }
}

fn main() {
    let mut app = App {
        matrix: None,
        settings: Settings::default(),
    };
    app.run();
}

impl App {
    fn run(&mut self) {
        loop {
            let header = match &self.matrix {
                Some(m) => format!(
                    "Aktualny graf: {} (n = {})",
                    m.name().unwrap_or("(bez nazwy)"),
                    m.n()
                ),
                None => "Aktualny graf: brak".into(),
            };
            println!("\n{header}");

            let actions = vec![
                MainAction::LoadFile,
                MainAction::GenerateRandom,
                MainAction::SolveCurrent,
                MainAction::Benchmark,
                MainAction::EditSettings,
                MainAction::Quit,
            ];

            let action = Select::new("Wybierz opcje", actions)
                .with_vim_mode(true)
                .prompt();

            match action {
                Ok(MainAction::LoadFile) => self.load_file(),
                Ok(MainAction::GenerateRandom) => self.generate_random(),
                Ok(MainAction::SolveCurrent) => self.solve_current(),
                Ok(MainAction::Benchmark) => self.benchmark(),
                Ok(MainAction::EditSettings) => self.edit_settings(),
                Ok(MainAction::Quit) | Err(_) => break,
            }
        }
    }

    fn load_file(&mut self) {
        let Some(path) = pick_graph_file() else {
            return;
        };
        match tsp_io::read_from_file(&path) {
            Ok(m) => {
                println!(
                    "Wczytano: {} (n = {})",
                    path.display(),
                    m.n()
                );
                self.matrix = Some(m);
            }
            Err(e) => eprintln!("Blad wczytywania pliku: {e}"),
        }
    }

    fn generate_random(&mut self) {
        let Some(n) = prompt_positive_usize("Podaj wielkosc macierzy") else {
            return;
        };
        let m = TspMatrix::random(n);
        println!("Wygenerowano losowa macierz n = {n}");
        self.matrix = Some(m);
    }

    fn solve_current(&mut self) {
        let Some(matrix) = self.matrix.as_ref() else {
            eprintln!("Brak wczytanego grafu — najpierw wczytaj lub wygeneruj.");
            return;
        };

        let methods = vec![
            Method::BruteForce,
            Method::BxBLowCost,
            Method::BxBDfs,
            Method::HeldKarp,
            Method::Greedy,
            Method::SimulatedAnnealing,
            Method::TabuSearch,
            Method::Back,
        ];

        loop {
            let prompt =
                format!("Wybierz metode (limit {} s)", self.settings.time_limit.as_secs());
            let choice = Select::new(&prompt, methods.clone())
                .with_vim_mode(true)
                .prompt();
            let Ok(method) = choice else { break };
            match method {
                Method::BruteForce => self.run_solver(&BruteForce, matrix),
                Method::BxBLowCost => {
                    self.run_solver(&BranchAndBound(BranchMode::LowCost), matrix);
                }
                Method::BxBDfs => {
                    self.run_solver(&BranchAndBound(BranchMode::Dfs), matrix);
                }
                Method::HeldKarp => self.run_solver(&HeldKarp, matrix),
                Method::Greedy => self.run_greedy(matrix),
                Method::SimulatedAnnealing => {
                    self.run_solver(&self.sa_config(), matrix);
                }
                Method::TabuSearch => {
                    self.run_solver(&self.tabu_config(), matrix);
                }
                Method::Back => break,
            }
        }
    }

    fn run_solver<S: Solver>(&self, solver: &S, matrix: &TspMatrix) {
        println!("> {}", solver.name());
        match solver.solve(matrix, Deadline::after(self.settings.time_limit)) {
            Ok(sol) => println!("  {sol}"),
            Err(_) => println!("  Ilosc wierzcholkow: {}\t PORAZKA", matrix.n()),
        }
    }

    fn run_greedy(&self, matrix: &TspMatrix) {
        let start = match self.settings.initial {
            InitialTour::Greedy => Start::Vertex(0),
            InitialTour::Random => Start::Random,
        };
        println!("> Greedy");
        let sol = Greedy.run(matrix, start);
        println!("  {sol}");
    }

    fn sa_config(&self) -> SimulatedAnnealing {
        SimulatedAnnealing {
            initial: self.settings.initial,
            tau: self.settings.sa_tau,
            inner_loop_factor: self.settings.sa_inner_factor,
            cooling_factor: self.settings.sa_cooling,
        }
    }

    fn tabu_config(&self) -> TabuSearch {
        TabuSearch {
            initial: self.settings.initial,
            max_stagnation: self.settings.ts_max_stagnation,
        }
    }

    fn benchmark(&self) {
        let Some(graph_size) = prompt_positive_usize("Podaj wielkosc macierzy") else {
            return;
        };
        let Some(instance_count) = prompt_positive_usize("Podaj ilosc macierzy") else {
            return;
        };
        let with_bf = Confirm::new("Uwzglednic brute force?")
            .with_default(false)
            .prompt()
            .unwrap_or(false);
        let with_heuristics = Confirm::new("Uwzglednic Greedy/SA/Tabu?")
            .with_default(true)
            .prompt()
            .unwrap_or(true);

        println!("- GRAPH SIZE: {graph_size}   INSTANCE COUNT: {instance_count} -");

        let matrices: Vec<TspMatrix> =
            (0..instance_count).map(|_| TspMatrix::random(graph_size)).collect();
        let limit = self.settings.time_limit;

        if with_bf {
            run_bench(&BruteForce, &matrices, limit);
        }
        run_bench(&BranchAndBound(BranchMode::LowCost), &matrices, limit);
        run_bench(&BranchAndBound(BranchMode::Dfs), &matrices, limit);
        run_bench(&HeldKarp, &matrices, limit);
        if with_heuristics {
            run_bench(&self.sa_config(), &matrices, limit);
            run_bench(&self.tabu_config(), &matrices, limit);
        }
    }

    fn edit_settings(&mut self) {
        loop {
            let items = [
                SettingItem::TimeLimit,
                SettingItem::InitialTour,
                SettingItem::Tau,
                SettingItem::InnerFactor,
                SettingItem::Cooling,
                SettingItem::Stagnation,
                SettingItem::Back,
            ];
            let labels: Vec<String> =
                items.iter().map(|i| i.label(&self.settings)).collect();
            let pick = Select::new("Ustawienia", labels.clone())
                .with_vim_mode(true)
                .prompt();
            let Ok(label) = pick else { return };
            let idx = labels.iter().position(|l| l == &label).unwrap();
            match items[idx] {
                SettingItem::TimeLimit => {
                    if let Some(v) = prompt_positive_f64("Limit czasu w sekundach")
                        && v > 0.0
                    {
                        self.settings.time_limit = Duration::from_secs_f64(v);
                    }
                }
                SettingItem::InitialTour => {
                    let opts = vec!["greedy", "random"];
                    if let Ok(p) = Select::new("Punkt startowy", opts).prompt() {
                        self.settings.initial = match p {
                            "random" => InitialTour::Random,
                            _ => InitialTour::Greedy,
                        };
                    }
                }
                SettingItem::Tau => {
                    if let Some(v) = prompt_positive_f64("Tau (0..1)")
                        && v > 0.0
                        && v < 1.0
                    {
                        self.settings.sa_tau = v;
                    } else {
                        eprintln!("Tau musi byc w (0, 1).");
                    }
                }
                SettingItem::InnerFactor => {
                    if let Some(v) = prompt_positive_f64("Inner loop factor")
                        && v > 0.0
                    {
                        self.settings.sa_inner_factor = v;
                    }
                }
                SettingItem::Cooling => {
                    if let Some(v) = prompt_positive_f64("Cooling factor (0..1)")
                        && v > 0.0
                        && v < 1.0
                    {
                        self.settings.sa_cooling = v;
                    } else {
                        eprintln!("Cooling factor musi byc w (0, 1).");
                    }
                }
                SettingItem::Stagnation => {
                    if let Some(v) = prompt_positive_usize("Max iteracji bez poprawy") {
                        self.settings.ts_max_stagnation = v;
                    }
                }
                SettingItem::Back => return,
            }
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
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            lower.ends_with(".txt") || lower.ends_with(".atsp") || lower.ends_with(".xml")
        })
        .collect();
    entries.sort();

    let manual = "Inny plik (wpisz sciezke)".to_string();
    let back = "Wroc".to_string();
    entries.push(manual.clone());
    entries.push(back.clone());

    let selection = Select::new("Wybierz plik z grafem", entries)
        .with_vim_mode(true)
        .with_page_size(15)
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

fn prompt_positive_f64(message: &str) -> Option<f64> {
    let result = CustomType::<f64>::new(message)
        .with_error_message("Musi byc liczba zmiennoprzecinkowa")
        .prompt();
    match result {
        Ok(v) => Some(v),
        Err(_) => None,
    }
}

fn run_bench<S: Solver>(solver: &S, matrices: &[TspMatrix], limit: Duration) {
    println!("> {}", solver.name());
    println!("  {}", bench::run_batch(solver, matrices, limit));
}
