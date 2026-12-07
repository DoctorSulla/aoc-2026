use crate::read_file;
use std::collections::HashMap;

pub fn part_one() {
    let file = read_file("./puzzle_inputs/day6");

    let mut connections: HashMap<String, Vec<String>> = HashMap::new();

    for line in file.lines() {
        let (num, nums) = line.split_once('-').unwrap();
        let links: Vec<String> = nums.split(',').map(|v| v.to_string()).collect();

        connections
            .entry(num.to_string())
            .and_modify(|v| v.extend(links.clone()))
            .or_insert(links.clone());

        for link in links {
            connections
                .entry(link.to_string())
                .and_modify(|v| v.push(num.to_string()))
                .or_insert(vec![num.to_string()]);
        }
    }

    // Create separate HashMaps for edges, start in the corner and build up the grid line by line

    for (key, value) in connections.iter() {
        if value.len() == 2 {
            println!("Corner: {key}");
        } else if value.len() == 3 {
            println!("Edge: {key}");
        }
    }
}

pub fn part_two() {}
