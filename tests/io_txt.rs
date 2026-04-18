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

#[test]
fn parses_simple_matrix() {
    let p = write_temp("io_txt_simple.txt", "3\n0 1 2\n3 0 4\n5 6 0\n");
    let m = read_from_file(&p).unwrap();
    assert_eq!(m.n(), 3);
    assert_eq!(m.cost(0, 1), 1);
    assert_eq!(m.cost(2, 0), 5);
}

#[test]
fn diagonal_collapsed_to_zero() {
    let p = write_temp("io_txt_diag.txt", "2\n-1 7\n3 -1\n");
    let m = read_from_file(&p).unwrap();
    assert_eq!(m.cost(0, 0), 0);
    assert_eq!(m.cost(1, 1), 0);
    assert_eq!(m.cost(0, 1), 7);
}

#[test]
fn rejects_zero_size() {
    let p = write_temp("io_txt_zero.txt", "0\n");
    assert!(read_from_file(&p).is_err());
}

#[test]
fn rejects_truncated_matrix() {
    let p = write_temp("io_txt_truncated.txt", "3\n1 2 3\n");
    assert!(read_from_file(&p).is_err());
}

#[test]
fn sets_name_from_filename() {
    let p = write_temp("tsp_42.txt", "2\n0 1\n1 0\n");
    let m = read_from_file(&p).unwrap();
    assert_eq!(m.name(), Some("tsp_42"));
}
