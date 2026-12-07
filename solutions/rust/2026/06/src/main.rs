mod rust_runner;

use std::collections::{HashMap, HashSet};

use rust_runner::runner;

type Id = u32;

#[derive(Debug, Clone, Copy)]
enum Dir { Up, Down, Left, Right }

fn move_dir(dir: Dir, (x,y): (usize, usize)) -> (usize, usize) {
    match dir {
        Dir::Up => (x, y-1),
        Dir::Down => (x, y+1),
        Dir::Left => (x-1, y),
        Dir::Right => (x+1, y),
    }
}
fn switch_dir(dir: Dir, (x,y): (usize, usize), side_len: usize) -> Dir {
    // clockwise
    if x == 0 && y == 0 {
        Dir::Right
    } else if x == side_len-1 && y == 0 {
        Dir::Down
    } else if x == side_len-1 && y == side_len-1 {
        Dir::Left
    } else if x == 0 && y == side_len-1 {
        Dir::Up
    } else {
        dir
    }
}
/// get the next id, following the edge. 
/// previous can be zero (or another invalid id). then one of the two possible connected nodes will
/// be chosen randomly (not actually randomly, the one that's first in the list).
fn follow_edge(current: Id, previous: Id, map: &HashMap<Id, Vec<Id>>) -> Id {
    for connected in map.get(&current).unwrap() {
        if *connected != current && *connected != previous 
           && let len = map.get(connected).unwrap().len() && (len == 2 || len == 3)  {
            return *connected
        }
    }
    panic!("follow edge didn't find a possible next value")
}

fn find_top_left(square: &Vec<Vec<Id>>, displacement: usize, numbered: &HashSet<Id>, map: &HashMap<Id, Vec<Id>>) -> Id {
    let above = square[displacement-1][displacement];
    let left = square[displacement][displacement-1];

    for (id, connections) in map {
        if connections.contains(&above) && connections.contains(&left) && !numbered.contains(id) {
            return *id;
        }
    }

    panic!("couldn't find top left");
}
fn follow_inner_edge(current: Id, external: Id, numbered: &HashSet<Id>, map: &HashMap<Id, Vec<Id>>) -> Id {
    //eprintln!("current {current} external {external}");
    for connected in map.get(&current).unwrap() {
        if map.get(connected).unwrap().contains(&external) && !numbered.contains(connected)  {
            return *connected
        }
    }
    panic!("follow edge didn't find a possible next value")
}
fn switch_dir_inner(dir: Dir, (x,y): (usize, usize), side_len: usize) -> Dir {
    // clockwise
    if x == 0 && y == 0 {
        Dir::Right
    } else if x == side_len-1 && y == 0 {
        Dir::Down
    } else if x == side_len-1 && y == side_len-1 {
        Dir::Left
    } else if x == 0 && y == side_len-1 {
        Dir::Up
    } else {
        dir
    }
}

fn draw_2d_vec(v: &Vec<Vec<Id>>) {
    let numwidth = v.iter()
        .fold(0, |acc, inner| {
            let maxwidth = inner.iter()
                .fold(0, |inacc, n| 
                    if *n == 0 {1} else { inacc.max(n.ilog10() + 1) }
                );
            acc.max(maxwidth)
        }) as usize;
    eprintln!("{}", (0..v[0].len())
        .fold("".to_owned(), |acc, e| format!("{acc}{e:>numwidth$} ")));
    for line in v {
        eprintln!("{}", line.iter()
            .fold("".to_owned(), |acc, e| format!("{acc}{e:>numwidth$} ")));
    }
}

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let mut map: HashMap<Id, Vec<Id>> = HashMap::new();
    for line in input_data.split("\n") {
        let (id_str, connections_str) = line.split_once("-").unwrap();
        let id = id_str.parse::<Id>().unwrap();
        let connections: Vec<Id> = connections_str
            .split(",")
            .map(|x| x.parse::<Id>().unwrap())
            .collect();

        // we set this number's connections
        map.entry(id)
            .and_modify(|e| { e.extend(&connections); })
            .or_insert(connections.clone());

        // we set the other numbers' connections.
        for other_id in connections {
            // we add a connection between id and other_id.
            map.entry(other_id)
                .and_modify(|e| { e.push(id) })
                .or_insert(vec![id]);
        }
    }

    let mut corners = Vec::new();
    let mut edges = Vec::new();
    for (k,v) in map.iter() {
        match v.len() {
            // corners
            2 => {
                //eprintln!("{k} => {v:?} ({})", v.len());
                corners.push(*k);
            }
            // edges
            3 => {
                edges.push(*k);
            }
            // the middle
            4 => { }
            _ => panic!("")
        }
    }

    // i want to guarantee that i always start on the same corner, to make it
    // a bit easier to debug.
    corners.sort();

    let side_len = map.len().isqrt();
    let mut square = vec![vec![0 as Id; side_len]; side_len];
    //let square: Vec<Vec<Id>> = (0..side_len)
    //    .map(|_| (0..side_len).map(|_| 0).collect())
    //    .collect();
    
    // the algorithm is the following:
    // we start at a corner, and follow the edge, discovering that side of the square.
    // we can do that because we know which nodes sit on the edge (those that have 2 or 3
    // connections).
    // when we reach the next corner, we know we finished one side and can start on the next one.
    //
    // when we're done with the outside, we can repeat this on the next layer in. but this time,
    // instead of "nodes that sit on the edge", we're looking at nodes connected to the node on the
    // edge. the node on the edge is connected to three other nodes. two to its sides, on the edge
    // as well, and one on the inside.
    // we can do this for the next layer in, and the next one, ... until we've reached the center.
    let mut current = corners[0];
    let mut previous = 0 as Id;
    let mut posx = 0;
    let mut posy = 0;
    let mut dir = Dir::Right;
    // a list of numbers that we've already put in the square
    let mut numbered = HashSet::new();
    loop {
        // the base case, we store the current number at its correct position,
        // and move in the specified direction.
        square[posy][posx] = current;
        numbered.insert(current);
        (posx, posy) = move_dir(dir, (posx, posy));
        dir = switch_dir(dir, (posx, posy), side_len);

        // when we're back to 0,0, we're done
        if posx == 0 && posy == 0 {
            break;
        }

        // follow the edge.
        let next = follow_edge(current, previous, &map);
        previous = current;
        current = next;
    }

    // now let's do the inside. we do this for every one of the layers, like
    // an onion.
    for displacement in 1..=(side_len / 2) {
        let inner_side_len  = side_len - 2*displacement;
        //eprintln!("going inside {displacement}, with side len {inner_side_len}");
        //draw_2d_vec(&square);

        // we find the corner we want to start with (top-left). it must be connected to the number
        // above and to the left.
        current = find_top_left(&square, displacement, &numbered, &map);
        posx = displacement;
        posy = displacement;
        //eprintln!("current {posx},{posy} = {current}");

        loop {
            //eprintln!("inner {posx},{posy} = {current}");
            // the base case, we store the current number at its correct position,
            // and move in the specified direction.
            square[posy][posx] = current;
            numbered.insert(current);
            let prevx = posx;
            let prevy = posy;
            (posx, posy) = move_dir(dir, (posx, posy));
            let prev_dir = dir;
            // x and y relative to the top left of this layer
            let relx = posx - displacement;
            let rely = posy - displacement;
            //eprintln!("  prev dir: {dir:?}");
            dir = switch_dir(dir, (relx, rely), inner_side_len);
            //eprintln!("  new dir: {dir:?}");

            // when we're back to the start we're done
            // we're also done if we found the centre
            if (posx == displacement && posy == displacement) || inner_side_len == 1 {
                if inner_side_len == 1 {
                    return square[side_len/2][side_len/2] as i64;
                }
                break;
            }

            // external is the node on top of this one if we're on the top edge,
            // to the right if we're on the right edge,
            // underneath if we're on the bottom edge,
            // and to the left if we're on the left edge.
            //eprintln!("rel: {relx},{rely} | {posx}, {posy}");
            //eprintln!("inner_side_len: {inner_side_len}");
            let external = if rely == 0 {
                //eprintln!("rely == 0: {rely}. square[posy][posx-1]={} square[posy][posx]={}",
                //    square[posy][posx-1], square[posx][posy]);
                square[posy-1][posx]
            } else if rely == inner_side_len-1 {
                square[posy+1][posx]
            } else if relx == 0 {
                square[posy][posx-1]
            } else if relx == inner_side_len-1 {
                square[posy][posx+1]
            } else {
                panic!("we're not riding the border of the inner layer");
            };

            // follow the edge.
            let next = follow_inner_edge(current, external, &numbered, &map);
            previous = current;
            current = next;
            //draw_2d_vec(&square);
        }
    }

    -1
}

fn solve_pt2(input_data: &str, args: &[String]) -> String {
    let mut map: HashMap<Id, Vec<Id>> = HashMap::new();
    for line in input_data.split("\n") {
        let (id_str, connections_str) = line.split_once("-").unwrap();
        let id = id_str.parse::<Id>().unwrap();
        let connections: Vec<Id> = connections_str
            .split(",")
            .map(|x| x.parse::<Id>().unwrap())
            .collect();

        // we set this number's connections
        map.entry(id)
            .and_modify(|e| { e.extend(&connections); })
            .or_insert(connections.clone());

        // we set the other numbers' connections.
        for other_id in connections {
            // we add a connection between id and other_id.
            map.entry(other_id)
                .and_modify(|e| { e.push(id) })
                .or_insert(vec![id]);
        }
    }

    let mut corners = Vec::new();
    let mut edges = Vec::new();
    for (k,v) in map.iter() {
        match v.len() {
            // corners
            2 => {
                //eprintln!("{k} => {v:?} ({})", v.len());
                corners.push(*k);
            }
            // edges
            3 => {
                edges.push(*k);
            }
            // the middle
            4 => { }
            _ => panic!("")
        }
    }

    // i want to guarantee that i always start on the same corner, to make it
    // a bit easier to debug.
    corners.sort();

    let side_len = map.len().isqrt();
    let mut square = vec![vec![0 as Id; side_len]; side_len];
    //let square: Vec<Vec<Id>> = (0..side_len)
    //    .map(|_| (0..side_len).map(|_| 0).collect())
    //    .collect();
    
    // the algorithm is the following:
    // we start at a corner, and follow the edge, discovering that side of the square.
    // we can do that because we know which nodes sit on the edge (those that have 2 or 3
    // connections).
    // when we reach the next corner, we know we finished one side and can start on the next one.
    //
    // when we're done with the outside, we can repeat this on the next layer in. but this time,
    // instead of "nodes that sit on the edge", we're looking at nodes connected to the node on the
    // edge. the node on the edge is connected to three other nodes. two to its sides, on the edge
    // as well, and one on the inside.
    // we can do this for the next layer in, and the next one, ... until we've reached the center.
    let mut current = corners[0];
    let mut previous = 0 as Id;
    let mut posx = 0;
    let mut posy = 0;
    let mut dir = Dir::Right;
    // a list of numbers that we've already put in the square
    let mut numbered = HashSet::new();
    loop {
        // the base case, we store the current number at its correct position,
        // and move in the specified direction.
        square[posy][posx] = current;
        numbered.insert(current);
        (posx, posy) = move_dir(dir, (posx, posy));
        dir = switch_dir(dir, (posx, posy), side_len);

        // when we're back to 0,0, we're done
        if posx == 0 && posy == 0 {
            break;
        }

        // follow the edge.
        let next = follow_edge(current, previous, &map);
        previous = current;
        current = next;
    }

    // now let's do the inside. we do this for every one of the layers, like
    // an onion.
    for displacement in 1..=(side_len / 2) {
        let inner_side_len  = side_len - 2*displacement;
        //eprintln!("going inside {displacement}, with side len {inner_side_len}");
        //draw_2d_vec(&square);

        // we find the corner we want to start with (top-left). it must be connected to the number
        // above and to the left.
        current = find_top_left(&square, displacement, &numbered, &map);
        posx = displacement;
        posy = displacement;
        //eprintln!("current {posx},{posy} = {current}");

        loop {
            //eprintln!("inner {posx},{posy} = {current}");
            // the base case, we store the current number at its correct position,
            // and move in the specified direction.
            square[posy][posx] = current;
            numbered.insert(current);
            let prevx = posx;
            let prevy = posy;
            (posx, posy) = move_dir(dir, (posx, posy));
            let prev_dir = dir;
            // x and y relative to the top left of this layer
            let relx = posx - displacement;
            let rely = posy - displacement;
            //eprintln!("  prev dir: {dir:?}");
            dir = switch_dir(dir, (relx, rely), inner_side_len);
            //eprintln!("  new dir: {dir:?}");

            // when we're back to the start we're done
            // we're also done if we found the centre
            if (posx == displacement && posy == displacement) || inner_side_len == 1 {
                break;
            }

            // external is the node on top of this one if we're on the top edge,
            // to the right if we're on the right edge,
            // underneath if we're on the bottom edge,
            // and to the left if we're on the left edge.
            //eprintln!("rel: {relx},{rely} | {posx}, {posy}");
            //eprintln!("inner_side_len: {inner_side_len}");
            let external = if rely == 0 {
                //eprintln!("rely == 0: {rely}. square[posy][posx-1]={} square[posy][posx]={}",
                //    square[posy][posx-1], square[posx][posy]);
                square[posy-1][posx]
            } else if rely == inner_side_len-1 {
                square[posy+1][posx]
            } else if relx == 0 {
                square[posy][posx-1]
            } else if relx == inner_side_len-1 {
                square[posy][posx+1]
            } else {
                panic!("we're not riding the border of the inner layer");
            };

            // follow the edge.
            let next = follow_inner_edge(current, external, &numbered, &map);
            previous = current;
            current = next;
            //draw_2d_vec(&square);
        }
    }

    //this is the only different thing from pt1 to pt2 (apart from the return on the for).
    //this part requires us to return a string, and the types here don't allow that.
    //so we're just printing it to the screen

    // coordinates of ids 1,2,3
    let coordinates: Vec<(i64, i64)> = if side_len == 3 {
        // coordinates for the test.
        vec![(11,20), (10,22), (12,20)]
    } else {
        vec![(47,30), (29,59), (56,35)]
    };
    let search = if side_len == 3 { 7 } else { 2026 };

    // we need to find out the rotation and translation for these to work
    // to find out the rotation, the relative distances should be enough.
    //
    // fuck it, we're brute-forcing this.
    for ii in 0..8 {
        let real_coords: Vec<(i64, i64)> = (1..=3).map(|id| find_coords(id, &square)).collect();
        eprintln!("trying out one rotation");
        draw_2d_vec(&square);

        let mut offsets: Vec<(i64, i64)> = (0..3).map(|i| {
            let (givenx, giveny) = coordinates[i];
            let (realx, realy) = real_coords[i];
            (givenx-realx, giveny-realy)
        }).collect();

        eprintln!("{offsets:?}");
        offsets.dedup(); // remove duplicates. we want all three to be the same, so all duplicates.
        // so we want 1 entry in offsets
        let same = offsets.len() == 1;
        if !same {
            eprintln!("invalid");
            if ii % 2 == 0{
                // untranspose + rotate
                transpose_square(&mut square);
                rotate_square(&mut square);
            } else {
                transpose_square(&mut square);
            }
            continue;
        }
        // this is good. we have the correct rotation. now we just have to apply the offset
        let (sx, sy) = find_coords(search, &square);
        eprintln!("search: {sx},{sy}");

        let (ox, oy) = offsets[0];
        return format!("{},{}", sx + ox, sy+oy);
    }
    "nothing".to_owned()
}

fn find_coords(id: Id, square: &Vec<Vec<Id>>) -> (i64, i64) {
    for y in 0..square.len() {
        for x in 0..square[0].len() {
            if square[y][x] == id {
                return (x as i64,y as i64);
            }
        }
    }
    panic!("id not found");
}
/// rotates 90 deg
fn rotate_square(square: &mut Vec<Vec<Id>>) {
    let n = square.len();
    //transpose
    for i in 0..n {
        for j in (i+1)..n {
            let tmp = square[i][j];
            square[i][j] = square[j][i];
            square[j][i] = tmp;
        }
    }
    for row in square.iter_mut() {
        row.reverse();
    }
}
fn transpose_square(square: &mut Vec<Vec<Id>>) {
    let n = square.len();
    //transpose
    for i in 0..n {
        for j in (i+1)..n {
            let tmp = square[i][j];
            square[i][j] = square[j][i];
            square[j][i] = tmp;
        }
    }
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
