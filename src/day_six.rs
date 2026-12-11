use crate::read_file;
use std::collections::{HashMap, HashSet};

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

    // 0 indexed for a 41x41 grid
    let centre = (20, 20);

    let mut grid: Vec<Vec<String>> = vec![];

    // Create separate HashMaps for edges, start in the corner and build up the grid line by line

    let corners_and_edges: HashMap<String, Vec<String>> = connections
        .clone()
        .into_iter()
        .filter(|(_k, v)| v.len() < 4)
        .collect();

    let mut y = 0;

    let mut used = HashSet::new();

    let (first_corner, first_corner_connections) = corners_and_edges
        .iter()
        .find(|(k, v)| v.len() == 2)
        .unwrap();
    grid.push(vec![first_corner.to_string()]);
    used.insert(first_corner.to_string());

    let mut next_options: Vec<String> = first_corner_connections.to_vec();
    // Top row
    loop {
        if grid[0].len() == 41 {
            y += 1;
            grid.push(vec![]);
            break;
        }
        // Top row
        for option in next_options.clone() {
            if let Some(new_options) = corners_and_edges.get(&option)
                && !used.contains(&option)
            {
                grid[y].push(option.clone());
                used.insert(option);
                next_options = new_options.to_vec();
                break;
            }
        }
    }

    // Remaining rows
    while y <= 41 {
        for i in 0..=40 {
            let above = grid[y - 1][i].clone();
            for (k, v) in connections.iter() {
                if v.contains(&above) && !used.contains(k) {
                    grid[y].push(k.clone());
                    used.insert(k.clone());
                }
            }
        }
        y += 1;
        if grid.len() < 41 {
            grid.push(vec![]);
        }
    }
    println!("{:?}", grid);
    println!("{}", grid[20][20]);
}

pub fn part_two() {}
