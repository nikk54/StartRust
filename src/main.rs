use std::io;
use std::io::BufRead;

fn main() {
    let stdin = io::stdin();
    let line: String = stdin.lock().lines().next().unwrap().unwrap();
    let res1: String = line.trim().to_uppercase();
    print!(
        "{}\n{}\n{}",
        res1,
        line.trim().chars().count(),
        line.trim().len()
    );
}
