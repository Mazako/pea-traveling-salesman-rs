use std::fmt;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Solution {
    pub path: Vec<usize>,
    pub cost: u64,
    pub elapsed: Duration,
}

impl fmt::Display for Solution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Ilosc wierzcholkow: {}\tkoszt: {}\tsciezka: ",
            self.path.len(),
            self.cost
        )?;
        for v in &self.path {
            write!(f, "{} ", v)?;
        }
        write!(
            f,
            "\tczas: {:.3} ms.",
            self.elapsed.as_nanos() as f64 / 1_000_000.0
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SolveError {
    Timeout,
}

pub type SolveResult = Result<Solution, SolveError>;

#[derive(Clone, Copy, Debug)]
pub struct Deadline {
    until: Instant,
}

impl Deadline {
    pub fn after(limit: Duration) -> Self {
        Self {
            until: Instant::now() + limit,
        }
    }

    #[inline]
    pub fn expired(&self) -> bool {
        Instant::now() >= self.until
    }
}
