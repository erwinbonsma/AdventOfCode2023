use std::collections::HashMap;
use regex::Regex;

#[derive(Debug)]
struct Node {
    left: String,
    right: String,
}

impl Node {
    pub fn new(left: &str, right: &str) -> Node {
        Node {
            left: left.to_string(),
            right: right.to_string(),
        }
    }
}

fn part1(input: &str) {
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

    let mut num_steps = 0;
    let mut node = nodes.get("AAA").unwrap();

    loop {
        let choice = if directions[num_steps % directions.len()] == 'L' {
            &node.left
        } else {
            &node.right
        };
        num_steps += 1;
        if choice == "ZZZ" {
            break;
        }

        node = nodes.get(choice).unwrap();
    }

    println!("{}", num_steps);
}

fn main() {
    let input = include_str!("input.txt");

    part1(input);
}
