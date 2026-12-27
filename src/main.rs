use std::io;
use std::io::BufRead;

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let batter: i32 = lines.next().unwrap().unwrap().parse().unwrap();
    if batter % 15 == 0 {
        print!("FizzBuzz");
    } else if batter % 3 == 0 {
        print!("Fizz");
    } else if batter % 5 == 0 {
        print!("Buzz");
    } else {
        print!("{}", batter);
    }
}
