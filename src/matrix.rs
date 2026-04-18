use std::fmt;

use rand::Rng;

#[derive(Clone, Debug)]
pub struct TspMatrix {
    n: usize,
    data: Vec<u64>,
    name: Option<String>,
}

impl TspMatrix {
    pub fn new(n: usize, data: Vec<u64>) -> Self {
        assert_eq!(data.len(), n * n, "matrix data must be n*n");
        Self { n, data, name: None }
    }

    pub fn with_name(n: usize, data: Vec<u64>, name: impl Into<String>) -> Self {
        let mut m = Self::new(n, data);
        m.name = Some(name.into());
        m
    }

    pub fn n(&self) -> usize {
        self.n
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = Some(name.into());
    }

    #[inline]
    pub fn cost(&self, from: usize, to: usize) -> u64 {
        self.data[from * self.n + to]
    }

    #[allow(dead_code)]
    pub fn tour_cost(&self, path: &[usize]) -> u64 {
        if path.len() < 2 {
            return 0;
        }
        let mut total: u64 = 0;
        for w in path.windows(2) {
            total += self.cost(w[0], w[1]);
        }
        total += self.cost(*path.last().unwrap(), path[0]);
        total
    }

    pub fn random(n: usize) -> Self {
        Self::random_with(n, &mut rand::thread_rng())
    }

    pub fn random_with<R: Rng>(n: usize, rng: &mut R) -> Self {
        let mut data = vec![0u64; n * n];
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    data[i * n + j] = rng.gen_range(1..=i32::MAX as u64);
                }
            }
        }
        Self { n, data, name: None }
    }
}

impl fmt::Display for TspMatrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for i in 0..self.n {
            for j in 0..self.n {
                if j > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{}", self.cost(i, j))?;
            }
            if i + 1 < self.n {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}
