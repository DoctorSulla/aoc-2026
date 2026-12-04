use std::cmp::Ordering;

use crate::read_file;

pub fn part_one() {
    let file = read_file("./puzzle_inputs/day2");

    let mut current = 0;
    let mut distance = 0;

    let mut chars = file.chars();

    while let Some(command) = chars.next() {
        if !command.is_alphabetic() {
            break;
        }

        let command_value = get_value(command);

        if command_value > current {
            distance += command_value - current;
        } else if command_value < current {
            distance += (command_value + 6) - current;
        } else {
            distance += 6;
        }

        current = command_value;
    }
    println!("{distance}");
}

pub fn part_two() {
    let file = read_file("./puzzle_inputs/day2");

    let mut current = 0;
    let mut distance = 0;

    let mut command_values: Vec<u64> = file.chars().map(|v| get_value(v)).collect();

    command_values.sort_by(|a, b| if *a == 0 { Ordering::Less } else { b.cmp(a) });

    let mut cv = command_values.into_iter();

    while let Some(command) = cv.next() {
        if command == 999 {
            continue;
        }

        if command > current {
            distance += command - current;
        } else if command < current {
            distance += (command + 6) - current;
        } else {
            distance += 6;
        }

        current = command;
    }
    println!("{distance}");
}

fn get_value(ch: char) -> u64 {
    match ch {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 999,
    }
}
