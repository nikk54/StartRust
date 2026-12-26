use std::io;
use std::io::BufRead;

fn main() {
    let stdin = io::stdin();
    let mut line = stdin.lock().lines();
    let h = line.next().unwrap().unwrap();
    let h = h.trim();
    let h: i32 = h.parse().unwrap();
    let w = line.next().unwrap().unwrap();
    let w = w.trim();
    let w: i32 = w.parse().unwrap();
    let count = line.next().unwrap().unwrap();
    let count = count.trim();
    let count: i32 = count.parse().unwrap();
    let S = h as i64 * w as i64;
    let toPerson = S / count as i64;
    let nuse = S % count as i64;
    print!("{}\n{}\n{}", S, toPerson, nuse);
}
