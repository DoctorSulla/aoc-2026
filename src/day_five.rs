use std::collections::HashSet;

use crate::read_file;

#[derive(Debug)]
struct GeneratePermutations {
    charset: Vec<Button>,
    tracker: Vec<Option<usize>>,
    max: usize,
}

impl GeneratePermutations {
    fn new(charset: Vec<Button>, max_length: usize) -> Self {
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

    fn get_permutation(&self) -> Vec<Button> {
        let mut permutation = vec![];
        for val in self.tracker.iter() {
            if let Some(num) = val {
                permutation.push(self.charset[*num].clone());
            } else {
                continue;
            }
        }
        permutation
    }
}

impl Iterator for GeneratePermutations {
    type Item = Vec<Button>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.increment_tracker().is_some() {
            return Some(self.get_permutation());
        } else {
            return None;
        }
    }
}

#[derive(Debug)]
struct Microwave {
    current_value: String,
}

#[derive(Debug, Clone)]
enum Button {
    Octal,
    Backspace,
    ZeroToTwo,
    TimesSeven,
    Nine,
    DivideByTwo,
    Eight,
    OneToNine,
    TimesFive,
}

impl Microwave {
    fn new() -> Self {
        Microwave {
            current_value: "0".to_string(),
        }
    }
    fn press_button(&mut self, button: Button) {
        match button {
            Button::Octal => {
                self.current_value = format!("{:o}", self.current_value.parse::<u64>().unwrap());
            }
            Button::Backspace => {
                if self.current_value.parse::<u64>().unwrap() < 10 {
                    self.current_value = "0".to_string();
                } else {
                    let _ = self.current_value.pop();
                }
            }
            Button::ZeroToTwo => {
                self.current_value = self
                    .current_value
                    .chars()
                    .map(|char| if char == '0' { '2' } else { char })
                    .collect()
            }
            Button::TimesSeven => {
                self.current_value = (self.current_value.parse::<u64>().unwrap() * 7).to_string();
            }
            Button::Nine => {
                if self.current_value == "0" {
                    self.current_value = "9".to_string()
                } else {
                    self.current_value.push('9');
                }
            }
            Button::DivideByTwo => {
                self.current_value = (self.current_value.parse::<u64>().unwrap() / 2).to_string();
            }
            Button::Eight => {
                if self.current_value == "0" {
                    self.current_value = "8".to_string()
                } else {
                    self.current_value.push('8');
                }
            }
            Button::OneToNine => {
                self.current_value = self
                    .current_value
                    .chars()
                    .map(|char| if char == '1' { '9' } else { char })
                    .collect()
            }
            Button::TimesFive => {
                self.current_value = (self.current_value.parse::<u64>().unwrap() * 5).to_string();
            }
        }
    }
}

pub fn part_one() {
    let mut possible_numbers: HashSet<u64> = HashSet::new();

    let buttons = vec![
        Button::Octal,
        Button::Backspace,
        Button::ZeroToTwo,
        Button::TimesSeven,
        Button::Nine,
        Button::DivideByTwo,
        Button::Eight,
        Button::OneToNine,
        Button::TimesFive,
    ];

    let permutations = GeneratePermutations::new(buttons, 3);

    for permutation in permutations.into_iter() {
        let mut microwave = Microwave::new();

        for button in permutation {
            microwave.press_button(button);
        }
        possible_numbers.insert(microwave.current_value.parse().unwrap());
    }

    let mut sum = 0;

    for number in possible_numbers {
        sum += number;
    }

    println!("{sum}");
}

pub fn part_two() {}
