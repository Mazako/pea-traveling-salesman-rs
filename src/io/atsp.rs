//! TSPLIB ATSP reader (FULL_MATRIX / EXPLICIT only — the format used by the
//! Fischetti instances bundled in `graphs/`).
//!
//! Header lines have the form `KEY: VALUE` (we tolerate missing space after
//! the colon). After `EDGE_WEIGHT_SECTION` we read DIMENSION * DIMENSION
//! integers in row-major order; the trailing `EOF` marker is optional.
//! Diagonal sentinels (the file uses 1e8) are collapsed to 0.

use std::fs;
use std::path::Path;

use crate::matrix::TspMatrix;

pub fn read<P: AsRef<Path>>(path: P) -> Result<TspMatrix, String> {
    let path = path.as_ref();
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {}", path.display(), e))?;

    let mut name: Option<String> = None;
    let mut dimension: Option<usize> = None;
    let mut weights_iter: Option<std::str::SplitAsciiWhitespace<'_>> = None;

    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "EDGE_WEIGHT_SECTION" {
            // Everything after this line is the weight payload.
            let rest_offset = raw
                .lines()
                .take(idx + 1)
                .map(|l| l.len() + 1)
                .sum::<usize>();
            let rest = raw.get(rest_offset..).unwrap_or("");
            weights_iter = Some(rest.split_ascii_whitespace());
            break;
        }
        if let Some((key, value)) = trimmed.split_once(':') {
            let key = key.trim();
            let value = value.trim();
            match key {
                "NAME" => name = Some(value.to_owned()),
                "DIMENSION" => {
                    dimension = Some(
                        value
                            .parse()
                            .map_err(|e| format!("invalid DIMENSION '{value}': {e}"))?,
                    );
                }
                "EDGE_WEIGHT_FORMAT" => {
                    if value != "FULL_MATRIX" {
                        return Err(format!("unsupported EDGE_WEIGHT_FORMAT: {value}"));
                    }
                }
                "EDGE_WEIGHT_TYPE" => {
                    if value != "EXPLICIT" {
                        return Err(format!("unsupported EDGE_WEIGHT_TYPE: {value}"));
                    }
                }
                _ => {} // ignore TYPE, COMMENT, etc.
            }
        }
    }

    let n = dimension.ok_or("missing DIMENSION header")?;
    if n == 0 {
        return Err("DIMENSION must be > 0".into());
    }
    let mut tokens = weights_iter.ok_or("missing EDGE_WEIGHT_SECTION")?;

    let mut data = Vec::with_capacity(n * n);
    for idx in 0..n * n {
        let raw = tokens
            .next()
            .ok_or_else(|| format!("missing weight at index {idx}"))?;
        if raw == "EOF" {
            return Err(format!("unexpected EOF at index {idx}"));
        }
        let v: i64 = raw
            .parse()
            .map_err(|e| format!("invalid weight '{raw}': {e}"))?;
        let i = idx / n;
        let j = idx % n;
        let cost = if i == j || v < 0 { 0 } else { v as u64 };
        data.push(cost);
    }

    Ok(match name {
        Some(n_) => TspMatrix::with_name(n, data, n_),
        None => {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.to_owned());
            match stem {
                Some(s) => TspMatrix::with_name(n, data, s),
                None => TspMatrix::new(n, data),
            }
        }
    })
}
