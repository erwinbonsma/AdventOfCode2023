use std::collections::HashMap;
use regex::Regex;

#[derive(Debug)]
struct Node {
    left: String,
    right: String,
}

#[derive(Debug)]
struct Cycle {
    cycle_period: usize,
    exits: Vec<usize>,
}

impl Node {
    pub fn new(left: &str, right: &str) -> Node {
        Node {
            left: left.to_string(),
            right: right.to_string(),
        }
    }

    pub fn next_node(&self, pick_left: bool) -> &str {
        if pick_left {
            &self.left
        } else {
            &self.right
        }
    }
}

fn read_input(input: &str) -> (Vec<char>, HashMap<String, Node>) {
    let mut lines = input.lines();

    let directions : Vec<char> = lines.next().unwrap().chars().collect();
    lines.next();

    let mut nodes = HashMap::new();
    let re = Regex::new(r"(\w*) = \((\w*), (\w*)\)").unwrap();

    for line in lines {
        let caps = re.captures(line).unwrap();
        let node = Node::new(&caps[2], &caps[3]);
        nodes.insert(caps[1].to_string(), node);
    }

    (directions, nodes)
}

fn part1(input: &str) {
    let (directions, nodes) = read_input(input);

    let mut num_steps = 0;
    let mut node = nodes.get("AAA").unwrap();

    loop {
        let choice = node.next_node(directions[num_steps % directions.len()] == 'L');
        num_steps += 1;
        if choice == "ZZZ" {
            break;
        }

        node = nodes.get(choice).unwrap();
    }

    println!("{}", num_steps);
}

fn find_cycle(directions: &Vec<char>, nodes: &HashMap<String, Node>, start_node: &Node) -> Cycle {
    let mut visited = HashMap::new();

    let mut num_steps = 0;
    let mut node = start_node;

    let cycle_start = loop {
        let mod_steps = num_steps % directions.len();
        let choice = node.next_node(directions[mod_steps] == 'L');
        num_steps += 1;

        let key = (mod_steps, choice);
        let value = visited.entry(key).or_insert(num_steps);
        if *value != num_steps {
            break *value;
        }

        node = nodes.get(choice).unwrap();
    };

    let exits: Vec<_> = visited.into_iter()
        .filter(|((_, name), steps)| steps >= &cycle_start && name.ends_with("Z"))
        .map(|(_, steps)| steps)
        .collect();

    Cycle {
        cycle_period: num_steps - cycle_start,
        exits: exits
    }

}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b > 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

fn lcm(mut values: Vec<usize>) -> usize {
    while values.len() > 1 {
        values.sort();

        let a = values.pop().unwrap();
        let b = values.pop().unwrap();
        let gcd = gcd(a, b);
        let lcm = (a / gcd) * b;

        values.push(lcm);
    }

    values.pop().unwrap()
}

fn part2(input: &str) {
    let (directions, node_map) = read_input(input);
    let mut exit_periods = Vec::new();

    for name in node_map.keys().filter(|name| name.ends_with("A")) {
        let cycle = find_cycle(&directions, &node_map, node_map.get(name).unwrap());

        // As it happens, the input data is such that:
        // - Each cycle contains exactly one exit
        // - The first iteration where the exit is visited matches the cycle period
        //   - This is very contrived, but greatly simplifies subsequent analysis
        //   - It means that the exits for each cycle are visited at t = n * P,
        //     with n >= 1 and P the cycle period
        assert!(cycle.exits.len() == 1);
        assert!(*cycle.exits.get(0).unwrap() == cycle.cycle_period);

        exit_periods.push(cycle.cycle_period);
    }

    println!("{}", lcm(exit_periods));
}

fn main() {
    let input = include_str!("input.txt");

    part1(input);
    part2(input);
}
