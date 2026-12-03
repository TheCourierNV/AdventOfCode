use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read input file");

    println!("Part one: {}", part_one(&input));
    println!("Part two: {}", part_two(&input));
}

fn parse_input(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|raw_forest_row| {
            raw_forest_row
                .chars()
                .map(|tree_symbol| tree_symbol == '#')
                .collect()
        })
        .collect()
}

fn part_one(input: &str) -> u32 {
    let forest_map = parse_input(input);

    let forest_y_size = forest_map.len();
    let forest_x_size = forest_map[0].len();

    let mut total_squares = 0;

    for y in 0..forest_y_size {
        for x in 0..forest_x_size {
            let mut square_size = 1;

            while x + square_size < forest_x_size && y + square_size < forest_y_size {
                if forest_map[y][x]
                    && forest_map[y][x + square_size]
                    && forest_map[y + square_size][x]
                    && forest_map[y + square_size][x + square_size]
                {
                    total_squares += 1;
                }

                square_size += 1;
            }
        }
    }

    total_squares
}

// Algorithm idea:
//
// Basically, to detect a rotated square, I trace a segment, that will represent a side of an
// hypothetical square, rotate it 4 times by 90 degrees, and see if the path traced by that happens
// to land on 4 trees. If so, they must be the corners of a valid square.
//
// This function basically bruteforces every possible segment, at the position of every tree in the
// map, and sums up the detected squares.
fn part_two(input: &str) -> u32 {
    let forest_map = parse_input(input);

    let forest_y_size = forest_map.len();
    let forest_x_size = forest_map[0].len();

    let mut total_squares = 0;

    for y in 0..forest_y_size {
        for x in 0..forest_x_size {
            // Skip this position if it doesn't have a tree, because then it can't possibly
            // be a corner of a square
            if !forest_map[y][x] {
                continue;
            }

            total_squares += count_squares_that_include_this_tree(
                &forest_map,
                &(forest_x_size, forest_y_size),
                &(x, y),
            );
        }
    }

    // Each square is going to be counted 4 times (once for each corner), so we divide by 4 to get the correct result
    total_squares / 4
}

fn rotate_segment_90_deg(segment: (isize, isize)) -> (isize, isize) {
    let (x, y) = segment;

    (-y, x)
}

fn count_squares_that_include_this_tree(
    forest_map: &Vec<Vec<bool>>,
    forest_size: &(usize, usize),
    tree_position: &(usize, usize),
) -> u32 {
    let max_offset_y;
    let min_offset_y;

    let max_offset_x;
    let min_offset_x;

    {
        let x = tree_position.0 as isize;
        let y = tree_position.1 as isize;

        let forest_size_x = forest_size.0 as isize;
        let forest_size_y = forest_size.1 as isize;

        // These bounds mean that the offsets will, at most, reach the edges of the map
        max_offset_y = forest_size_y - y;
        min_offset_y = -y;
        max_offset_x = forest_size_x - x;
        min_offset_x = -x;
    }

    let mut total_squares = 0;

    for segment_y in min_offset_y..max_offset_y {
        for segment_x in min_offset_x..max_offset_x {
            if segment_traces_square(
                forest_map,
                forest_size,
                tree_position,
                &(segment_x, segment_y),
            ) {
                total_squares += 1;
            }
        }
    }

    total_squares
}

fn segment_traces_square(
    forest_map: &Vec<Vec<bool>>,
    forest_size: &(usize, usize),
    position: &(usize, usize),
    segment: &(isize, isize),
) -> bool {
    let (mut segment_x, mut segment_y) = *segment;

    let mut x = position.0 as isize;
    let mut y = position.1 as isize;

    let forest_size_x = forest_size.0 as isize;
    let forest_size_y = forest_size.1 as isize;

    // 1x1 squares don't count
    if segment_x == 0 && segment_y == 0 {
        return false;
    }

    // Rotate the segment 4 times and see if it lines up with a square in the forest
    for _ in 0..3 {
        y += segment_y;
        x += segment_x;

        if x < 0 || x >= forest_size_x || y < 0 || y >= forest_size_y {
            return false;
        }

        if !forest_map[y as usize][x as usize] {
            return false;
        }

        (segment_x, segment_y) = rotate_segment_90_deg((segment_x, segment_y));
    }

    // Found a square!
    true
}
