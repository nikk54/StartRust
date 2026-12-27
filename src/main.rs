use std::io;
use std::io::BufRead;

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let name = lines.next().unwrap().unwrap();
    let age: i32 = lines.next().unwrap().unwrap().trim().parse().unwrap();
    let height: f32 = lines.next().unwrap().unwrap().trim().parse().unwrap();
    println!("[{:<10}]", name);
    println!("Age: {:03}", age);
    println!("Height: {:.2} m", height);
}
