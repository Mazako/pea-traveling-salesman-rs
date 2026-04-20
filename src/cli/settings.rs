use std::time::Duration;
use pea_traveling_salesman_rs::heuristics::InitialTour;
use pea_traveling_salesman_rs::solvers::genetic::CrossoverMode;

#[derive(Clone)]
pub struct Settings {
    pub time_limit: Duration,
    pub initial: InitialTour,
    pub sa_tau: f64,
    pub sa_inner_factor: f64,
    pub sa_cooling: f64,
    pub ts_max_stagnation: usize,
    pub ga_population: usize,
    pub ga_crossover: CrossoverMode,
    pub ga_crossing_factor: f64,
    pub ga_mutation_factor: f64,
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

#[derive(Clone, Copy)]
pub enum SettingItem {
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
    pub fn label(&self, s: &Settings) -> String {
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
