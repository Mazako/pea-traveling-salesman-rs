//! TSPLIB XML reader (e.g. ftv55.xml, rbg358.xml).
//!
//! Layout:
//!   <travellingSalesmanProblemInstance>
//!     <name>...</name>
//!     <graph>
//!       <vertex>           ← row i
//!         <edge cost="X">j</edge>   ← weight from i to j
//!         ...
//!
//! Costs are stored as floating-point literals (often scientific notation);
//! we round to the nearest integer. Self-edges, when present, are forced
//! to zero so the diagonal is always 0.

use std::fs;
use std::path::Path;

use roxmltree::Document;

use crate::matrix::TspMatrix;

pub fn read<P: AsRef<Path>>(path: P) -> Result<TspMatrix, String> {
    let path = path.as_ref();
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {}", path.display(), e))?;
    let doc = Document::parse(&raw).map_err(|e| format!("invalid XML: {e}"))?;
    let root = doc.root_element();

    let name = root
        .children()
        .find(|c| c.has_tag_name("name"))
        .and_then(|n| n.text())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());

    let graph = root
        .children()
        .find(|c| c.has_tag_name("graph"))
        .ok_or("missing <graph> element")?;

    let vertices: Vec<_> = graph
        .children()
        .filter(|c| c.has_tag_name("vertex"))
        .collect();
    let n = vertices.len();
    if n == 0 {
        return Err("no <vertex> elements".into());
    }

    let mut data = vec![0u64; n * n];
    for (i, vertex) in vertices.iter().enumerate() {
        for edge in vertex.children().filter(|c| c.has_tag_name("edge")) {
            let target_text = edge.text().ok_or_else(|| {
                format!("vertex {i}: <edge> with no target")
            })?;
            let j: usize = target_text
                .trim()
                .parse()
                .map_err(|e| format!("vertex {i}: invalid target '{target_text}': {e}"))?;
            if j >= n {
                return Err(format!("vertex {i}: target {j} out of range"));
            }
            if i == j {
                continue; // diagonal stays 0
            }
            let cost_str = edge
                .attribute("cost")
                .ok_or_else(|| format!("vertex {i}: edge to {j} missing cost"))?;
            let cost: f64 = cost_str
                .parse()
                .map_err(|e| format!("vertex {i}: invalid cost '{cost_str}': {e}"))?;
            let rounded = cost.round();
            if !rounded.is_finite() || rounded < 0.0 {
                return Err(format!("vertex {i}: edge to {j} has invalid cost {cost}"));
            }
            data[i * n + j] = rounded as u64;
        }
    }

    let final_name = name.or_else(|| {
        path.file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_owned())
    });
    Ok(match final_name {
        Some(s) => TspMatrix::with_name(n, data, s),
        None => TspMatrix::new(n, data),
    })
}
