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

const SAMPLE: &str = r#"<?xml version="1.0"?>
<travellingSalesmanProblemInstance>
  <name>tiny</name>
  <graph>
    <vertex>
      <edge cost="1.0e+08">0</edge>
      <edge cost="1.000000000000000e+00">1</edge>
      <edge cost="2.000000000000000e+00">2</edge>
    </vertex>
    <vertex>
      <edge cost="3.000000000000000e+00">0</edge>
      <edge cost="1.0e+08">1</edge>
      <edge cost="4.000000000000000e+00">2</edge>
    </vertex>
    <vertex>
      <edge cost="5.000000000000000e+00">0</edge>
      <edge cost="6.000000000000000e+00">1</edge>
      <edge cost="1.0e+08">2</edge>
    </vertex>
  </graph>
</travellingSalesmanProblemInstance>"#;

#[test]
fn parses_xml_and_zeros_diagonal() {
    let p = write_temp("io_xml_tiny.xml", SAMPLE);
    let m = read_from_file(&p).unwrap();
    assert_eq!(m.n(), 3);
    assert_eq!(m.name(), Some("tiny"));
    assert_eq!(m.cost(0, 0), 0);
    assert_eq!(m.cost(1, 1), 0);
    assert_eq!(m.cost(2, 2), 0);
    assert_eq!(m.cost(0, 1), 1);
    assert_eq!(m.cost(1, 2), 4);
    assert_eq!(m.cost(2, 0), 5);
}

#[test]
fn xml_and_atsp_agree_on_ftv55() {
    let a = read_from_file("graphs/ftv55.atsp").unwrap();
    let x = read_from_file("graphs/ftv55.xml").unwrap();
    assert_eq!(a.n(), x.n());
    for i in 0..a.n() {
        for j in 0..a.n() {
            assert_eq!(
                a.cost(i, j),
                x.cost(i, j),
                "mismatch at ({i},{j})"
            );
        }
    }
}
