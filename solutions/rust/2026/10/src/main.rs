mod rust_runner;

use std::fmt::Display;

use rust_runner::runner;

type Grid<T> = Vec<Vec<T>>;
type ChGrid = Grid<char>;
type Vec2<T> = (T, T);
type Pos2 = Vec2<usize>;
type AdjMat = Vec<Vec<usize>>;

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

fn dijkstra(graph: &AdjMat, source: usize) -> (Vec<i64>, Vec<i64>) {
    // function Dijkstra(Graph, source):
    //    
    // for each vertex v in Graph.Vertices:
    //     dist[v] ← INFINITY
    //     prev[v] ← UNDEFINED
    //     add v to Q
    let mut dist = vec![-1; graph.len()];
    let mut prev = vec![-1; graph.len()];
    let mut open = Vec::new(); // open is Q
    for i in 0..graph.len() {
        // we're treating # as not on the graph, even if it's easier to keep
        // them in as empty holes in the adjacency matrix.
        if graph[i].len() > 0 {
            open.push(i);
        }
    }
    // dist[source] ← 0
    dist[source] = 0;
    //eprintln!("we're at {:?}", i2pos(source, grid));

    // while Q is not empty:
    while open.len() > 0 {
        // u ← vertex in Q with minimum dist[u]
        // Q.remove(u)
        open.sort_by_key(|x| dist[*x]);
        let u = open.pop().unwrap();
        //If the destination node has been marked visited (when planning a route between two specific
        //nodes) or if the smallest tentative distance among the nodes in the unvisited set is
        //infinity (when planning a complete traversal; occurs when there is no connection between
        //the initial node and remaining unvisited nodes), then stop. The algorithm has finished.
        if dist[u] == -1 {
            break;
        }
        //eprintln!("popped {:?} (dist: {})", i2pos(u, grid), dist[u]);

        // for each edge (u, v) in Graph:
        for v in &graph[u] {
            // alt ← dist[u] + Graph.Distance(u,v)
            let alt = dist[u] + 1;
            //eprintln!("  distance to {:?} is {} from {}", i2pos(*v, grid), alt, dist[*v]);

            // if alt < dist[v]:
            //     dist[v] ← alt
            //     prev[v] ← u
            // we use -1 as infinity, so alt < dist[*v] would always be false,
            // we add the first check to account for that.
            if dist[*v] == -1 || alt < dist[*v] {
                dist[*v] = alt;
                prev[*v] = u as i64;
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

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    -1
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
