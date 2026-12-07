use std::{fs, path::Path};

mod day_five;
mod day_four;
mod day_one;
mod day_six;
mod day_three;
mod day_two;

pub(crate) fn read_file(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path).unwrap()
}

fn main() {
    day_one::part_one();
    day_one::part_two();
    day_two::part_one();
    day_two::part_two();
    day_three::part_one();
    day_three::part_two();
    day_four::part_one();
    day_four::part_two();
    day_five::part_one();
    day_five::part_two();
    day_six::part_one();
    day_six::part_two();
}
