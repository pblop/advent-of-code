mod rust_runner;

use std::{iter::zip, time::Instant};

use rust_runner::runner;

#[derive(Debug, Clone)]
struct Region {
    width: usize,
    length: usize,
    indices: Vec<usize>,
    to_place: Vec<usize>,
}
impl Region {
    fn parse(input: &str) -> Region {
        let (dims, indices) = input.split_once(": ").unwrap();
        let (width, length) = dims.split_once('x').unwrap();
        let width: usize = width.parse().unwrap();
        let length: usize = length.parse().unwrap();
        let indices: Vec<usize> = indices.split(' ').map(|s| s.parse().unwrap()).collect();
        let to_place = indices
            .clone()
            .iter()
            .enumerate()
            .flat_map(|(i, &idx)| vec![i; idx])
            .collect();
        Region {
            width,
            length,
            indices,
            to_place,
        }
    }
}

struct Shape {
    rotations: Vec<Vec<Vec<char>>>, // all 4 rotations (0, 90, 180, 270 degrees, clockwise)
    // rotations_u64: Vec<Vec<u64>>,   // bitmask representation of each rotation
    squares: usize,
}

impl Shape {
    fn new(grid: Vec<Vec<char>>) -> Shape {
        let squares = grid
            .iter()
            .map(|row| row.iter().filter(|&&c| c == '#').count())
            .sum();
        let rot90r = Shape::rotate_right(&grid);
        let rot180r = Shape::rotate_right(&rot90r);
        let rot270r = Shape::rotate_right(&rot180r);
        let fgrid = Shape::flip(&grid);
        let frot90r = Shape::flip(&rot90r);
        let frot180r = Shape::flip(&rot180r);
        let frot270r = Shape::flip(&rot270r);
        let rotations = vec![
            grid, rot90r, rot180r, rot270r, fgrid, frot90r, frot180r, frot270r,
        ];
        Shape { rotations, squares }
    }
    fn rotate_right(grid: &Vec<Vec<char>>) -> Vec<Vec<char>> {
        let n = grid.len();
        let m = grid[0].len();
        let mut new_grid = vec![vec![' '; n]; m];
        for i in 0..n {
            for j in 0..m {
                new_grid[j][n - 1 - i] = grid[i][j];
            }
        }
        new_grid
    }
    fn flip(grid: &Vec<Vec<char>>) -> Vec<Vec<char>> {
        let n = grid.len();
        let m = grid[0].len();
        let mut new_grid = vec![vec![' '; m]; n];
        for i in 0..n {
            for j in 0..m {
                new_grid[i][m - 1 - j] = grid[i][j];
            }
        }
        new_grid
    }
}

fn parse_part1_input(input_data: &str) -> (Vec<Shape>, Vec<Region>) {
    let mut lines = input_data.lines();
    let mut shapes = Vec::new();
    let mut regions = Vec::new();
    loop {
        match lines.next() {
            None => break,
            // what kind of line is this?
            Some(line) if line.contains('x') => {
                // one of the regions
                regions.push(Region::parse(line));
            }
            Some(line) => {
                let mut shape = Vec::new();
                // the shapes appear to be 3x3 in the puzzle input as well
                for i in 0..3 {
                    shape.push(lines.next().unwrap().chars().collect::<Vec<char>>());
                }
                lines.next(); // get the blank line
                shapes.push(Shape::new(shape));
            }
        }
    }
    (shapes, regions)
}

fn backtrack1(
    shapes: &Vec<Shape>,
    to_place_idx: usize,
    region: &Region,
    map: &mut Vec<Vec<char>>,
    remaining_empty: usize,
    placed: &mut Vec<usize>,
) -> bool {
    if region.to_place.len() == placed.len() {
        return true;
    }

    let shape_idx = region.to_place[to_place_idx];
    let shape = &shapes[shape_idx];

    // pruning: not enough space left
    let mut remaining_empty = remaining_empty;
    if remaining_empty < shape.squares {
        return false;
    }

    // pruning: empty islands too small
    for row in 0..region.length {
        for col in 0..region.width {
            if map[row][col] == '.' {
                // flood fill
                let mut stack = vec![(row, col)];
                let mut island_size = 0;
                while let Some((r, c)) = stack.pop() {
                    if r >= region.length || c >= region.width || map[r][c] != '.' {
                        continue;
                    }
                    island_size += 1;
                    map[r][c] = 'v'; // visited
                    stack.push((r + 1, c));
                    stack.push((r - 1, c));
                    stack.push((r, c + 1));
                    stack.push((r, c - 1));
                }
                // restore visited
                for r in 0..region.length {
                    for c in 0..region.width {
                        if map[r][c] == 'v' {
                            map[r][c] = '.';
                        }
                    }
                }
                if island_size < shape.squares {
                    return false;
                }
            }
        }
    }

    // try all rotations and rotations
    for shape_grid in &shape.rotations {
        // eprintln!(
        //     "trying to place shape {} rotation {} at step {}",
        //     shape_idx,
        //     rotation * 90,
        //     to_place_idx
        // );
        let shape_height = shape_grid.len();
        let shape_width = shape_grid[0].len();
        // try all positions in the region
        for row in 0..=(region.length - shape_height) {
            for col in 0..=(region.width - shape_width) {
                // check if it fits
                let mut fits = true;
                for i in 0..shape_height {
                    for j in 0..shape_width {
                        if shape_grid[i][j] == '#' && map[row + i][col + j] == '#' {
                            fits = false;
                            break;
                        }
                    }
                    if !fits {
                        break;
                    }
                }
                if fits {
                    // place the shape
                    for i in 0..shape_height {
                        for j in 0..shape_width {
                            if shape_grid[i][j] == '#' {
                                map[row + i][col + j] = '#';
                            }
                        }
                    }
                    remaining_empty -= shape.squares;
                    placed.push(shape_idx);
                    if backtrack1(
                        shapes,
                        to_place_idx + 1,
                        region,
                        map,
                        remaining_empty,
                        placed,
                    ) {
                        return true;
                    }
                    remaining_empty += shape.squares;
                    placed.pop();
                    // remove the shape
                    for i in 0..shape_height {
                        for j in 0..shape_width {
                            if shape_grid[i][j] == '#' {
                                map[row + i][col + j] = ' ';
                            }
                        }
                    }
                }
            }
        }
    }

    false
}

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let (shapes, regions) = parse_part1_input(input_data);
    let mut sum = 0;
    eprintln!("regions len: {}", regions.len());
    for (region_idx, region) in regions.iter().enumerate() {
        eprintln!(
            "region: {}x{} to_place: {:?} ({}/{})",
            region.width,
            region.length,
            region.to_place.len(),
            region_idx + 1,
            regions.len()
        );

        let fast_accept_start = Instant::now();
        // fast accept: check if region is big enough to hold all shapes
        let to_place_amt = region.to_place.len();
        let full_width = to_place_amt * 3; // each shape is 3 wide
        let full_length = to_place_amt * 3; // each shape is 3 long

        if region.width >= full_width || region.length >= full_length {
            // region big enough to hold all shapes directly
            eprintln!("  fast accept: {:?}", fast_accept_start.elapsed());
            sum += 1;
            continue;
        } else {
            eprintln!("  fast accept: {:?}", fast_accept_start.elapsed());
        }

        let fast_reject_start = Instant::now();
        // fast reject: check if total squares of shapes to place fit in region
        let total_squares: usize = region.to_place.iter().map(|&idx| shapes[idx].squares).sum();
        if total_squares > region.width * region.length {
            // not enough space to hold all shapes
            eprintln!("  fast reject: {:?}", fast_reject_start.elapsed());
            continue;
        } else {
            eprintln!("  fast reject: {:?}", fast_reject_start.elapsed());
        }

        let computation_start = Instant::now();
        eprint!(
            "  computating ({}/{}, {:.2}%) ",
            total_squares,
            region.width * region.length,
            total_squares as f64 / (region.width * region.length) as f64 * 100.0
        );
        // check if total squares of shapes to place fit in region
        let result = backtrack1(
            &shapes,
            0,
            region,
            &mut vec![vec!['.'; region.width]; region.length],
            region.width * region.length,
            &mut Vec::new(),
        );
        eprintln!("took: {:?}", computation_start.elapsed());
        if result {
            sum += 1;
        }
    }
    // for shape in &shapes {
    //     eprintln!("r0  r90 180 270");
    //     for (row1, (row2, (row3, row4))) in zip(
    //         &shape.rotations[0],
    //         zip(
    //             &shape.rotations[1],
    //             zip(&shape.rotations[2], &shape.rotations[3]),
    //         ),
    //     ) {
    //         eprintln!(
    //             "{} {} {} {}",
    //             row1.iter().collect::<String>(),
    //             row2.iter().collect::<String>(),
    //             row3.iter().collect::<String>(),
    //             row4.iter().collect::<String>()
    //         );
    //     }
    //     eprintln!();
    // }
    sum
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    -1
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
