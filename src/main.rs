use std::io;
use std::io::BufRead;

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let first = lines.next().unwrap().unwrap();
    let second = lines.next().unwrap().unwrap();
    let first = first.trim();
    let first: i64 = first.parse().unwrap();
    let second = second.trim();
    let second: i64 = second.parse().unwrap();
    let mut res = 0;
    res += first;
    println!("{}", res);
    res += second;
    println!("{}", res);
}
