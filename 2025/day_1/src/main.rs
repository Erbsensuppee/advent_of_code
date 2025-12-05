use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let mut position: i32 = 50;
    let mut count_zeros = 0;

    if let Ok(lines) = read_lines("./input1.txt") {
        for line in lines.flatten() {
            if line.is_empty() { continue; }

            let dir = line.chars().next().unwrap();
            let dist: i32 = line[1..].parse().unwrap();

            match dir {
                'L' => position = (position - dist).rem_euclid(100),
                'R' => position = (position + dist).rem_euclid(100),
                _ => panic!("Invalid direction"),
            }

            if position == 0 {
                count_zeros += 1;
            }
        }
    }

    println!("Password = {}", count_zeros);
}

// Utility: read lines
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
