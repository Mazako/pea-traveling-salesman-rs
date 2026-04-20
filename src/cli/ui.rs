use std::fmt;
use std::fs;
use std::path::PathBuf;
use inquire::{CustomType, InquireError, Select, Text};

pub const GRAPHS_DIR: &str = "graphs";

#[derive(Clone, Copy)]
pub enum MainAction {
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
pub enum Method {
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

pub fn pick_graph_file() -> Option<PathBuf> {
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

pub fn prompt_positive_usize(message: &str) -> Option<usize> {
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

pub fn prompt_positive_f64(message: &str) -> Option<f64> {
    let result = CustomType::<f64>::new(message)
        .with_error_message("Must be a floating-point number")
        .prompt();
    result.ok()
}
