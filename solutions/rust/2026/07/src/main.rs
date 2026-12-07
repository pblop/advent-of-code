mod rust_runner;

use std::collections::{HashMap, HashSet};

use rust_runner::runner;
use good_lp::*;

type Vec2 = (i32, i32);

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum LightInfo<'a> {
    Exact(Vec2),
    Relative(Vec2, &'a str),
    Between(&'a str, &'a str)
}

fn parseinput<'a>(input_data: &'a str) -> HashMap<&'a str, LightInfo<'a>> {
    let mut map: HashMap<&str, LightInfo> = HashMap::new();

    for line in input_data.lines() {
        let (word_, rest) = line.split_once("is").unwrap();
        let word = word_.trim();
        if rest.contains("at") {
            let (_, nums) = rest.split_once("at ").unwrap();
            let (xstr, ystr) = nums.split_once(",").unwrap();
            let pos: Vec2 = (xstr.parse().unwrap(), ystr.parse().unwrap());
            map.insert(word, LightInfo::Exact(pos));
        } else if rest.contains("from") {
            let (nums,from) = rest.split_once(" from ").unwrap();
            let (xstr, ystr) = nums.split_once(",").unwrap();
            let pos: Vec2 = (xstr.trim().parse().unwrap(), ystr.trim().parse().unwrap());
            map.insert(word, LightInfo::Relative(pos, from));
        } else if rest.contains("between") { 
            let (a_, b) = rest.split_once(" and ").unwrap();
            let (_, a) = a_.split_once("between").unwrap();
            map.insert(word, LightInfo::Between(a.trim(), b.trim()));
        } else {
            panic!("")
        }
    }
    
    map
}

fn find_position<'a>(name: &'a str, inputmap: &mut HashMap<&'a str, LightInfo<'a>>) -> Vec2 {
    match *inputmap.get(name).expect(format!("{name} doesn't exist in HashMap").as_str()) {
        LightInfo::Exact(p) => {
            // we found it, it's p.
            p
        }
        LightInfo::Relative(r, other) => {
            // we've partly found it.
            let other_position = find_position(other, inputmap);
            let p = (
                r.0 + other_position.0,
                r.1 + other_position.1
            );
            inputmap.entry(name)
                .and_modify(|e| *e = LightInfo::Exact(p));
            p
        },
        LightInfo::Between(a, b) => {
            let a_pos = find_position(a, inputmap); // 10379,13888
            let b_pos = find_position(b, inputmap); // 10623,13546

            let middle = (
                (a_pos.0 - b_pos.0)/2 + b_pos.0, 
                (a_pos.1 - b_pos.1)/2 + b_pos.1
            ); //10501,13717
            inputmap.entry(name)
                .and_modify(|e| *e = LightInfo::Exact(middle));
            middle
        }
    }
}

fn solve_pt1(input_data: &str, args: &[String]) -> String {
    let mut inputmap = parseinput(input_data);
    let pos = find_position("SHOVEL", &mut inputmap);
    format!("{},{}",pos.0,pos.1)
}


fn parseinput2<'a>(input_data: &'a str) -> HashMap<&'a str, HashSet<LightInfo<'a>>> {
    let mut map: HashMap<&str, HashSet<LightInfo>> = HashMap::new();

    for line in input_data.lines() {
        let (word_, rest) = line.split_once("is").unwrap();
        let word = word_.trim();
        if rest.contains("at") {
            let (_, nums) = rest.split_once("at ").unwrap();
            let (xstr, ystr) = nums.split_once(",").unwrap();
            let pos: Vec2 = (xstr.parse().unwrap(), ystr.parse().unwrap());

            let elem = LightInfo::Exact(pos);
            map.entry(word)
                .and_modify(|x| {x.insert(elem);})
                .or_insert(vec![elem].into_iter().collect());
        } else if rest.contains("from") {
            let (nums,from) = rest.split_once(" from ").unwrap();
            let (xstr, ystr) = nums.split_once(",").unwrap();
            let pos: Vec2 = (xstr.trim().parse().unwrap(), ystr.trim().parse().unwrap());
            let elem = LightInfo::Relative(pos, from);
            map.entry(word)
                .and_modify(|x| {x.insert(elem);})
                .or_insert(vec![elem].into_iter().collect());
        } else if rest.contains("between") { 
            let (a_, b) = rest.split_once(" and ").unwrap();
            let (_, a) = a_.split_once("between").unwrap();
            let elem = LightInfo::Between(a.trim(), b.trim());
            map.entry(word)
                .and_modify(|x| {x.insert(elem);})
                .or_insert(vec![elem].into_iter().collect());
        } else {
            panic!("")
        }
    }
    
    map
}
type InfoEq<'a> = (&'a str, LightInfo<'a>);
fn find_related<'a>(name: &'a str, inputmap: &HashMap<&'a str, LightInfo<'a>>) -> Vec<InfoEq<'a>> {
    let mut v: Vec<(&str, LightInfo)> = Vec::new();
    for (n, info) in inputmap {
        match info {
            LightInfo::Exact(_) => {
                if *n == name {
                    v.push((*n, *info));
                }
            }
            LightInfo::Relative(_, a) => {
                if *n == name || *a == name {
                    v.push((*n, *info));
                }
            },
            LightInfo::Between(a, b) => {
                if *n == name || *a == name || *b == name {
                    v.push((*n, *info));
                }
            }
            _ => {}
        }
    }
    v
}
fn find_position2<'a>(name: &'a str, inputmap: &mut HashMap<&'a str, LightInfo<'a>>) -> Vec2 {
    match inputmap.get(name) {
        Some(x) => {
            match *x {
                LightInfo::Exact(p) => {
                    // we found it, it's p.
                    p
                }
                LightInfo::Relative(r, other) => {
                    // we've partly found it.
                    let other_position = find_position2(other, inputmap);
                    let p = (
                        r.0 + other_position.0,
                        r.1 + other_position.1
                    );
                    inputmap.entry(name)
                        .and_modify(|e| *e = LightInfo::Exact(p));
                    p
                },
                LightInfo::Between(a, b) => {
                    let a_pos = find_position2(a, inputmap); // 10379,13888
                    let b_pos = find_position2(b, inputmap); // 10623,13546

                    let middle = (
                        (a_pos.0 - b_pos.0)/2 + b_pos.0, 
                        (a_pos.1 - b_pos.1)/2 + b_pos.1
                    ); //10501,13717
                    inputmap.entry(name)
                        .and_modify(|e| *e = LightInfo::Exact(middle));
                    middle
                }
            }
        }
        None => {
            eprintln!("finding {name} we're having some issues");
            let related = find_related(name, inputmap);
            eprintln!("related {related:?}");
            (1,1)
        }
    }
}

fn solve_all_possible<'a>(inputmap: &mut HashMap<&'a str, HashSet<LightInfo<'a>>>) -> u32 {
    let mut solved = 0;
    let keys = inputmap.keys().map(|k| *k).collect::<Vec<&str>>();
    for name in keys {
        let mut modifications = Vec::new();
        for info in inputmap.get(name).unwrap().clone() {
            match info {
                LightInfo::Exact(_) => { }
                LightInfo::Relative(r, other) => {
                    if let Some(other_infos) = inputmap.get(other) {
                        for other_info in other_infos {
                            if let LightInfo::Exact(other_position) = other_info {
                                let p = (
                                    r.0 + other_position.0,
                                    r.1 + other_position.1
                                );
                                modifications.push(LightInfo::Exact(p));
                            }
                        }
                    }
                },
                LightInfo::Between(a, b) => {
                    let mut modifications = Vec::new();
                    if let Some(a_infos) = inputmap.get(a) &&
                        let Some(b_infos) = inputmap.get(b) {
                        for a_info in a_infos {
                            if let LightInfo::Exact(a_pos) = a_info {
                                for b_info in b_infos {
                                    if let LightInfo::Exact(b_pos) = b_info {
                                        let middle = (
                                            (a_pos.0 - b_pos.0)/2 + b_pos.0, 
                                            (a_pos.1 - b_pos.1)/2 + b_pos.1
                                        ); //10501,13717
                                        modifications.push(LightInfo::Exact(middle));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let infos = inputmap.get_mut(name).unwrap();
        let prev_len = infos.len();
        infos.extend(modifications);
        solved += if prev_len == infos.len() { 0 } else { 1 };
    }
    solved
}
fn find_all_related<'a>(inputmap: &mut HashMap<&'a str, HashSet<LightInfo<'a>>>, related: &mut HashSet<&'a str>) -> u32 {
    let mut found = 0;

    for (n, infos) in inputmap {
        for info in infos.iter() {
            match info {
                LightInfo::Relative(_, a) => {
                    if related.contains(*n) || related.contains(*a) {
                        let prevlen = related.len();
                        related.insert(*n);
                        related.insert(*a);
                        found += if prevlen == related.len() { 0 } else { 1 };
                    }
                },
                LightInfo::Between(a, b) => {
                    if related.contains(*n) || related.contains(*a) || related.contains(*b) {
                        let prevlen = related.len();
                        related.insert(*n);
                        related.insert(*a);
                        related.insert(*b);
                        found += if prevlen == related.len() { 0 } else { 1 };
                    }
                }
                _ => {}
            }
        }
    }

    found
}
fn find_infoequations<'a>(inputmap: &mut HashMap<&'a str, HashSet<LightInfo<'a>>>, related: &mut HashSet<&'a str>) -> HashSet<InfoEq<'a>> {
    let mut set: HashSet<InfoEq<'a>> = HashSet::new();

    for (n, infos) in inputmap.iter() {
        for info in infos.iter() {
            match info {
                LightInfo::Exact(_) => { 
                    if related.contains(*n) {
                        set.insert((*n, *info));
                    }
                }
                LightInfo::Relative(_, a) => {
                    if related.contains(*n) || related.contains(*a) {
                        set.insert((*n, *info));
                    }
                },
                LightInfo::Between(a, b) => {
                    if related.contains(*n) || related.contains(*a) || related.contains(*b) {
                        set.insert((*n, *info));
                    }
                }
            }
        }
    }

    set
}
fn solve_pt2(input_data: &str, args: &[String]) -> String {
    let mut inputmap = parseinput2(input_data);

    while let solved = solve_all_possible(&mut inputmap) && solved != 0 {
        eprintln!("solved {solved}");
    }

    // find anything related to X, and anything related to anything related to that.
    let mut related: HashSet<&str> = HashSet::new();
    related.insert("X");
    while let changed = find_all_related(&mut inputmap, &mut related) && changed != 0 {
        eprintln!("changed {changed}");
    }
    eprintln!("Found {} related", related.len());
    //eprintln!("{related:?}");
    
    
    let infoequations = find_infoequations(&mut inputmap, &mut related);

    let mut vars = variables!();
    let mut named_vars = HashMap::new();
    for name in related {
        let xname = format!("x_{name}");
        let yname = format!("y_{name}");
        named_vars.insert(xname, vars.add_variable());
        named_vars.insert(yname, vars.add_variable());
    }

    let mut equations = Vec::new();
    for (name, info) in infoequations {
        let xname = named_vars[&format!("x_{name}")];
        let yname = named_vars[&format!("y_{name}")];

        match info {
            LightInfo::Exact((px,py)) => {
                equations.push(constraint!(xname == px));
                equations.push(constraint!(yname == py));
            },
            LightInfo::Relative((rx, ry), other) => {
                let xother = named_vars[&format!("x_{other}")];
                let yother = named_vars[&format!("y_{other}")];
                equations.push(constraint!(xname == rx + xother));
                equations.push(constraint!(yname == ry + yother));
            },
            LightInfo::Between(a, b) => {
                let xa = named_vars[&format!("x_{a}")];
                let ya = named_vars[&format!("y_{a}")];
                let xb = named_vars[&format!("x_{b}")];
                let yb = named_vars[&format!("y_{b}")];
                equations.push(constraint!(xname == (xa - xb)/2 + xb));
                equations.push(constraint!(yname == (ya - yb)/2 + yb));
            },
        }
    }
    let solution_res = vars
        .maximise(Expression::from(0.0))
        .using(default_solver)
        .with_all(equations)
        .solve();
    match solution_res {
        Ok(solution) => {
            eprintln!("found solution: ");
            let xX = named_vars[&format!("x_X")];
            let yX = named_vars[&format!("y_X")];
            return format!("{},{}", solution.value(xX), solution.value(yX));
        }
        Err(e) => {
            eprintln!("error: {e}");
        }
    }
    //eprintln!("{infoequations:?}");
    //for x in inputmap {
    //
    //}
    ////let pos = find_position2("X", &mut inputmap);
    //eprintln!("{pos:?}");
    "nothing".to_owned()
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
