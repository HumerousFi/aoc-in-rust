use std::fs;

fn main() {
    let mut dial = 50;
    let mut zero_count = 0;
    let input = fs::read_to_string("input.txt")
        .expect("Failed to read file");
    
    // println!("{}", input);

    for line in input.lines() {
        // println!("{}", line);
        let direction = line.chars().next().unwrap();
        let distance:i32 = line[1..].parse().unwrap();
        if direction == 'R' {
            dial = (dial + distance) % 100;
        } else {
            dial = (dial - distance + 100) % 100;
        }
        if dial == 0 {
            zero_count = zero_count + 1;
        }
    }
    println!("Answer to part 1 : {}", zero_count);
}