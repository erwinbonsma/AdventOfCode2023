fn get_fields(line: &str) -> Vec<u32> {
    let colon_pos = line.find(':').unwrap();

    line[colon_pos + 2..]
        .split_whitespace()
        .map(|x| x.parse::<u32>().unwrap())
        .collect::<Vec<u32>>()
}

fn get_field(line: &str) -> u64 {
    let colon_pos = line.find(':').unwrap();

    line[colon_pos + 2..]
        .replace(" ", "")
        .parse::<u64>().unwrap()
}

fn num_solutions(time: u64, best: u64) -> u64 {
    // d(x) = x * (time - x)
    // d(x) > best => d(x) - best > 0
    //
    // d(x) = best => -x^2 + time * x - best = 0
    // a = -1, b = time, c = -best

    let sqr = time * time - 4 * best;
    let s = (sqr as f64).sqrt();

    let mut x_min = ((time as f64 - s) / 2.0).ceil() as u64;
    let mut x_max = ((time as f64 + s) / 2.0).trunc() as u64;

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

    let prod: u64 = times.iter().zip(distances.iter()).map(
        |(time, distance)| num_solutions((*time).into(), (*distance).into())
    ).product();

    println!("{}", prod);
}

fn part2(input: &str) {
    let mut lines = input.lines();
    let time = get_field(lines.next().unwrap());
    let distance = get_field(lines.next().unwrap());

    println!("{}", num_solutions(time, distance));
}

fn main() {
    let input = include_str!("input.txt");

    part1(input);
    part2(input);
}
