//! Read TSP instances from disk. Format is picked by file extension:
//!   .txt  → simple plain-text matrix
//!   .atsp → TSPLIB ATSP (FULL_MATRIX, EXPLICIT)
//!   .xml  → TSPLIB XML graph

pub mod atsp;
pub mod txt;
pub mod xml;

use std::path::Path;

use crate::matrix::TspMatrix;

pub fn read_from_file<P: AsRef<Path>>(path: P) -> Result<TspMatrix, String> {
    let path = path.as_ref();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());

    match ext.as_deref() {
        Some("txt") => txt::read(path),
        Some("atsp") => atsp::read(path),
        Some("xml") => xml::read(path),
        Some(other) => Err(format!("unsupported extension: .{other}")),
        None => Err("file has no extension".into()),
    }
}
