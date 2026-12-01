use std::error::Error;

fn get_fields(line: &str) -> Vec<u32> {
    let colon_pos = line.find(':').unwrap();

    line[colon_pos + 2..]
        .split_whitespace()
        .map(|x| x.parse::<u32>().unwrap())
        .collect::<Vec<u32>>()
}

fn num_solutions(time: u32, best: u32) -> u32 {
    // d(x) = x * (time - x)
    // d(x) > best => d(x) - best > 0
    //
    // d(x) = best => -x^2 + time * x - best = 0
    // a = -1, b = time, c = -best

    let sqr = time * time - 4 * best;
    let s = f64::sqrt(sqr.into());
    println!("{}", s);

    let mut x_min = ((time as f64 - s) / 2.0).ceil() as u32;
    let mut x_max = ((time as f64 + s) / 2.0).trunc() as u32;

    // If we hit exactly the best solution, we need to shrink the bounds
    if x_min * (time - x_min) == best {
        x_min += 1;
        x_max -= 1;
    }
    
    (x_max - x_min + 1).try_into().unwrap()
}

fn part1(input: &str) {
    let mut lines = input.lines();
    let times = get_fields(lines.next().unwrap());
    let distances = get_fields(lines.next().unwrap());

    let prod: u32 = times.iter().zip(distances.iter()).map(
        |(time, distance)| num_solutions(*time, *distance)
    ).product();

    println!("prod = {}", prod);
}

fn main() {
    let input = include_str!("input.txt");

    part1(input);
}
