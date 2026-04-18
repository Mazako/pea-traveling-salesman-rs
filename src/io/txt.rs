//! Plain-text matrix format used by the bundled tsp_*.txt files.
//!
//! First non-empty token is the dimension `n`; the next `n*n` tokens are the
//! row-major weights. Diagonal entries and any negative weights are forced
//! to zero (the C++ project used `-1` as a "no edge" marker on the diagonal).

use std::fs;
use std::path::Path;

use crate::matrix::TspMatrix;

pub fn read<P: AsRef<Path>>(path: P) -> Result<TspMatrix, String> {
    let path = path.as_ref();
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {}", path.display(), e))?;

    let mut tokens = raw.split_ascii_whitespace();
    let n: usize = tokens
        .next()
        .ok_or("file is empty")?
        .parse()
        .map_err(|e| format!("invalid size: {e}"))?;
    if n == 0 {
        return Err("size must be > 0".into());
    }

    let mut data = Vec::with_capacity(n * n);
    for idx in 0..n * n {
        let raw = tokens
            .next()
            .ok_or_else(|| format!("missing matrix entry at index {idx}"))?;
        let v: i64 = raw
            .parse()
            .map_err(|e| format!("invalid integer '{raw}': {e}"))?;
        let i = idx / n;
        let j = idx % n;
        let cost = if i == j || v < 0 { 0 } else { v as u64 };
        data.push(cost);
    }

    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_owned());
    Ok(match name {
        Some(n_) => TspMatrix::with_name(n, data, n_),
        None => TspMatrix::new(n, data),
    })
}
