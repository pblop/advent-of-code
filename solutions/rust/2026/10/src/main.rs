mod rust_runner;

use std::{cmp::{Ordering, Reverse}, collections::{BinaryHeap, HashMap, HashSet, VecDeque}, fmt::Display, hash::Hash, sync::Mutex};
use indicatif::{ProgressBar, ProgressIterator, ProgressStyle};

use rust_runner::runner;

type Grid<T> = Vec<Vec<T>>;
type ChGrid = Grid<char>;
type Vec2<T> = (T, T);
type Pos2 = Vec2<usize>;
type AdjMat = Vec<Vec<usize>>;
type AdjMat2 = HashMap<usize, Vec<usize>>;

fn get_positions(grid: &ChGrid, ch: char) -> Vec<Pos2>{
    grid.iter()
        .enumerate()
        .fold(Vec::new(), |mut acc, (y, line) | {
            acc.extend(line.iter()
                .enumerate()
                .filter(|(_, c)| **c == ch)
                .map(|(x,_)| (x,y))
            );
            acc
        })
}

fn fill_adj_matrix(grid: &ChGrid) -> AdjMat {
    let (width, height) = (grid[0].len(), grid.len());
    let num_nodes = pos2i((width-1, height-1), &grid);

    let mut graph: Vec<Vec<usize>> = vec![Vec::new(); num_nodes];

    for y in 0..height {
        for x in 0..width {
            let c = grid[y][x];
            if c == '#' {
                continue;
            }
            let pos = (x,y);
            let i = pos2i(pos, &grid);

            if y > 0 && grid[y-1][x] != '#' {
                graph[i].push(pos2i((x, y-1), &grid));
            }
            if y < height - 1 && grid[y+1][x] != '#' {
                graph[i].push(pos2i((x, y+1), &grid));
            }
            if x > 0 && grid[y][x-1] != '#' {
               graph[i].push(pos2i((x-1, y), &grid));
            }
            if x < width - 1 && grid[y][x+1] != '#' {
                graph[i].push(pos2i((x+1, y), &grid));
            }
            
        }
    }

    // enforce that the graph is undirected.
    for i in 0..height {
        for j in &graph[i] {
            assert!(graph[*j].iter().any(|k| *k == *j));
        }
    }

    graph
}

fn draw_adj_matrix(v: &AdjMat) {
    for (i, line) in v.iter().enumerate() {
        if line.len() > 0 {
            eprintln!("{i}: {}", line.iter().map(|x| format!("{x}")).collect::<Vec<String>>().join(","));
        }
    }
    eprintln!();
}
fn draw_2d_vec<T : Display>(v: &Vec<Vec<T>>) {
    for line in v {
        eprintln!("{}", line.iter().fold("".to_owned(), |acc, e| format!("{acc}{e}")));
    }
    eprintln!();
}

/// a 2d position to its graph index.
fn pos2i(pos: Pos2, grid: &ChGrid) -> usize {
    // y * width + x
    pos.1 * grid[0].len() + pos.0
}
/// a graph index to its 2d position 
fn i2pos(i: usize, grid: &ChGrid) -> Pos2 {
    // y * width + x = i
    // x = i % width
    // y = i / width
    (i%grid[0].len(), i/grid[0].len())
}

fn dijkstra(graph: &AdjMat, source: usize) -> (Vec<usize>, Vec<i64>) {
    // function Dijkstra(Graph, source):
    //    
    // for each vertex v in Graph.Vertices:
    //     dist[v] ← INFINITY
    //     prev[v] ← UNDEFINED
    //     add v to Q
    let mut dist = vec![usize::MAX; graph.len()];
    let mut prev = vec![-1; graph.len()];
    let mut open = BinaryHeap::new(); // open is Q
    //for i in 0..graph.len() {
    //    // we're treating # as not on the graph, even if it's easier to keep
    //    // them in as empty holes in the adjacency matrix.
    //    if graph[i].len() > 0 {
    //        open.push(i);
    //    }
    //}
    // dist[source] ← 0
    dist[source] = 0;
    //eprintln!("we're at {:?}", i2pos(source, grid));
    open.push(State{ cost: 0, position: source });

    // while Q is not empty:
    while let Some(State {cost, position: u}) = open.pop() {
        // u ← vertex in Q with minimum dist[u]
        // Q.remove(u)

        //If the destination node has been marked visited (when planning a route between two specific
        //nodes) or if the smallest tentative distance among the nodes in the unvisited set is
        //infinity (when planning a complete traversal; occurs when there is no connection between
        //the initial node and remaining unvisited nodes), then stop. The algorithm has finished.
        //eprintln!("popped {:?} (cost: {}, dist: {})", i2pos(u, grid), cost, dist[u]);

        // for each edge (u, v) in Graph:
        for &v in &graph[u] {
            // alt ← dist[u] + Graph.Distance(u,v)
            let next = State {cost: cost + 1, position: v};
            //eprintln!("  distance to {:?} is {}", i2pos(v, grid), next.cost);

            // if alt < dist[v]:
            //     dist[v] ← alt
            //     prev[v] ← u
            if next.cost < dist[v] {
                open.push(next);
                dist[v] = next.cost;
                prev[v] = u as i64;
            }
        }

    }

    (dist,prev)
}

fn find_shortest_path_len(prev: &Vec<i64>, source: usize, target: usize) -> Option<usize> {
    // S ← empty sequence
    // u ← target
    // if prev[u] is defined or u = source:    // Proceed if the vertex is reachable
    //     while u is defined:                 // Construct shortest path with stack S
    //         S.push(u)                       // Push the vertex onto the stack
    //         u ← prev[u]                     // Traverse from target to source
    let mut seq = Vec::new();
    let mut u = target as i64;

    if prev[target] != -1 || target == source {
        while u != -1 {
            seq.push(u);
            u = prev[u as usize];
        }
        Some(seq.len())
    } else {
        None
    }
}

fn distances(grid: &ChGrid, graph: &AdjMat, source: Pos2, destinations: &Vec<Pos2>) -> Vec<Option<usize>> {
    let si = pos2i(source, grid);
    let (_, prev) = dijkstra(graph, si);

    let mut result = Vec::new();
    for d in destinations {
        let di = pos2i(*d, grid);
        let shortest= find_shortest_path_len(&prev, si, di);
        // shortest counts nodes, we want to count edges in between so we need
        // to -1 when shortest is some()
        let shortest_edges = shortest.map(|x| x-1);
        result.push(shortest_edges);
    }

    result
}

fn operate_pt1(grid: &ChGrid) -> i64 {
    // find start and end positions.
    let robots = get_positions(&grid, '@');
    let shelters= get_positions(&grid, 'S');
    eprintln!("Robots: {robots:?}");
    eprintln!("Shelters: {shelters:?}");

    // convert the grid onto a graph (adjacency matrix)
    let graph = fill_adj_matrix(&grid);
    //draw_adj_matrix(&graph);

    let mut instructions_count: Vec<usize> = Vec::new();
    for robot in &robots {
        let dists = distances(&grid, &graph, *robot, &shelters);
        let valid_dists = dists.iter().filter(|x| x.is_some()).count();
        assert!(valid_dists == 1, "ow ow owww, more than one valid destination. this got harder.");
        //eprintln!("dists for {robot:?}: {dists:?}");
        
        let distance = dists.iter().find_map(|x|*x).unwrap();

        instructions_count.push(distance);
    }

    //instructions_count.iter().fold(1, |acc,x| acc * (*x as i64))
    instructions_count.into_iter().sum::<usize>() as i64
}

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let grids: Vec<_> = input_data
        .lines()
        .map(|line| {
            line.chars().collect::<Vec<char>>()
        })
        .collect::<Vec<Vec<char>>>()
        // we split the grid by empty slots.
        .split(|e| e.len() == 0)
        // now we convert every "grid" slice into a vector
        .map(|x| x.to_vec())
        .collect();

    grids.iter().fold(1, |acc, g| acc * operate_pt1(g))
}

/// an Nd vector to its unidimensional index.
/// v is the vector, bound is the bound (excluding) of each of its values
fn vec2i(v: &Vec<usize>, bound: usize) -> usize {
    // v[0] * bound^0 + v[1] * bound^1 + v[2] * bound^2 ...
    v.iter()
     .enumerate()
     .map(|(i, x)| x * bound.pow(i as u32))
     .sum()
}
/// an Nd vector to its unidimensional index position.
fn i2vec(i: usize, bound: usize, len: usize) -> Vec<usize> {
    // v[0] * bound^0 + v[1] * bound^1 + v[2] * bound^2 ...
    // so, we do
    // v[0] = i % bound
    // rem = i / bound
    // ...
    // v[len-1] = rem
    let mut ret = vec![0; len];
    let mut rem = i;
    for j in 0..len {
        ret[j] = rem % bound;
        rem = rem / bound;
    }
    ret
}
fn vec2if(pos: Pos2, bound: usize) -> usize {
    // y * width + x
    pos.1 * bound + pos.0
}
fn fi2vec(i: usize, bound: usize) -> Pos2 {
    // y * width + x = i
    // x = i % width
    // y = i / width
    (i%bound, i/bound)
}

fn xy2i(xs: &Vec<usize>, ys: &Vec<usize>, limits: &Limits) -> usize {
    let &Limits { 
        transf_width, subwidth, subheight, ..
    } = limits;
    let x_transf = vec2i(xs, subwidth);
    let y_transf = vec2i(ys, subheight);
    //vec2i(&vec![x_transf, y_transf], transf_width)
    vec2if((x_transf, y_transf), transf_width)
}
// xytuple
fn xyt2i(xys: &Vec<(usize, usize)>, limits: &Limits) -> usize {
    let &Limits { 
        transf_width, subwidth, subheight, ..
    } = limits;
    let xs = xys.iter().map(|(x,_)| *x).collect::<Vec<usize>>();
    let ys = xys.iter().map(|(_,y)| *y).collect::<Vec<usize>>();

    let x_transf = vec2i(&xs, subwidth);
    let y_transf = vec2i(&ys, subheight);
    //vec2i(&vec![x_transf, y_transf], transf_width)
    vec2if((x_transf, y_transf), transf_width)
}

fn i2xy(i: usize, limits: &Limits) -> (Vec<usize>, Vec<usize>){
    // wtf &Limits {} = limits
    let &Limits { 
        transf_width, subwidth, subheight, num_robots, ..
    } = limits;

    // we convert to the transf space.
    let transf = i2vec(i, transf_width, 2);
    let (x_transf, y_transf) = (transf[0], transf[1]);

    // and now to the real space.
    let xs = i2vec(x_transf, subwidth, num_robots);
    let ys = i2vec(y_transf, subheight, num_robots);

    return (xs, ys);
}
fn i2xyt(i: usize, limits: &Limits) -> Vec<(usize,usize)> {
    let (xs,ys) = i2xy(i, limits);
    return xs.iter().zip(ys).map(|(&x,y)| (x,y)).collect()
}

fn adj_apply_direction(xs: &Vec<usize>, ys: &Vec<usize>, lim: &Limits, grid: &ChGrid, 
    xadd: isize, yadd: isize, outeri: usize) -> Option<usize> {
    let mut nextxs = Vec::new();
    let mut nextys = Vec::new();

    let &Limits { 
        subwidth: usubwidth, 
        subheight: usubheight, 
        gridheight: ugridheight,
        gridwidth: ugridwidth,
        ..
    } = lim;

    let subwidth = usubwidth as isize;
    let subheight = usubheight as isize;
    let gridheight = ugridheight as isize;
    let gridwidth = ugridwidth as isize;

    if outeri < 10 {
        eprintln!("  applying dir: {}", match (xadd,yadd) {
            (0,-1) => "up",
            (0, 1) => "down",
            (-1, 0) => "left",
            (1, 0) => "right",
            _ => "what"
        });
    }

    for (i,(&rx,&ry)) in xs.iter().zip(ys).enumerate() {
        // we need to check if we can go in that direction. if we cannot, we stay where we are.
        //
        // we might be in an invalid position (inside of an #), if we're there, this node won't
        // be used (no nodes will lead to it), so we're fine to do whatever we please (like not
        // providing a result position)

        // to get the grid x and y, we need to do some maths. because we
        // have the robot's x and y.
        let (irx, iry) = (rx as isize, ry as isize);
        let ii = i as isize;
        let (x,y) = (1+(subwidth+1)*ii+irx, 1+iry);
        if outeri < 10 {
            eprintln!("    subrobot {i} => {rx},{ry} => {x},{y}");
        }

        // invalid position for this robot
        //eprintln!("({i}) {rx},{ry} => {x},{y}");
        if grid[y as usize][x as usize] == '#' {
            return None;
        }

        // do bounds checks on rx,ry, nextx,nexty.
        let (nextx, nexty) = (x+xadd, y+yadd);
        let (nextrx, nextry) = (irx+xadd, iry+yadd);
        if outeri < 10 {
            eprintln!("    next: {nextrx},{nextry} => {nextx},{nexty}");
        }
        
        if nextx >= 0 && nextx <= gridwidth-1 && nexty >= 0 && nexty <= gridheight-1 && 
           grid[nexty as usize][nextx as usize] != '#' && 
           nextrx >= 0 && nextrx <= subwidth-1 && nextry >= 0 && nextry <= subheight-1 {
            // ok valid position.
            if outeri < 10 {
                eprintln!("      valid pos");
            }
            nextxs.push(nextrx as usize);
            nextys.push(nextry as usize);
        } else {
            if outeri < 10 {
                eprintln!("      invalid pos");
                eprintln!("      nextx >= 0 = {} ", nextx >= 0);
                eprintln!("      nextx <= gridwidth-1 = {} ", nextx <= gridwidth-1);
                eprintln!("      nexty >= 0 = {} ", nexty >= 0);
                eprintln!("      nexty <= gridheight-1 = {} ", nexty <= gridheight-1);
                eprintln!("      grid[nexty as usize][nextx as usize] != '# = {} ", grid[nexty as usize][nextx as usize] != '#');
                eprintln!("      nextrx >= 0 = {} ", nextrx >= 0);
                eprintln!("      nextrx <= subwidth-1 = {} ", nextrx <= subwidth-1);
                eprintln!("      nextry >= 0 = {} ", nextry >= 0);
                eprintln!("      nextry <= subheight-1 = {} ", nextry <= subheight-1);
            }
            nextxs.push(rx as usize);
            nextys.push(ry as usize);
        }
    }

    // now we need to convert the new robot positions to i. so we do the whole thing again, but
    // backwards.
    Some(xy2i(&nextxs, &nextys, lim))
    //let x_transf = vec2i(&nextxs, subwidth as usize);
    //let y_transf = vec2i(&nextys, subheight as usize);
    //
    //let result = vec2i(&vec![x_transf, y_transf], transf_width);
    //Some(result)
}

struct Limits {
    transf_width: usize,
    num_nodes: usize,
    gridwidth: usize,
    gridheight: usize,
    subwidth: usize,
    subheight: usize,
    num_robots: usize
}

fn calculate_limits(grid: &ChGrid, num_robots: usize) -> Limits {
    // during part 1 i noticed the robots can only get to one destination,
    // so each of them has their own private subgrid.
    // and it seems all of those grids are the same size, separated by a 
    // divider.
    // so the width of those subgrids follows:
    // (subwidth+1)*num_robots+1=gridwidth
    // (subwidth+1)*num_robots=gridwidth-1
    // (subwidth+1)=(gridwidth-1)/num_robots
    // subwidth=(gridwidth-1)/num_robots-1
    let (gridwidth, gridheight) = (grid[0].len(), grid.len());
    let subwidth = (gridwidth-1)/num_robots-1;
    assert!((subwidth+1)*num_robots+1 == gridwidth, "formula isn't right");
    // now that we're getting the actual subgrid dimensions, the grid has two
    // # on top and bottom, so the subheight is 2 less than the full height
    let subheight = gridheight-2;

    // i don't want to think about more maths. so for now we're applying 
    // vec2i three times. to convert:
    // - all the robots x's => one single x (let's call this x,y space transf)
    // - all the robots y's => one single y
    // - single x, single y => single i
    let maxvec_width = vec![subwidth-1; num_robots];
    let maxvec_height = vec![subheight-1; num_robots];
    let max_x_transf = vec2i(&maxvec_width, subwidth);
    let max_y_transf = vec2i(&maxvec_height, subheight);

    // the width of the transf space (where max_x_transf is the last element) is max_x_transf+1, in
    // the same way that the grids's (where gridwidth is the width) last element is gridwidth-1.
    let transf_width = max_x_transf+1;
    let num_nodes = vec2i(&vec![max_x_transf, max_y_transf], transf_width) + 1;

    Limits {
        transf_width, num_nodes, gridwidth, gridheight, subwidth, subheight, num_robots
    }
}

fn iter_fill_adj(grid: &ChGrid, lim: &Limits, graph: &mut AdjMat2, xs: &mut Vec<usize>, ys: &mut Vec<usize>, roboti: usize, bar: &ProgressBar) {
    let &Limits {subwidth, subheight, num_robots, ..} = lim;

    if roboti == num_robots {
        bar.inc(1);
        // base

        let mut result = Vec::new();
        // up
        result.push(adj_apply_direction(&xs, &ys, lim, grid, 0, -1,100));
        // down
        result.push(adj_apply_direction(&xs, &ys, lim, grid, 0, 1, 100));
        // left
        result.push(adj_apply_direction(&xs, &ys, lim, grid, -1, 0,100));
        // right
        result.push(adj_apply_direction(&xs, &ys, lim, grid, 1, 0, 100));

        let results = result.iter().filter_map(|&x| x).collect::<Vec<_>>();
        if results.len() > 0 {
            let i = xy2i(xs, ys, lim);
            graph.insert(i, results);
        }

    } else {
        for ry in 0..subheight {
            for rx in 0..subwidth {
                let (x,y) = (1+(subwidth+1)*roboti+rx, 1+ry);
                if grid[y][x] == '#' {
                    continue;
                }

                xs[roboti] = rx;
                ys[roboti] = ry;
                iter_fill_adj(grid, lim, graph, xs, ys, roboti+1, bar);
            }
        }
    }

    //    let mut result = Vec::new();
    //    // up
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, 0, -1,i));
    //    // down
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, 0, 1, i));
    //    // left
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, -1, 0,i));
    //    // right
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, 1, 0, i));
    //
    //    if i < 10 {
    //        eprintln!("  result: {:?}", result);
    //    }
    //
    //    let results = result.iter().filter_map(|&x| x).collect::<Vec<_>>();
    //    if results.len() > 0 {
    //        for j in &results {
    //            if !set.contains(j) {
    //                queue.push_back(*j);
    //                set.insert(*j);
    //            }
    //        }
    //        bar.set_message(format!("{}", queue.len()));
    //        graph.insert(i, results);
    //    }
}

fn fill_adj_matrix2(grid: &ChGrid, lim: &Limits) -> AdjMat2 {
    let mut graph: AdjMat2 = HashMap::new();
    let &Limits {subwidth, subheight, num_robots, ..} = lim;
    eprintln!("fill adj matrix: ");

    // let's calculate the number of #
    let mut possibilities: isize = 1;
    for roboti in 0..num_robots {
        let mut num_hash = 0;
        for ry in 0..subheight {
            for rx in 0..subwidth {
                let (x,y) = (1+(subwidth+1)*roboti+rx, 1+ry);
                if grid[y][x] == '#' {
                    num_hash += 1;
                }
            }
        }
        eprintln!("robot {roboti} => {num_hash} | total pos: {possibilities}");
        possibilities *= num_hash;
    }

    let style = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta} {msg}").unwrap().progress_chars("##-");
    let bar = ProgressBar::new(lim.num_nodes as u64 - possibilities as u64).with_style(style);

    let mut xs = vec![0; num_robots];
    let mut ys = vec![0; num_robots];
    iter_fill_adj(grid, lim, &mut graph, &mut xs, &mut ys, 0, &bar);

    //// we iterate over the final space.
    //// maybe we can do something similar to dijkstra. we store a list of nodes to visit (starting in 0).
    //// we start at 0, and then from that point on, we pop from the end of the vector?
    //let mut queue: VecDeque<usize> = VecDeque::new();
    //let mut set: HashSet<usize> = HashSet::new();
    //queue.push_back(0);
    //set.insert(0);
    //
    ////for i in (0..lim.num_nodes).progress_with_style(style) {
    //while let Some(i) = queue.pop_back() {
    //    bar.inc(1);
    //
    //    //// we convert to the transf space.
    //    //let transf = i2vec(i, transf_width, 2);
    //    //let (x_transf, y_transf) = (transf[0], transf[1]);
    //    //
    //    //// and now to the real space.
    //    //let xs = i2vec(x_transf, subwidth, num_robots);
    //    //let ys = i2vec(y_transf, subheight, num_robots);
    //    let (xs, ys) = i2xy(i, lim);
    //
    //    //if xs.iter().zip(&ys).enumerate()
    //    //    .any(|(i, (rx, ry))| {
    //    //        let (x,y) = (1+(subwidth+1)*i+rx, 1+ry);
    //    //        grid[y][x] == '#'
    //    //    }) {
    //    //    continue;
    //    //}
    //
    //    // and now let's try all possible movements.
    //
    //    if i < 10 {
    //        eprintln!("at {i} => {:?}", i2xyt(i, lim));
    //    }
    //    let mut result = Vec::new();
    //    // up
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, 0, -1,i));
    //    // down
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, 0, 1, i));
    //    // left
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, -1, 0,i));
    //    // right
    //    result.push(adj_apply_direction(&xs, &ys, lim, grid, 1, 0, i));
    //
    //    if i < 10 {
    //        eprintln!("  result: {:?}", result);
    //    }
    //
    //    let results = result.iter().filter_map(|&x| x).collect::<Vec<_>>();
    //    if results.len() > 0 {
    //        for j in &results {
    //            if !set.contains(j) {
    //                queue.push_back(*j);
    //                set.insert(*j);
    //            }
    //        }
    //        bar.set_message(format!("{}", queue.len()));
    //        graph.insert(i, results);
    //    }
    //}

    // oof... way too hard i think. i hope this doesn't come bite me in the ass later.
    //// enforce that the graph is undirected.
    //for i in 0..height {
    //    for j in &graph[i] {
    //        assert!(graph[*j].iter().any(|k| *k == *j));
    //    }
    //}

    graph
}


// this is literally copy-pasted from rust's std
#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    position: usize,
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other.cost.cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Each node is represented as a `usize`, for a shorter implementation.
struct Edge {
    node: usize,
    cost: usize,
}

// dijkstra but with HashMap adj matrix
fn dijkstra2(graph: &AdjMat2, source: usize, limits: &Limits) -> (HashMap<usize, usize>, HashMap<i64, i64>) {
    // function Dijkstra(Graph, source):
    //    
    // for each vertex v in Graph.Vertices:
    //     dist[v] ← INFINITY
    //     prev[v] ← UNDEFINED
    //     add v to Q
    let mut dist: HashMap<usize, usize> = HashMap::new();
    let mut prev: HashMap<i64, i64> = HashMap::new();
    let mut open = BinaryHeap::new(); // open is Q
    //for i in 0..graph.len() {
    //    // we're treating # as not on the graph, even if it's easier to keep
    //    // them in as empty holes in the adjacency matrix.
    //    if graph[i].len() > 0 {
    //        open.push(i);
    //    }
    //}
    // dist[source] ← 0
    dist.insert(source, 0);
    open.push(State{ cost: 0, position: source });
    //eprintln!("dijkstra starts at {:?} which is {:?}", source, i2xyt(source, limits));

    // while Q is not empty:
    while let Some(State {cost, position: u}) = open.pop() {
        // u ← vertex in Q with minimum dist[u]
        // Q.remove(u)

        //If the destination node has been marked visited (when planning a route between two specific
        //nodes) or if the smallest tentative distance among the nodes in the unvisited set is
        //infinity (when planning a complete traversal; occurs when there is no connection between
        //the initial node and remaining unvisited nodes), then stop. The algorithm has finished.
        //eprintln!("popped ({}) {:?} (dist: {})", u, i2xyt(u, limits), dist[u]);

        // for each edge (u, v) in Graph:
        for &v in &graph[&u] {
            // alt ← dist[u] + Graph.Distance(u,v)
            let next = State {cost: cost + 1, position: v};
            //eprintln!("  distance to ({}) {:?} is {} from {}", v, i2xyt(v, limits), next.cost, dist[v]);

            // if alt < dist[v]:
            //     dist[v] ← alt
            //     prev[v] ← u
            let distv = if dist.contains_key(&v) { dist[&v] } else { usize::MAX };
            if next.cost < distv {
                open.push(next);
                dist.insert(v, next.cost);
                prev.insert(v as i64, u as i64);
            }
        }

    }

    (dist,prev)
}

fn heuristic(node: usize, dest: usize, limits: &Limits) -> usize {
    //1
    let srcpos = i2xyt(node, limits);
    let dstpos = i2xyt(dest, limits);

    srcpos.iter().zip(dstpos).map(|((sx,sy), (dx,dy))|{
        (((*sx as isize)-(dx as isize)) + ((*sy as isize)-(dy as isize))).abs() as usize
    }).min().expect("no distances?")
}

//// A* finds a path from start to goal.
//// h is the heuristic function. h(n) estimates the cost to reach goal from node n.
fn astar(start: usize, end: usize, limits: &Limits, grid: &ChGrid) -> Option<Vec<usize>> {
    // The set of discovered nodes that may need to be (re-)expanded.
    // Initially, only the start node is known.
    // This is usually implemented as a min-heap or priority queue rather than a hash-set.
    let mut open = BinaryHeap::new();
    // open_set := {start}
    open.push(State{ cost: 0, position: start });

    // For node n, came_from[n] is the node immediately preceding it on the cheapest path from the start
    // to n currently known.
    let mut came_from: HashMap<usize, usize> = HashMap::new();

    // For node n, g_score[n] is the currently known cost of the cheapest path from start to n.
    let mut g_score: HashMap<usize, usize> = HashMap::new(); // default value of Infinity
    g_score.insert(start, 0);
    macro_rules! g_score {
        ($v:expr) => {
            *g_score.get($v).unwrap_or(&usize::MAX)
        };
    }

    // For node n, f_score[n] := g_score[n] + h(n). f_score[n] represents our current best guess as to
    // how cheap a path could be from start to finish if it goes through n.
    let mut f_score: HashMap<usize, usize> = HashMap::new(); // default value of Infinity
    f_score.insert(start, heuristic(start, end, limits));
    macro_rules! f_score {
        ($v:expr) => {
            *f_score.get($v).unwrap_or(&usize::MAX)
        };
    }

    let mut neighbors: HashMap<usize, Vec<usize>> = HashMap::new();

    let style = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta}").unwrap().progress_chars("##-");
    let bar = ProgressBar::new(limits.num_nodes as u64).with_style(style);

    // while Q is not empty:
    // This operation can occur in O(Log(N)) time if open_set is a min-heap or a priority queue
    while let Some(State {cost, position: current}) = open.pop() {
        bar.inc(1);
        bar.set_length(open.len() as u64);
        //eprintln!("popped ({}) {:?} (cost {} vs f_score {})", current, i2xyt(current, limits), cost, f_score!(&current));
        //current := the node in open_set having the lowest f_score[] value
        if current == end {
            let mut path = Vec::new();
            let mut path_cur = current;
            while came_from.contains_key(&path_cur) {
                path.push(path_cur);
                path_cur = came_from[&path_cur];
            }
            path.push(start);
            // path.reverse()
            return Some(path);
        }

        // with a-star we calculate the neighbors ourselves! (memoized).
        let mut_neighs = neighbors.entry(current)
            .or_insert_with(|| {
                let (xs,ys) = i2xy(current, limits);
                let mut neighbors = Vec::new();
                // up
                neighbors.push(adj_apply_direction(&xs, &ys, limits, grid, 0, -1,100));
                // down
                neighbors.push(adj_apply_direction(&xs, &ys, limits, grid, 0, 1, 100));
                // left
                neighbors.push(adj_apply_direction(&xs, &ys, limits, grid, -1, 0,100));
                // right
                neighbors.push(adj_apply_direction(&xs, &ys, limits, grid, 1, 0, 100));

                neighbors.iter().filter_map(|&x| x).collect::<Vec<_>>()
            });
        let neighs: &Vec<usize> = mut_neighs;


        // for each neighbor of current
        for &neighbor in neighs {
            // d(current,neighbor) is the weight of the edge from current to neighbor
            // tentative_g_score is the distance from start to the neighbor through current
            let tentative_g_score = g_score!(&current) + 1;
            //eprintln!("  tentative distance to ({}) {:?} is {}", neighbor, i2xyt(neighbor, limits), tentative_g_score);

            if tentative_g_score < g_score!(&neighbor) {
                // This path to neighbor is better than any previous one. Record it!
                came_from.insert(neighbor, current);
                g_score.insert(neighbor, tentative_g_score);
                let tentative_f_score = tentative_g_score + heuristic(neighbor, end, limits);
                f_score.insert(neighbor, tentative_f_score);
                //eprintln!("  that is smaller. tentative_f_score is {}", tentative_f_score);

                // i believe this is not an issue? we should only be adding elements with lower
                // f-score than the current one, so this should be popped before the current one
                // (if any).
                open.push(State {cost: tentative_f_score, position: neighbor});
            }
        }
    }

    None
}
// same as find_shortest_path_len, but with hashmap prev
fn find_shortest_path_len2(prev: &HashMap<i64, i64>, source: usize, target: usize, limits: &Limits) -> Option<usize> {
    // S ← empty sequence
    // u ← target
    // if prev[u] is defined or u = source:    // Proceed if the vertex is reachable
    //     while u is defined:                 // Construct shortest path with stack S
    //         S.push(u)                       // Push the vertex onto the stack
    //         u ← prev[u]                     // Traverse from target to source
    let mut seq = Vec::new();
    let mut u = target as i64;

    if prev.contains_key(&(target as i64)) || target == source {
        while prev.contains_key(&u) {
            seq.push(u);
            u = prev[&u];
        }
        eprintln!("sequence: ");
        for &s in &seq {
            eprintln!("{:?}", i2xyt(s as usize, limits));
        }
        Some(seq.len()+1)
    } else {
        None
    }
}
fn operate_pt2(grid: &ChGrid) -> i64 {
    // find start and end positions.
    let robots = get_positions(&grid, '@');
    let shelters= get_positions(&grid, 'S');
    eprintln!("Robots: {robots:?}");
    eprintln!("Shelters: {shelters:?}");

    let limits = calculate_limits(grid, robots.len());
    let Limits {subwidth, ..} = limits;

    // convert the grid onto a graph (adjacency matrix)
    //let graph = fill_adj_matrix2(grid, &limits);
    //draw_adj_matrix(&graph);

    // calculate relative positions for the robots and shelters
    let relrobots = robots.iter().enumerate().map(|(i, (x,y))| {
        //let subwidth = (gridwidth-1)/num_robots-1;
        (x-(subwidth+1)*i-1, y-1)
    }).collect::<Vec<(usize,usize)>>();
    eprintln!("{relrobots:?}");

    let relshelters = shelters.iter().enumerate().map(|(i, (x,y))| {
        (x-(subwidth+1)*i-1, y-1)
    }).collect::<Vec<(usize,usize)>>();
    eprintln!("{relshelters:?}");
    
    // calculate initial i
    let si = xyt2i(&relrobots, &limits);
    //let relx0 = relrobots.iter().map(|(x,_)| *x).collect::<Vec<usize>>();
    //let rely0 = relrobots.iter().map(|(_,y)| *y).collect::<Vec<usize>>();
    //let x_transf0 = vec2i(&relx0, subwidth);
    //let y_transf0 = vec2i(&rely0, subheight);
    //let si = vec2i(&vec![x_transf0, y_transf0], transf_width);
    eprintln!("si: {si}");

    // calculate final i
    let di = xyt2i(&relshelters, &limits);
    //let relx1 = relshelters.iter().map(|(x,_)| *x).collect::<Vec<usize>>();
    //let rely1 = relshelters.iter().map(|(_,y)| *y).collect::<Vec<usize>>();
    //let x_transf1 = vec2i(&relx1, subwidth);
    //let y_transf1 = vec2i(&rely1, subheight);
    //let di = vec2i(&vec![x_transf1, y_transf1], transf_width);
    eprintln!("di: {di}");

    //let (_, prev) = dijkstra2(&graph, si, &limits);
    //let shortest= find_shortest_path_len2(&prev, si, di, &limits).unwrap();
    //let shortest_edges = shortest-1;
    //shortest_edges as i64
    let path = astar(si, di, &limits, &grid);
    (path.unwrap().len() -1) as i64


    //let mut instructions_count: Vec<usize> = distances2();
    //for robot in &robots {
    //    let dists = distances(&grid, &graph, *robot, &shelters);
    //    let valid_dists = dists.iter().filter(|x| x.is_some()).count();
    //
    //    let distance = dists.iter().find_map(|x|*x).unwrap();
    //
    //    instructions_count.push(distance);
    //}
    //
    ////instructions_count.iter().fold(1, |acc,x| acc * (*x as i64))
    //instructions_count.into_iter().sum::<usize>() as i64
    //1
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    let grids: Vec<_> = input_data
        .lines()
        .map(|line| {
            line.chars().collect::<Vec<char>>()
        })
        .collect::<Vec<Vec<char>>>()
        // we split the grid by empty slots.
        .split(|e| e.len() == 0)
        // now we convert every "grid" slice into a vector
        .map(|x| x.to_vec())
        .collect();

    grids.iter().fold(1, |acc, g| acc * operate_pt2(g))
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
