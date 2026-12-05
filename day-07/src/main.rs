use std::collections::HashMap;
use std::cmp::Ordering;

#[derive(Debug)]
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum HandType {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    FiveOfAKind,
}

fn classify_hand(spec: &str) -> HandType {
    let mut counts = HashMap::new();

    for ch in spec.chars() {
        *counts.entry(ch).or_insert(0) += 1;
    }

    let num_jokers = counts.remove(&'*').unwrap_or(0);
    let mut counts : Vec<usize> = counts.into_values().collect();

    if counts.len() > 0 {
        counts.sort();
        *counts.last_mut().unwrap() += num_jokers;
    } else {
        assert!(num_jokers == 5); // Special case
        counts.push(num_jokers);
    }

    if counts == [5] {
        HandType::FiveOfAKind
    } else if counts == [1, 4] {
        HandType::FourOfAKind
    } else if counts == [2, 3] {
        HandType::FullHouse
    } else if counts == [1, 1, 3] {
        HandType::ThreeOfAKind
    } else if counts == [1, 2, 2] {
        HandType::TwoPair
    } else if counts == [1, 1, 1, 2] {
        HandType::OnePair
    } else {
        assert!(counts == [1, 1, 1, 1, 1]);
        HandType::HighCard
    }
}

static CARDS : &str = "*23456789TJQKA";

fn spec_compare(spec1: &str, spec2: &str) -> Ordering {
    for (ch1, ch2) in spec1.chars().zip(spec2.chars()) {
        if ch1 != ch2 {
            return CARDS.find(ch1).unwrap().cmp(&CARDS.find(ch2).unwrap())
        }
    }
    Ordering::Equal
}

#[derive(Debug)]
struct Hand {
    spec: String,
    rank: HandType,
}

impl Hand {
    pub fn new(spec: &str) -> Hand {
        Hand {
            spec: spec.to_string(),
            rank: classify_hand(spec)
        }
    }
}

impl Ord for Hand {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank.cmp(&other.rank)
            .then(spec_compare(&self.spec, &other.spec))
    }
}

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Hand {
    fn eq(&self, other: &Self) -> bool {
        self.spec == other.spec
    }
}

impl Eq for Hand {}

fn score_hands(input: &str, consider_jokers: bool) {
    let mut hands = Vec::new();
    let mut bets = HashMap::new();

    for line in input.lines() {
        let fields : Vec<&str> = line.split(' ').collect();
        let spec = if consider_jokers {
            fields[0].replace("J", "*")
        } else {
            fields[0].to_string()
        };

        let hand = Hand::new(&spec);

        hands.push(hand);
        bets.insert(spec.to_string(), fields[1].parse::<usize>().unwrap());
    }

    hands.sort();

    let total: usize = hands.iter().enumerate().map(|(i, hand)| (i + 1) * bets.get(&hand.spec).unwrap()).sum();
    println!("{}", total);
}

fn part1(input: &str) {
    score_hands(input, false);
}

fn part2(input: &str) {
    score_hands(input, true);
}

fn main() {
    let input = include_str!("input.txt");

    part1(input);
    part2(input);
}
