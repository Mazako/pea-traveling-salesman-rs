use std::fs;
use std::io::Write;

use pea_traveling_salesman_rs::io::read_from_file;

fn write_temp(name: &str, body: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(name);
    let mut f = fs::File::create(&p).unwrap();
    f.write_all(body.as_bytes()).unwrap();
    p
}

const SAMPLE: &str = "NAME: tiny\n\
TYPE: ATSP\n\
COMMENT: test\n\
DIMENSION: 3\n\
EDGE_WEIGHT_TYPE: EXPLICIT\n\
EDGE_WEIGHT_FORMAT: FULL_MATRIX\n\
EDGE_WEIGHT_SECTION\n\
99 1 2\n\
3 99 4\n\
5 6 99\n\
EOF\n";

#[test]
fn parses_full_matrix_and_collapses_diagonal() {
    let p = write_temp("io_atsp_tiny.atsp", SAMPLE);
    let m = read_from_file(&p).unwrap();
    assert_eq!(m.n(), 3);
    assert_eq!(m.name(), Some("tiny"));
    assert_eq!(m.cost(0, 0), 0);
    assert_eq!(m.cost(1, 1), 0);
    assert_eq!(m.cost(0, 1), 1);
    assert_eq!(m.cost(2, 0), 5);
}

#[test]
fn rejects_unsupported_format() {
    let p = write_temp(
        "io_atsp_bad.atsp",
        "NAME: bad\nDIMENSION: 2\nEDGE_WEIGHT_FORMAT: UPPER_ROW\nEDGE_WEIGHT_SECTION\n0 1 1 0\n",
    );
    assert!(read_from_file(&p).is_err());
}

#[test]
fn reads_bundled_ftv55_atsp() {
    let m = read_from_file("graphs/ftv55.atsp").unwrap();
    assert_eq!(m.n(), 56);
    assert_eq!(m.name(), Some("ftv55"));
    assert_eq!(m.cost(0, 0), 0);
}
