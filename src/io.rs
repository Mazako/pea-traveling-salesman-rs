use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::Path;

use crate::matrix::TspMatrix;

pub fn read_from_file(path: impl AsRef<Path>) -> io::Result<TspMatrix> {
    let contents = fs::read_to_string(path)?;
    let mut tokens = contents.split_whitespace();

    let n: usize = tokens
        .next()
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "missing matrix size"))?
        .parse()
        .map_err(|e| Error::new(ErrorKind::InvalidData, format!("parse size: {e}")))?;

    if n == 0 {
        return Err(Error::new(ErrorKind::InvalidData, "matrix size must be > 0"));
    }

    let mut data = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let tok = tokens.next().ok_or_else(|| {
                Error::new(ErrorKind::InvalidData, "matrix has fewer values than declared")
            })?;
            let val: i64 = tok
                .parse()
                .map_err(|e| Error::new(ErrorKind::InvalidData, format!("parse cell: {e}")))?;
            // Diagonal or negative sentinels collapse to 0 — never visited on a valid tour.
            let stored = if i == j || val < 0 { 0 } else { val as u64 };
            data.push(stored);
        }
    }

    Ok(TspMatrix::new(n, data))
}
