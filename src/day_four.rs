use crate::read_file;
use itertools::Itertools;
use std::collections::BTreeSet;

#[derive(Debug)]
struct GeneratePermutations {
    charset: Vec<char>,
    tracker: Vec<Option<usize>>,
    max: usize,
}

struct StringWrapper {
    string: Vec<char>,
    counter: usize,
}

impl StringWrapper {
    fn new(string: String) -> Self {
        Self {
            string: string.chars().collect(),
            counter: 0,
        }
    }
}

impl Iterator for StringWrapper {
    type Item = char;
    fn next(&mut self) -> Option<Self::Item> {
        let return_value = Some(self.string[self.counter].clone());
        if self.counter == self.string.len() - 1 {
            self.counter = 0;
        } else {
            self.counter += 1;
        }
        return_value
    }
}

impl GeneratePermutations {
    fn new(charset: Vec<char>, max_length: usize) -> Self {
        let mut tracker = vec![];
        for _ in 0..max_length {
            tracker.push(None);
        }
        let max = charset.len() - 1;
        GeneratePermutations {
            charset,
            tracker,
            max,
        }
    }

    fn increment_tracker(&mut self) -> Option<()> {
        let mut index = self.tracker.len() - 1;
        loop {
            if self.tracker[index].is_none() {
                self.tracker[index] = Some(0);
                return Some(());
            }
            if self.tracker[index].is_some_and(|x| x < self.max) {
                self.tracker[index] = self.tracker[index].map(|x| x + 1);
                return Some(());
            } else if self.tracker[index].is_some_and(|x| x == self.max) {
                let mut copy = index;
                while copy < self.tracker.len() {
                    self.tracker[copy] = Some(0);
                    copy += 1;
                }
            }
            match index.checked_sub(1) {
                Some(v) => index = v,
                None => return None,
            }
        }
    }

    fn get_permutation(&self) -> String {
        let mut permutation = String::new();
        for val in self.tracker.iter() {
            if let Some(num) = val {
                permutation.push(self.charset[*num]);
            } else {
                continue;
            }
        }
        permutation
    }
}

impl Iterator for GeneratePermutations {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        if self.increment_tracker().is_some() {
            return Some(self.get_permutation());
        } else {
            return None;
        }
    }
}

fn calculate_min_instructions(barcode: Vec<char>) -> u64 {
    let mut set = BTreeSet::new();

    for char in barcode.clone().into_iter() {
        if char != '?' {
            set.insert(char);
        }
    }

    let charset: Vec<char> = set.into_iter().collect();

    if charset.len() < 2 {
        return 1;
    }

    let permutations = GeneratePermutations::new(charset, 8);

    for permutation in permutations {
        let result = test(permutation, &barcode);
        if let Some(num) = result {
            return num;
        }
    }
    panic!("No instructions worked!");
}

fn test(instructions: String, barcode: &[char]) -> Option<u64> {
    let len = instructions.len() as u64;
    let mut wrapper = StringWrapper::new(instructions).into_iter();

    for char in barcode {
        if wrapper.next().unwrap() == *char || *char == '?' {
        } else {
            return None;
        }
    }
    Some(len)
}

pub fn part_one() {
    let file = read_file("./puzzle_inputs/day4");
    let mut total = 0;
    for line in file.lines() {
        total += calculate_min_instructions(line.chars().collect());
    }

    println!("{total}");
}

pub fn part_two() {
    let barcode: Vec<char> = read_file("./puzzle_inputs/day4")
        .replace("\n", "")
        .chars()
        .collect();

    println!("{}", do_work(barcode));
}

fn do_work(barcode: Vec<char>) -> usize {
    for i in 1..barcode.len() {
        let mut valid = true;
        //println!("Step = {i}");
        for j in 0..=i {
            let iter = barcode.clone().into_iter().skip(j).step_by(i);
            let chars: Vec<char> = iter.collect();
            //println!("{chars:?}");
            if chars
                .into_iter()
                .filter(|v| *v != '?')
                .sorted()
                .dedup()
                .collect::<Vec<char>>()
                .len()
                > 1
            {
                valid = false;
            }
        }
        if valid {
            return i;
        }
    }
    panic!("No instruction found");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example_one() {
        assert_eq!(
            calculate_min_instructions("rgbrgbrgbr".chars().collect()),
            3
        );
    }

    #[test]
    fn example_three() {
        assert_eq!(calculate_min_instructions("o??v???y".chars().collect()), 5);
    }

    #[test]
    fn example_four() {
        assert_eq!(calculate_min_instructions("??bg?v??".chars().collect()), 4);
    }

    #[test]
    fn day_two_example() {
        let num = do_work(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
                .chars()
                .collect(),
        );
        assert_eq!(num, 16);
    }
}
