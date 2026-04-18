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
use pea_traveling_salesman_rs::solvers::genetic::{CrossoverMode, GeneticAlgorithm};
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
    ga_population: usize,
    ga_crossover: CrossoverMode,
    ga_crossing_factor: f64,
    ga_mutation_factor: f64,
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
            ga_population: 100,
            ga_crossover: CrossoverMode::Ox,
            ga_crossing_factor: 0.8,
            ga_mutation_factor: 0.01,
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
            MainAction::LoadFile => "Load graph from file",
            MainAction::GenerateRandom => "Generate random graph",
            MainAction::SolveCurrent => "Solve current graph",
            MainAction::Benchmark => "Random instance benchmark",
            MainAction::EditSettings => "Settings",
            MainAction::Quit => "Quit",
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
    Genetic,
    Back,
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Method::BruteForce => "Brute force",
            Method::BxBLowCost => "Branch and bound (low cost)",
            Method::BxBDfs => "Branch and bound (DFS)",
            Method::HeldKarp => "Dynamic programming (Held-Karp)",
            Method::Greedy => "Greedy (nearest neighbor)",
            Method::SimulatedAnnealing => "Simulated annealing",
            Method::TabuSearch => "Tabu search",
            Method::Genetic => "Genetic algorithm",
            Method::Back => "Back",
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
    GaPopulation,
    GaCrossover,
    GaCrossingFactor,
    GaMutationFactor,
    Back,
}

impl SettingItem {
    fn label(&self, s: &Settings) -> String {
        match self {
            SettingItem::TimeLimit => {
                format!("Time limit: {} s", s.time_limit.as_secs_f64())
            }
            SettingItem::InitialTour => format!(
                "Initial tour (SA/Tabu): {}",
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
                format!("Max iterations without improvement (Tabu): {}", s.ts_max_stagnation)
            }
            SettingItem::GaPopulation => format!("Population size (GA): {}", s.ga_population),
            SettingItem::GaCrossover => format!(
                "Crossover operator (GA): {}",
                match s.ga_crossover {
                    CrossoverMode::Ox => "OX",
                    CrossoverMode::Pmx => "PMX",
                }
            ),
            SettingItem::GaCrossingFactor => {
                format!("Crossing factor (GA): {}", s.ga_crossing_factor)
            }
            SettingItem::GaMutationFactor => {
                format!("Mutation factor (GA): {}", s.ga_mutation_factor)
            }
            SettingItem::Back => "Back".into(),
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
                    "Current graph: {} (n = {})",
                    m.name().unwrap_or("(unnamed)"),
                    m.n()
                ),
                None => "Current graph: none".into(),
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

            let action = Select::new("Choose option", actions)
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
                println!("Loaded: {} (n = {})", path.display(), m.n());
                self.matrix = Some(m);
            }
            Err(e) => eprintln!("Error reading file: {e}"),
        }
    }

    fn generate_random(&mut self) {
        let Some(n) = prompt_positive_usize("Matrix size") else {
            return;
        };
        let m = TspMatrix::random(n);
        println!("Generated random matrix n = {n}");
        self.matrix = Some(m);
    }

    fn solve_current(&mut self) {
        let Some(matrix) = self.matrix.as_ref() else {
            eprintln!("No graph loaded — load or generate one first.");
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
            Method::Genetic,
            Method::Back,
        ];

        loop {
            let prompt =
                format!("Choose method (time limit {} s)", self.settings.time_limit.as_secs());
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
                Method::Genetic => {
                    self.run_solver(&self.ga_config(), matrix);
                }
                Method::Back => break,
            }
        }
    }

    fn run_solver<S: Solver>(&self, solver: &S, matrix: &TspMatrix) {
        println!("> {}", solver.name());
        match solver.solve(matrix, Deadline::after(self.settings.time_limit)) {
            Ok(sol) => println!("  {sol}"),
            Err(_) => println!("  n: {}\t TIMEOUT", matrix.n()),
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

    fn ga_config(&self) -> GeneticAlgorithm {
        GeneticAlgorithm {
            population_size: self.settings.ga_population,
            crossover: self.settings.ga_crossover,
            crossing_factor: self.settings.ga_crossing_factor,
            mutation_factor: self.settings.ga_mutation_factor,
        }
    }

    fn benchmark(&self) {
        let Some(graph_size) = prompt_positive_usize("Matrix size") else {
            return;
        };
        let Some(instance_count) = prompt_positive_usize("Number of instances") else {
            return;
        };
        let with_bf = Confirm::new("Include brute force?")
            .with_default(false)
            .prompt()
            .unwrap_or(false);
        let with_heuristics = Confirm::new("Include Greedy/SA/Tabu/GA?")
            .with_default(true)
            .prompt()
            .unwrap_or(true);

        println!("--- GRAPH SIZE: {graph_size}   INSTANCES: {instance_count} ---");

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
            run_bench(&self.ga_config(), &matrices, limit);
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
                SettingItem::GaPopulation,
                SettingItem::GaCrossover,
                SettingItem::GaCrossingFactor,
                SettingItem::GaMutationFactor,
                SettingItem::Back,
            ];
            let labels: Vec<String> =
                items.iter().map(|i| i.label(&self.settings)).collect();
            let pick = Select::new("Settings", labels.clone())
                .with_vim_mode(true)
                .prompt();
            let Ok(label) = pick else { return };
            let idx = labels.iter().position(|l| l == &label).unwrap();
            match items[idx] {
                SettingItem::TimeLimit => {
                    if let Some(v) = prompt_positive_f64("Time limit in seconds")
                        && v > 0.0
                    {
                        self.settings.time_limit = Duration::from_secs_f64(v);
                    }
                }
                SettingItem::InitialTour => {
                    let opts = vec!["greedy", "random"];
                    if let Ok(p) = Select::new("Initial tour", opts).prompt() {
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
                        eprintln!("Tau must be in (0, 1).");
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
                        eprintln!("Cooling factor must be in (0, 1).");
                    }
                }
                SettingItem::Stagnation => {
                    if let Some(v) = prompt_positive_usize("Max iterations without improvement") {
                        self.settings.ts_max_stagnation = v;
                    }
                }
                SettingItem::GaPopulation => {
                    if let Some(v) = prompt_positive_usize("Population size") {
                        self.settings.ga_population = v;
                    }
                }
                SettingItem::GaCrossover => {
                    let opts = vec!["OX", "PMX"];
                    if let Ok(p) = Select::new("Crossover operator", opts).prompt() {
                        self.settings.ga_crossover = match p {
                            "PMX" => CrossoverMode::Pmx,
                            _ => CrossoverMode::Ox,
                        };
                    }
                }
                SettingItem::GaCrossingFactor => {
                    if let Some(v) = prompt_positive_f64("Crossing factor (0..1]")
                        && v > 0.0
                        && v <= 1.0
                    {
                        self.settings.ga_crossing_factor = v;
                    } else {
                        eprintln!("Must be in (0, 1].");
                    }
                }
                SettingItem::GaMutationFactor => {
                    if let Some(v) = prompt_positive_f64("Mutation factor [0..1]")
                        && (0.0..=1.0).contains(&v)
                    {
                        self.settings.ga_mutation_factor = v;
                    } else {
                        eprintln!("Must be in [0, 1].");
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

    let manual = "Other (enter path)".to_string();
    let back = "Back".to_string();
    entries.push(manual.clone());
    entries.push(back.clone());

    let selection = Select::new("Choose graph file", entries)
        .with_vim_mode(true)
        .with_page_size(15)
        .prompt()
        .ok()?;

    if selection == back {
        return None;
    }
    if selection == manual {
        let path = Text::new("Enter file path:").prompt().ok()?;
        return Some(PathBuf::from(path));
    }
    Some(PathBuf::from(GRAPHS_DIR).join(selection))
}

fn prompt_positive_usize(message: &str) -> Option<usize> {
    loop {
        let result = CustomType::<usize>::new(message)
            .with_error_message("Must be a positive integer")
            .prompt();
        match result {
            Ok(0) => eprintln!("Value must be > 0"),
            Ok(v) => return Some(v),
            Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => {
                return None;
            }
            Err(e) => {
                eprintln!("Error: {e}");
                return None;
            }
        }
    }
}

fn prompt_positive_f64(message: &str) -> Option<f64> {
    let result = CustomType::<f64>::new(message)
        .with_error_message("Must be a floating-point number")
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
