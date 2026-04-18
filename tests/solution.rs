use std::thread::sleep;
use std::time::Duration;

use pea_traveling_salesman_rs::solution::Deadline;

#[test]
fn deadline_in_the_future_is_not_expired() {
    let d = Deadline::after(Duration::from_secs(60));
    assert!(!d.expired());
}

#[test]
fn deadline_expires_after_elapsed() {
    let d = Deadline::after(Duration::from_millis(5));
    sleep(Duration::from_millis(20));
    assert!(d.expired());
}
