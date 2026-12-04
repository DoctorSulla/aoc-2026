use crate::read_file;

pub fn part_one() {
    let file = read_file("./puzzle_inputs/day3");

    println!("{}", get_total_squares(file));
}

pub fn part_two() {
    let file = read_file("./puzzle_inputs/day3");

    println!("{}", get_total_squares_two(file));
}

fn get_total_squares_two(input: String) -> u64 {
    let mut rows: Vec<Vec<char>> = vec![];

    for line in input.lines() {
        rows.push(line.chars().collect());
    }

    let grid = rows.clone();

    let triangles = generate_triangles(grid.len());

    let mut squares = 0;

    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if *cell != '#' {
                continue;
            }
            squares += get_cell_squares((x, y), &grid);
            squares += get_rotated_squares((x, y), &grid, &triangles);
        }
    }

    squares
}

fn get_total_squares(input: String) -> u64 {
    let mut rows: Vec<Vec<char>> = vec![];

    for line in input.lines() {
        rows.push(line.chars().collect());
    }

    let grid = rows.clone();

    let mut squares = 0;

    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if *cell != '#' {
                continue;
            }
            squares += get_cell_squares((x, y), &grid);
        }
    }

    squares
}

fn generate_triangles(max_size: usize) -> Vec<(usize, usize)> {
    let mut triangles = vec![];
    let mut x = 1;
    let mut y;

    while x <= max_size {
        y = 1;
        while y <= max_size {
            triangles.push((x, y));
            y += 1;
        }
        x += 1;
    }

    triangles
}

fn get_rotated_squares(
    (x, y): (usize, usize),
    grid: &Vec<Vec<char>>,
    triangles: &Vec<(usize, usize)>,
) -> u64 {
    let mut squares = 0;

    for triangle in triangles {
        let right_x = x + triangle.0;
        let right_y = y + triangle.1;

        let Some(left_x) = x.checked_sub(triangle.1) else {
            continue;
        };
        let left_y = y + triangle.0;

        let bottom_x = left_x + triangle.0;
        let bottom_y = left_y + triangle.1;

        let right_hash = grid
            .get(right_y)
            .is_some_and(|row| row.get(right_x).is_some_and(|cell| *cell == '#'));

        let left_hash = grid
            .get(left_y)
            .is_some_and(|row| row.get(left_x).is_some_and(|cell| *cell == '#'));

        let bottom_hash = grid
            .get(bottom_y)
            .is_some_and(|row| row.get(bottom_x).is_some_and(|cell| *cell == '#'));

        if right_hash && left_hash && bottom_hash {
            squares += 1;
        }
    }

    squares
}

fn get_cell_squares((x, y): (usize, usize), grid: &Vec<Vec<char>>) -> u64 {
    let mut squares = 0;
    let mut square_size = 1;
    loop {
        //println!("Checking {}x{} square", square_size - 1, square_size - 1);
        let top_right = (x + square_size, y);
        let bottom_right = (x + square_size, y + square_size);
        let bottom_left = (x, y + square_size);

        // println!(
        //     "Top right: {top_right:?}, Bottom right: {bottom_right:?} , Top left: {x},{y} Bottom left: {bottom_left:?})"
        // );

        let top_right_hash = grid
            .get(top_right.1)
            .is_some_and(|row| row.get(top_right.0).is_some_and(|cell| *cell == '#'));

        let bottom_right_hash = grid
            .get(bottom_right.1)
            .is_some_and(|row| row.get(bottom_right.0).is_some_and(|cell| *cell == '#'));

        let bottom_left_hash = grid
            .get(bottom_left.1)
            .is_some_and(|row| row.get(bottom_left.0).is_some_and(|cell| *cell == '#'));

        if top_right_hash && bottom_right_hash && bottom_left_hash {
            squares += 1;
        }
        if square_size == grid.len() {
            break;
        }
        square_size += 1;
    }
    squares
}

// ⬜⬜🟥⬜⬜
// ⬜🟥⬜🟥⬜
// ⬜⬜🟥⬜⬜
// ⬜⬜⬜⬜⬜
// ⬜⬜⬜⬜⬜

#[cfg(test)]
mod test {
    use super::*;

    const INPUT_ONE: &str = r#"#...#
.....
.....
.....
#...#"#;

    const INPUT_TWO: &str = r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#;

    const INPUT_THREE: &str = r#"#####
#####
#####
#####
#####"#;

    const INPUT_FOUR: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    const INPUT_FIVE: &str = r#"#######
#######
#######
#######
#######
#######
#######"#;

    const INPUT_SIX: &str = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#;

    const INPUT_SEVEN: &str = r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#;

    #[test]
    fn input_one() {
        assert_eq!(get_total_squares(INPUT_ONE.to_string()), 1);
    }

    #[test]
    fn input_two() {
        assert_eq!(get_total_squares(INPUT_TWO.to_string()), 2);
    }

    #[test]
    fn input_three() {
        assert_eq!(get_total_squares(INPUT_THREE.to_string()), 30);
    }

    #[test]
    fn input_four() {
        assert_eq!(get_total_squares(INPUT_FOUR.to_string()), 5);
    }

    #[test]
    fn input_five() {
        assert_eq!(get_total_squares_two(INPUT_FIVE.to_string()), 196);
    }

    #[test]
    fn input_six() {
        assert_eq!(get_total_squares_two(INPUT_SIX.to_string()), 6);
    }

    #[test]
    fn input_seven() {
        assert_eq!(get_total_squares_two(INPUT_SEVEN.to_string()), 6);
    }
}
