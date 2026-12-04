use std::collections::HashMap;

use crate::read_file;

pub fn part_one() {
    let file = read_file("./puzzle_inputs/day1");

    let mut collect: HashMap<String, u64> = HashMap::new();

    for line in file.lines() {
        match collect.get_key_value(line) {
            Some((k, v)) => {
                collect.insert(k.to_owned(), v + 1);
            }
            None => {
                collect.insert(line.to_owned(), 1);
            }
        };
    }

    let mut as_vec: Vec<(String, u64)> = collect.into_iter().map(|v| v).collect();

    as_vec.sort_by(|a, b| b.1.cmp(&a.1));

    let total: u64 = as_vec[0].0.parse::<u64>().unwrap()
        * as_vec[1].0.parse::<u64>().unwrap()
        * as_vec[2].0.parse::<u64>().unwrap();
    println!("{total}");
}

pub fn part_two() {
    let file = read_file("./puzzle_inputs/day1");

    let mut collect: HashMap<String, u64> = HashMap::new();

    for line in file.lines() {
        match collect.get_key_value(line) {
            Some((k, v)) => {
                collect.insert(k.to_owned(), v + 1);
            }
            None => {
                collect.insert(line.to_owned(), 1);
            }
        };
    }

    let mut as_vec: Vec<(String, u64)> = collect.into_iter().map(|v| v).collect();

    as_vec.sort_by(|a, b| a.1.cmp(&b.1));

    let total: u64 = as_vec[0].0.parse::<u64>().unwrap()
        * as_vec[1].0.parse::<u64>().unwrap()
        * as_vec[2].0.parse::<u64>().unwrap();
    println!("{total}");
}
