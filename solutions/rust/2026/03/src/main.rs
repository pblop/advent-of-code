mod rust_runner;

use rust_runner::runner;

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let grid = input_data.split("\n")
        .map(|x| x.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    let height = grid.len();
    let width = grid[0].len();

    let mut trees = Vec::new();
    let mut trees_sparse: Vec<Vec<(usize, usize)>> = Vec::new();
    for y in 0..height {
        trees_sparse.push(Vec::new());
        for x in 0..width {
            if grid[y][x] == '#' {
                trees.push((x,y));
                trees_sparse[y].push((x,y));
            }
        }
    }

    let mut found_squares = 0;
    for ti in 0..height {
        for tj in 0..trees_sparse[ti].len() {
            // ti == ty
            let (tx, ty) = trees_sparse[ti][tj];
            // we have a tree, (tx,ty).
            // now we look for all trees in the same row. those are all possible
            // squares.
            // for those, given we know the side length, we can calculate the position
            // of the other two trees. if those exist, we have 1 square. we continue this way and
            // hope we don't go ahead and find the same square twice :p

            let remaining = &trees_sparse[ti][(tj+1)..];
            for (ux, uy) in remaining { // u because u goes after t(ree)
                // this must be positive, u is after t in the line
                let side_len = ux - tx; 

                let (vx, vy) = (tx, ty+side_len);
                //eprintln!("{tx},{ty} => {vx},{vy}");
                if vy >= height || grid[vy][vx] != '#' {
                    // tree not found :(
                    continue;
                }
                let (wx, wy) = (ux, uy+side_len);
                if vx >= width || grid[wy][*wx] != '#' {
                    // tree not found :(
                    continue;
                }

                found_squares+=1;
            }
        }
    }

    found_squares 
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    let grid = input_data.split("\n")
        .map(|x| x.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    let height = grid.len();
    let width = grid[0].len();

    let iheight = height as i64;
    let iwidth = width as i64;

    let mut trees = Vec::new();
    let mut trees_sparse: Vec<Vec<(usize, usize)>> = Vec::new();
    for y in 0..height {
        trees_sparse.push(Vec::new());
        for x in 0..width {
            if grid[y][x] == '#' {
                trees.push((x,y));
                trees_sparse[y].push((x,y));
            }
        }
    }

    let mut found_squares = 0;
    for ti in 0..trees.len() {
        let (tx, ty) = trees[ti];
        // we have a tree, (tx,ty).
        // now we look for all other trees? i guess...
        // for those, given we know the side length(now a 2d vec), we can calculate the position
        // of the other two trees. if those exist, we have 1 square. 
        // we continue this way and hope we don't go ahead and find the same square twice :p (this
        // last part is now more important than before, i have no clue if i'll need to do anything
        // else)
        //eprintln!("T1: {tx},{ty}");

        let remaining = &trees[(ti+1)..];
        for (ux, uy) in remaining { // u because u goes after t(ree)
            //eprintln!("  T2: {ux},{uy}");
            // this may be negative
            let side_len = (*ux as i64 - tx as i64, *uy as i64 - ty as i64); 
            let (lenx, leny) = side_len;

            // maybe even -lenx, -leny
            let (vx, vy) = (tx as i64 -leny, ty as i64 +lenx);
            //eprintln!("    T3: {vx},{vy}");
            //eprintln!("{tx},{ty} => {vx},{vy}");
            if vx < 0 || vx >= iwidth || vy < 0 || vy >= iheight || grid[vy as usize][vx as usize] != '#' {
                // tree not found :(
                continue;
            }
            let (wx, wy) = (*ux as i64 -leny, *uy as i64 +lenx);
            //eprintln!("    T4: {wx},{wy}");
            if wx < 0 || wx >= iwidth || wy < 0 || wy >= iheight ||  grid[wy as usize][wx as usize] != '#' {
                // tree not found :(
                continue;
            }

            found_squares+=1;
        }
    }

    // 
    found_squares /2
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
