mod rust_runner;

use std::{collections::{HashMap, HashSet, VecDeque}, fmt::Display};

use rust_runner::runner;

type Grid = Vec<Vec<char>>;
type AtReturnType = char;

fn draw_2d_vec(v: &Grid) {
    for line in v {
        eprintln!("{}", line.iter().fold("".to_owned(), |acc, e| format!("{acc}{e}")));
    }
    eprintln!();
}

trait GridAt {
    fn at_diff(&self, x: usize, y: usize, xdiff: isize, ydiff: isize) -> AtReturnType;
    fn at_top(&self, x: usize, y: usize) -> AtReturnType;
    fn at_bot(&self, x: usize, y: usize) -> AtReturnType;
    fn at_left(&self, x: usize, y: usize) -> AtReturnType;
    fn at_right(&self, x: usize, y: usize) -> AtReturnType;
    fn at_cardinal(&self, x: usize, y: usize) -> Vec<AtReturnType>;
}

impl GridAt for Grid {
    fn at_diff(&self, x: usize, y: usize, xdiff: isize, ydiff: isize) -> AtReturnType {
        let nx = y as isize + ydiff;
        let ny = x as isize+xdiff;
        if nx < 0 || ny < 0 || nx as usize >= self[0].len() || ny as usize >= self.len() {
            //None
            '#' // basically the same not being as being '#'
        } else {
            //Some(self[nx as usize][ny as usize])
            self[nx as usize][ny as usize]
        }
    }
    fn at_top(&self, x: usize, y: usize) -> AtReturnType {
        self.at_diff(x, y, 0, -1)
    }
    fn at_bot(&self, x: usize, y: usize) -> AtReturnType {
        self.at_diff(x, y, 0, 1)
    }
    fn at_left(&self, x: usize, y: usize) -> AtReturnType {
        self.at_diff(x, y, -1, 0)
    }
    fn at_right(&self, x: usize, y: usize) -> AtReturnType {
        self.at_diff(x, y, 1, 0)
    }
    fn at_cardinal(&self, x: usize, y: usize) -> Vec<AtReturnType> {
        vec![
            self.at_top(y,x),
            self.at_bot(y,x),
            self.at_left(x, y),
            self.at_right(x, y)
        ]
    }
}

fn do_corners(grid: &mut Grid) -> usize {
    let mut changes = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] != '.' {
                continue;
            }

            let top = grid.at_top(x,y);
            let bot  = grid.at_bot(x,y);
            let left = grid.at_left(x, y);
            let right = grid.at_right(x, y);

            // can connect to top? bottom? left? right?
            let cc_top =   top   == '|' || top   == 'F' || top   == '7' || top   == '.';
            let cc_bot =   bot   == '|' || bot   == 'L' || bot   == 'J' || bot   == '.';
            let cc_left =  left  == '-' || left  == 'F' || left  == 'L' || left  == '.';
            let cc_right = right == '-' || right == '7' || right == 'J' || right == '.';

            // is connected to 
            let is_top =   top   == '|' || top   == 'F' || top   == '7';
            let is_bot =   bot   == '|' || bot   == 'L' || bot   == 'J';
            let is_left =  left  == '-' || left  == 'F' || left  == 'L';
            let is_right = right == '-' || right == '7' || right == 'J';

            // current char
            let cur = &mut grid[y][x];

            let count_possible_connections = cc_top as u32 + cc_bot as u32 + cc_left as u32 + cc_right as u32;
            let count_real_connections = is_top as u32 + is_bot as u32 + is_left as u32 + is_right as u32;
            if count_possible_connections == 2 {
                // this is a corner (or a straight line)
                if      cc_top   && cc_bot   { *cur = '|'; } // vertical trace
                else if cc_right && cc_left  { *cur = '-'; } // horizontal trace
                else if cc_right && cc_bot   { *cur = 'F'; } // below, right
                else if cc_top   && cc_right { *cur = 'L'; } // above, right
                else if cc_left  && cc_bot   { *cur = '7'; } // above, right
                else if cc_top   && cc_left  { *cur = 'J'; } // above, left
                else {
                    panic!("two connections...? how?");
                }

                changes += 1;
            } else if count_real_connections == 2 {
                // this is also a corner (or a straight line)
                if      is_top   && is_bot   { *cur = '|'; } // vertical trace
                else if is_right && is_left  { *cur = '-'; } // horizontal trace
                else if is_right && is_bot   { *cur = 'F'; } // below, right
                else if is_top   && is_right { *cur = 'L'; } // above, right
                else if is_left  && is_bot   { *cur = '7'; } // above, right
                else if is_top   && is_left  { *cur = 'J'; } // above, left
                else {
                    panic!("two connections...? how?");
                }

                changes += 1;
            }

        }
    }

    changes
}

fn calculate_print_time(grid: &Grid) -> usize {
    let mut total = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let base = match grid[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,

                '.' | '#' => continue,
                _ => panic!("invalid char :(")
            };
            let position_factor = 1 + y + 1000 * x;

            total += base * position_factor;
        }
    }
    total
}

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let mut grid: Grid = input_data.split("\n")
        .map(|line| line.chars().collect())
        .collect();

    draw_2d_vec(&grid);
    while let changes = do_corners(&mut grid) && changes != 0 {
        eprintln!("changes: {changes}");
        draw_2d_vec(&grid);
    }
    eprintln!("finished");
    draw_2d_vec(&grid);
    let time = calculate_print_time(&grid);

    time as i64
}

type Vec2 = (usize, usize);
fn generate_possibilities(grid: &Grid) -> HashMap<Vec2, Vec<char>> {
    let mut poss_for: HashMap<Vec2, Vec<char>> = HashMap::new();
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] != '.' {
                continue;
            }

            let top = grid.at_top(x,y);
            let bot  = grid.at_bot(x,y);
            let left = grid.at_left(x, y);
            let right = grid.at_right(x, y);

            // can connect to top? bottom? left? right?
            let cc_top =   top   == '|' || top   == 'F' || top   == '7' || top   == '.';
            let cc_bot =   bot   == '|' || bot   == 'L' || bot   == 'J' || bot   == '.';
            let cc_left =  left  == '-' || left  == 'F' || left  == 'L' || left  == '.';
            let cc_right = right == '-' || right == '7' || right == 'J' || right == '.';

            // is connected to 
            let is_top =   top   == '|' || top   == 'F' || top   == '7';
            let is_bot =   bot   == '|' || bot   == 'L' || bot   == 'J';
            let is_left =  left  == '-' || left  == 'F' || left  == 'L';
            let is_right = right == '-' || right == '7' || right == 'J';

            let count_possible_connections = cc_top as u32 + cc_bot as u32 + cc_left as u32 + cc_right as u32;
            let count_real_connections = is_top as u32 + is_bot as u32 + is_left as u32 + is_right as u32;

            let mut possibilities = Vec::new();
            if cc_top   && cc_bot   && !is_left  && !is_right { possibilities.push('|'); } // vertical trace
            if cc_right && cc_left  && !is_top   && !is_bot   { possibilities.push('-'); } // horizontal trace
            if cc_right && cc_bot   && !is_left  && !is_top   { possibilities.push('F'); } // below, right
            if cc_top   && cc_right && !is_left  && !is_bot   { possibilities.push('L'); } // above, right
            if cc_left  && cc_bot   && !is_right && !is_top   { possibilities.push('7'); } // above, right
            if cc_top   && cc_left  && !is_right && !is_bot   { possibilities.push('J'); } // above, left
            //eprintln!("{x},{y} = {}", possibilities.len());
            poss_for.insert((x,y), possibilities);

            //if count_real_connections == 2 {
            //    // this is also a corner (or a straight line)
            //    if      is_top   && is_bot   { *cur = '|'; } // vertical trace
            //    else if is_right && is_left  { *cur = '-'; } // horizontal trace
            //    else if is_right && is_bot   { *cur = 'F'; } // below, right
            //    else if is_top   && is_right { *cur = 'L'; } // above, right
            //    else if is_left  && is_bot   { *cur = '7'; } // above, right
            //    else if is_top   && is_left  { *cur = 'J'; } // above, left
            //    else {
            //        panic!("two connections...? how?");
            //    }
            //
            //    changes += 1;
            //}
        }
    }

    poss_for
}

fn calc_possibilities_vec(grid: &Grid, pos: Vec2) -> Vec<char> {
    let (x,y) = pos;

    let top = grid.at_top(x,y);
    let bot  = grid.at_bot(x,y);
    let left = grid.at_left(x, y);
    let right = grid.at_right(x, y);

    // can connect to top? bottom? left? right?
    let cc_top =   top   == '|' || top   == 'F' || top   == '7' || top   == '.';
    let cc_bot =   bot   == '|' || bot   == 'L' || bot   == 'J' || bot   == '.';
    let cc_left =  left  == '-' || left  == 'F' || left  == 'L' || left  == '.';
    let cc_right = right == '-' || right == '7' || right == 'J' || right == '.';

    // is connected to 
    let is_top =   top   == '|' || top   == 'F' || top   == '7';
    let is_bot =   bot   == '|' || bot   == 'L' || bot   == 'J';
    let is_left =  left  == '-' || left  == 'F' || left  == 'L';
    let is_right = right == '-' || right == '7' || right == 'J';

    let count_possible_connections = cc_top as u32 + cc_bot as u32 + cc_left as u32 + cc_right as u32;
    let count_real_connections = is_top as u32 + is_bot as u32 + is_left as u32 + is_right as u32;

    let mut possibilities = Vec::new();
    if cc_top   && cc_bot   && !is_left  && !is_right { possibilities.push('|'); } // vertical trace
    if cc_right && cc_left  && !is_top   && !is_bot   { possibilities.push('-'); } // horizontal trace
    if cc_right && cc_bot   && !is_left  && !is_top   { possibilities.push('F'); } // below, right
    if cc_top   && cc_right && !is_left  && !is_bot   { possibilities.push('L'); } // above, right
    if cc_left  && cc_bot   && !is_right && !is_top   { possibilities.push('7'); } // above, right
    if cc_top   && cc_left  && !is_right && !is_bot   { possibilities.push('J'); } // above, left
    //eprintln!("{x},{y} = {}", possibilities.len());
    possibilities
}
fn calc_possibilities_for(grid: &Grid, poss_for: &mut HashMap<Vec2, Vec<char>>, pos: Vec2) {
    let (x,y) = pos;
    if grid[y][x] != '.' {
        return;
    }

    let top = grid.at_top(x,y);
    let bot  = grid.at_bot(x,y);
    let left = grid.at_left(x, y);
    let right = grid.at_right(x, y);

    // can connect to top? bottom? left? right?
    let cc_top =   top   == '|' || top   == 'F' || top   == '7' || top   == '.';
    let cc_bot =   bot   == '|' || bot   == 'L' || bot   == 'J' || bot   == '.';
    let cc_left =  left  == '-' || left  == 'F' || left  == 'L' || left  == '.';
    let cc_right = right == '-' || right == '7' || right == 'J' || right == '.';

    // is connected to 
    let is_top =   top   == '|' || top   == 'F' || top   == '7';
    let is_bot =   bot   == '|' || bot   == 'L' || bot   == 'J';
    let is_left =  left  == '-' || left  == 'F' || left  == 'L';
    let is_right = right == '-' || right == '7' || right == 'J';

    let count_possible_connections = cc_top as u32 + cc_bot as u32 + cc_left as u32 + cc_right as u32;
    let count_real_connections = is_top as u32 + is_bot as u32 + is_left as u32 + is_right as u32;

    let mut possibilities = Vec::new();
    if cc_top   && cc_bot   && !is_left  && !is_right { possibilities.push('|'); } // vertical trace
    if cc_right && cc_left  && !is_top   && !is_bot   { possibilities.push('-'); } // horizontal trace
    if cc_right && cc_bot   && !is_left  && !is_top   { possibilities.push('F'); } // below, right
    if cc_top   && cc_right && !is_left  && !is_bot   { possibilities.push('L'); } // above, right
    if cc_left  && cc_bot   && !is_right && !is_top   { possibilities.push('7'); } // above, right
    if cc_top   && cc_left  && !is_right && !is_bot   { possibilities.push('J'); } // above, left
    //eprintln!("{x},{y} = {}", possibilities.len());
    poss_for.insert((x,y), possibilities);
}
fn update_possibilities(grid: &Grid, poss_for: &mut HashMap<Vec2, Vec<char>>, current: Vec2) {
    // we changed 'current'.
    // we only need to recompute the possibilities of the four touching nodes.
    // we could be smarter than this and only update exactly what needs to be updated, but i think
    // most of the speed gain will be captured by this.
    let (x,y) = current;
    if y != 0 {
        calc_possibilities_for(grid, poss_for, (x,y-1));
    }
    if y != grid.len()-1 {
        calc_possibilities_for(grid, poss_for, (x,y+1));
    }
    if x != 0 {
        calc_possibilities_for(grid, poss_for, (x-1,y));
    }
    if x != grid[0].len()-1 {
        calc_possibilities_for(grid, poss_for, (x+1,y));
    }
}

fn draw_2d_vec_any<T : Display>(v: &Vec<Vec<T>>) {
    for line in v {
        eprintln!("{}", line.iter().fold("".to_owned(), |acc, e| format!("{acc}{e}")));
    }
    eprintln!();
}
enum CycleSolution {
    Cycle,
    Nothing,
    Solution
}
fn fill_adjacency_matrix(grid: &Grid, ordered_vertices: &Vec<Vec2>, numbered_vertices: &Vec<Vec<i64>>, adj: &mut Vec<Vec<usize>>) {
    // let's fill the adjacency matrix
    for i in 0..ordered_vertices.len() {
        update_adjacency_matrix(grid, numbered_vertices, adj, ordered_vertices[i]);
    }
}
fn update_adjacency_matrix_surrounding(grid: &Grid, numbered_vertices: &Vec<Vec<i64>>, adj: &mut Vec<Vec<usize>>, current: Vec2) {
    // when we switch a position from '.' to anything else. it starts being counted in the adjacency
    // matrix. this means tiles next to it now connect to it. so we must update those, as well as
    // itself.
    update_adjacency_matrix(grid, numbered_vertices, adj, current);

    let (x,y) = current;
    if x > 0 {
        update_adjacency_matrix(grid, numbered_vertices, adj, (x-1, y));
    }
    if x < grid[0].len()-1 {
        update_adjacency_matrix(grid, numbered_vertices, adj, (x+1, y));
    }
    if y > 0 {
        update_adjacency_matrix(grid, numbered_vertices, adj, (x, y-1));
    }
    if y < grid.len()-1 {
        update_adjacency_matrix(grid, numbered_vertices, adj, (x, y+1));
    }
}
fn update_adjacency_matrix(grid: &Grid, 
    numbered_vertices: &Vec<Vec<i64>>, adj: &mut Vec<Vec<usize>>, current: Vec2) {
    // given a current, we only need to update its adjacency row.
    let (x,y) = current;
    let i = numbered_vertices[y][x] as usize;

    macro_rules! above { () => { (x,y-1) }; }
    macro_rules! below { () => { (x,y+1) }; }
    macro_rules! left  { () => { (x-1,y) }; }
    macro_rules! right { () => { (x+1,y) }; }

    let connected = match grid[y][x] {
        '-' => (left!() , right!()),
        '|' => (above!(), below!()),
        'F' => (below!(), right!()),
        '7' => (below!(), left!()),
        'L' => (above!(), right!()),
        'J' => (above!(), left!()),
        _ => return,
    };
    let (con0x, con0y) = connected.0;
    let con0i = numbered_vertices[con0y][con0x];
    let (con1x, con1y) = connected.1;
    let con1i = numbered_vertices[con1y][con1x];
    if con0i < 0 || con1i < 0 {
        panic!("connected 0 or connected 1 not in numbered_vertices");
    }

    adj[i].clear();
    if grid[con0y][con0x] != '.' {
        adj[i].push(con0i as usize);
    }
    if grid[con1y][con1x] != '.' {
        adj[i].push(con1i as usize);
    }
    adj[i].sort();
}

fn compare_adj(grid: &Grid, num_empty: usize, ordered_vertices: &Vec<Vec2>, numbered_vertices: &Vec<Vec<i64>>,
    adj: &mut Vec<Vec<usize>>) {
    eprintln!("this is the resulting adj matrix comparison");
    draw_2d_vec_formatted(grid);
    let prev = adj.clone();
    eprintln!("    adjacency matrix is: {adj:?}");
    fill_adjacency_matrix(grid, ordered_vertices, numbered_vertices, adj);
    eprintln!("new adjacency matrix is: {adj:?}");
    for i in 0..adj.len(){
        if prev[i].len() != adj[i].len() {
            eprintln!("  {i} ({:?}) differs: prev: {:?}, new: {:?}", ordered_vertices[i], prev[i], adj[i]);
            continue;
        }
        for j in 0..adj[i].len() {
            if prev[i][j] != adj[i][j] {
                eprintln!("  {i} ({:?}) differs: prev: {:?}, new: {:?}", ordered_vertices[i], prev[i], adj[i]);
                break;
            }
        }
    }
}

fn is_cycle(grid: &Grid, num_empty: usize, ordered_vertices: &Vec<Vec2>, numbered_vertices: &Vec<Vec<i64>>,
    adj: &mut Vec<Vec<usize>>) ->CycleSolution{
    //let num_vertices = grid.len() * grid.len() - num_empty;
    let num_vertices = ordered_vertices.len();
    assert_eq!(num_vertices, grid.len() * grid.len() - num_empty);

    fill_adjacency_matrix(grid, ordered_vertices, numbered_vertices, adj);
    //eprintln!("{adj:?}");

    let mut visited = vec![false; num_vertices];
    //let mut parent = vec![-1; num_vertices];
    for u in 0..num_vertices {
        if !visited[u] {
            if dfs_cycle(u, &adj, &mut visited, -1) {
                //eprintln!("return true");
                // ok, it's a cycle but did we visit every vertex. if so, we finished.
                return if visited.into_iter().all(|x| x) {
                    CycleSolution::Solution
                } else {
                    CycleSolution::Cycle
                }
            }
        }
    }

    CycleSolution::Nothing
}

// this is from https://www.geeksforgeeks.org/dsa/detect-cycle-undirected-graph/
fn dfs_cycle(v: usize, adj: &Vec<Vec<usize>>, visited: &mut Vec<bool>, parent: i64) -> bool {
    //eprintln!("in {v}. parent={parent}");
    // mark current as visited
    visited[v] = true;

    // then for all adjacent vertices
    for i in &adj[v] {
        //eprintln!("{v}: {i} in adj[{v}]={:?} visited = {}, parent={}", adj[v], visited[*i], parent);
        // if that vertex hasnt been visited, recur for it
        if !visited[*i] {
            if dfs_cycle(*i, adj, visited, v as i64) {
                return true;
            }
        }

        // if the adjacent vertex was visited, and is not parent of the 
        // current vertex, we have a cycle on our hands.
        else if *i as i64 != parent {
            return true;
        }
    }

    false
}

// this was close...
//fn is_cycle(grid: &Grid, num_empty: usize) -> bool {
//    let mut visited_grid: Vec<Vec<usize>> = vec![vec![0; grid[0].len()]; grid.len()];
//    let mut open: VecDeque<Vec2> = VecDeque::new();
//    let mut visited_count = 0;
//    let mut initial = (0,0);
//
//    // find starting point.
//    for y in 0..grid.len() {
//        for x in 0..grid[0].len() {
//            if grid[y][x] != '#' {
//                open.push_back((x,y));
//                initial = (x,y);
//                break;
//            }
//        }
//        if open.len() > 1 {
//            break;
//        }
//    }
//
//    // we go clockwise
//
//    while open.len() > 0 {
//        let current = open.pop_front().expect("couldn't pop????");
//        // we took one.
//        let (x,y) = current;
//        //eprintln!("we popped {current:?} ({})", grid[y][x]);
//        if visited_grid[y][x] > 0 || grid[y][x] == '.'{
//            continue;
//        }
//        visited_grid[y][x] += 1;
//        visited_count += 1;
//        //draw_2d_vec_any(&visited_grid);
//
//        // now we need to find the two points connected to it, and add them
//        // to open.
//
//        // we've done everything correctly at the edges, so we cannot have a
//        // pipe into the void, we're fine substracting here. it won't ever get
//        // over the edges
//        macro_rules! above { () => { (x,y-1) }; }
//        macro_rules! below { () => { (x,y+1) }; }
//        macro_rules! left  { () => { (x-1,y) }; }
//        macro_rules! right { () => { (x+1,y) }; }
//
//        let connected = match grid[y][x] {
//            '-' => (left!() , right!()),
//            '|' => (above!(), below!()),
//            'F' => (below!(), right!()),
//            '7' => (below!(), left!()),
//            'L' => (above!(), right!()),
//            'J' => (above!(), left!()),
//            c => panic!("invalid char {c} in grid")
//        };
//        let (c0x, c0y) = connected.0;
//        let (c1x, c1y) = connected.1;
//
//        // we're in a cycle if both positions were reached before, and one of
//        // them isn't the initial one.
//        if visited_grid[c0y][c0x] == 1 && visited_grid[c1y][c1x] == 1 &&
//           // and this isn't the initial one
//           (c0x != initial.0 || c0y != initial.1) &&
//           // and this isn't the initial one
//           (c1x != initial.0 || c1y != initial.1) {
//            eprintln!("we have already visited two of them...");
//            //eprintln!("current: {x},{y}");
//            //eprintln!("c0: {:?}, c1: {:?}", connected.0, connected.1);
//            //eprintln!("{visited_count}, {}", grid.len()*grid.len());
//            //eprintln!("{}, {}, {}, {}", visited_grid[c0y][c0x] == 1 , visited_grid[c1y][c1x] == 1,
//           //(c0x != initial.0 || c0y != initial.1),
//           //(c1x != initial.0 || c1y != initial.1));
//    //eprintln!("visited: {visited_count}");
//    //eprintln!("open: {open:?} ({})", open.len());
//    //eprintln!("visited grid: {visited_grid:?}");
//    //draw_2d_vec_any(&visited_grid);
//    //draw_2d_vec(&grid);
//    //draw_2d_vec_formatted(&grid);
//            //panic!();
//            return visited_count < grid.len() * grid.len() - num_empty;
//            //return true; // cycle
//            break;
//        }
//
//        // for the initial we pick a direction
//        if x != initial.0 || y != initial.1 {
//            open.push_back(connected.0);
//        }
//        open.push_back(connected.1);
//    }
//
//    //eprintln!("visited: {visited_count}");
//    //eprintln!("open: {open:?} ({})", open.len());
//    //eprintln!("visited grid: {visited_grid:?}");
//    //draw_2d_vec_any(&visited_grid);
//    //draw_2d_vec(&grid);
//    //draw_2d_vec_formatted(&grid);
//    visited_count < grid.len() * grid.len() - num_empty
//    //false // no cycle
//}

const DEPTH_LIMIT_DEBUG: usize = 10;
fn iterate_possibilities(grid: &mut Grid, 
    sorted_search_space: &Vec<Vec2>, depth: usize, num_empty: usize, 
    ordered_vertices: &Vec<Vec2>, numbered_vertices: &Vec<Vec<i64>>,
    adj: &mut Vec<Vec<usize>>) -> bool {

    if depth < DEPTH_LIMIT_DEBUG {
        //draw_2d_vec_formatted(grid);
    }
    let cycley_grid = is_cycle(grid, num_empty, ordered_vertices, numbered_vertices, adj);
    if let CycleSolution::Cycle = cycley_grid {
        draw_2d_vec_formatted(grid);
        eprintln!("{:>tab$}({depth}) broke branch (cycle) :(", "", tab=depth);
        return false;
    }

    if depth >= sorted_search_space.len() {
        // we reached the end of the searching space
        let is_solution = if let CycleSolution::Solution = cycley_grid {true} else {false};
        if is_solution {
            eprintln!("{:>tab$}({depth}) possible result: {}!!", "", is_solution, tab=depth);
        }
        return is_solution;
    }

    let current = sorted_search_space[depth];
    //if !poss_for.contains_key(&current) {
    //    panic!("this shouldn't happen");
    //    return false;
    //}

    let (x,y) = current;
    let possibilities = calc_possibilities_vec(grid, current);
    if depth < DEPTH_LIMIT_DEBUG {
        eprintln!("{:>tab$}({depth}) {x},{y} in {:?}", "", possibilities, tab=depth);
    }
    //let possibilities = poss_for[&current].clone();
    for ch in possibilities {
        // trying this means: setting that grid position to the thing we're trying,
        // and seeing the possibilities inside everything else. if at some point
        // further down, we get a None, we know we weren't right
        grid[y][x] = ch;
        //eprintln!("just changed {x},{y} to {}", pos);
        update_adjacency_matrix_surrounding(grid, numbered_vertices, adj, current);
        //compare_adj(grid, num_empty, ordered_vertices, numbered_vertices, adj);
        //update_possibilities(grid, poss_for, current);

        // we don't need a new pos_for if we check the result if we have one.
        //let new_poss_for = generate_possibilities(grid);
        if depth < DEPTH_LIMIT_DEBUG {
            //eprintln!("{:>tab$}({depth}) trying {x},{y} = {}. now poss_for has {} elems.", "", ch, poss_for.len(), tab=depth);
            eprintln!("{:>tab$}({depth}) trying {x},{y} = {}", "", ch, tab=depth);
        }

        // we check it (that means checking everything else after it).
        //let res = iterate_possibilities(grid, &new_poss_for, sorted_search_space, 
        let res = iterate_possibilities(grid, sorted_search_space, 
            depth+1, num_empty, ordered_vertices, numbered_vertices, adj);

        if res == false { // backtrack
            if depth < DEPTH_LIMIT_DEBUG {
                eprintln!("{:>tab$}({depth}) backtrack", "", tab=depth);
            }
            grid[y][x] = '.';
        } else {
            if depth < DEPTH_LIMIT_DEBUG {
                eprintln!("{:>tab$}({depth}) result!!", "", tab=depth);
            }
            // we found it!!
            return true;
        }
    }
    if depth < DEPTH_LIMIT_DEBUG {
        eprintln!("{:>tab$}({depth}) impossible", "", tab=depth);
    }

    false
}

fn format_chars(c: char) -> char {
    match c {
        '|' => '│',
        '-' => '─',
        'F' => '┌',
        '7' => '┐',
        'L' => '└',
        'J' => '┘',
        '#' => '█',
        '.' => ' ',
        _ => c
    }
}

fn draw_2d_vec_formatted(v: &Grid) {
    for line in v {
        eprintln!("{}", line.iter().fold("".to_owned(), |acc, e| format!("{acc}{}", format_chars(*e))));
    }
    eprintln!();
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    let mut grid: Grid = input_data.split("\n")
        .map(|line| line.chars().collect())
        .collect();

    //draw_2d_vec(&grid);
    while let changes = do_corners(&mut grid) && changes != 0 {
        eprintln!("changes: {changes}");
        //draw_2d_vec(&grid);
    }
    eprintln!("finished");
    //draw_2d_vec(&grid);
    //draw_2d_vec_formatted(&grid);

    let mut num_empty= 0;
    let mut i = 0;
    let mut numbered_vertices = vec![vec![-1; grid[0].len()]; grid.len()];
    let mut ordered_vertices= Vec::new();
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == '#' {
                num_empty +=1;
            } else {
                ordered_vertices.push((x,y));
                //and the opposite way:
                numbered_vertices[y][x] = i;
                i += 1;
            }
        }
    }

    // now we do the second part. ensure we're filling everything.
    let mut poss_for = generate_possibilities(&grid);
    let mut sorted_search = poss_for.keys().map(|x| *x).collect::<Vec<Vec2>>();
    sorted_search.sort();
    eprintln!("sorted search: {sorted_search:?}");
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); ordered_vertices.len()];
    fill_adjacency_matrix(&grid, &ordered_vertices, &numbered_vertices, &mut adj);
    let result = iterate_possibilities(&mut grid, &sorted_search, 0, 
        num_empty, &ordered_vertices, &numbered_vertices, &mut adj);
    if !result {
        eprintln!("we couldn't find anything :(");
    }
    
    draw_2d_vec(&grid);
    draw_2d_vec_formatted(&grid);

    let time = calculate_print_time(&grid);

    //1
    time as i64
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
