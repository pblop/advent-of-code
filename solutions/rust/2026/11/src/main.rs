mod rust_runner;

use core::{fmt, num, slice};
use std::{collections::{BTreeSet, HashSet}, ops::Range, sync::{Arc, Mutex, mpsc}, thread, time::{Duration, Instant}};

use indicatif::{ProgressBar, ProgressIterator, ProgressStyle};
use rust_runner::runner;
use rustc_hash::{FxBuildHasher, FxHashSet};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Comparison {
    LT, GT, LTEQ, GTEQ
}
impl Comparison {
    fn opposite(&self) -> Comparison {
        match self {
            Comparison::LT => Comparison::GTEQ,
            Comparison::GT => Comparison::LTEQ,
            Comparison::GTEQ => Comparison::LT,
            Comparison::LTEQ => Comparison::GT
        }
    }
}
impl Comparison {
    fn cmp<T : PartialOrd>(&self, a: T, b: T) -> bool {
        match self {
            Comparison::LT => a < b,
            Comparison::GT => a > b,
            Comparison::LTEQ => a <= b,
            Comparison::GTEQ => a >= b,
        }
    }
}
impl fmt::Display for Comparison {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Write strictly the first element into the supplied output
        // stream: `f`. Returns `fmt::Result` which indicates whether the
        // operation succeeded or failed. Note that `write!` uses syntax which
        // is very similar to `println!`.
        write!(f, "{}", match self {
            Comparison::LT => "<",
            Comparison::GT => ">",
            Comparison::GTEQ => ">=",
            Comparison::LTEQ => "<="
        })
    }
}

#[derive(Debug)]
struct Condition {
    lt: bool, // < true | > false
    num: i64,
    cmp: Comparison
}
impl Condition {
    fn is_true(&self, acc: i64) -> bool {
        if self.lt {
            acc < self.num
        } else {
            acc > self.num
        }
    }
}
impl fmt::Display for Condition {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Write strictly the first element into the supplied output
        // stream: `f`. Returns `fmt::Result` which indicates whether the
        // operation succeeded or failed. Note that `write!` uses syntax which
        // is very similar to `println!`.
        write!(f, "if acc {} {}", self.cmp, self.num)
    }
}

#[derive(Debug)]
struct Instruction {
    number: i64,
    negative: i64,
    condition: Option<Condition>
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if let Some(ref condition) = self.condition && !condition.is_true(acc) {
            return acc;
        }

        self.negative * acc + self.number
    }
    fn apply_nocond(&self, acc: i64) -> i64 {
        self.negative * acc + self.number
    }
    fn apply_opposite(&self, y: i64) -> i64 {
        // y = a - x; y-a=-x; x=-y+a
        // y = a + x; y-a=x;  x=y-a
        let opposite_negative = if self.negative < 0 { 1 } else { -1 };
        self.negative * y + opposite_negative * self.number // =x
    }
}

impl fmt::Display for Instruction {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Write strictly the first element into the supplied output
        // stream: `f`. Returns `fmt::Result` which indicates whether the
        // operation succeeded or failed. Note that `write!` uses syntax which
        // is very similar to `println!`.
        write!(f, "acc = {}acc + {}", if self.negative == -1 {"-"} else {""}, self.number)?;

        if let Some(ref condition) = self.condition {
            write!(f, " {}", condition)?;
        }

        Ok(())
    }
}

fn parse_input(input_data: &str) -> Vec<Instruction> {
    let mut vec = Vec::new();
    
    for line in input_data.lines() {
        // we don't have regex, so let's be hard to read
        
        // operation AND condition
        let (_, operation_condition) = line.split_once("=").unwrap();

        let (operation, condition_opt) = {
            if operation_condition.contains("if") {
                let (op,con) = operation_condition.split_once(" if acc ").unwrap();
                (op, Some(con))
            } else {
                (operation_condition, None)
            }
        };

        let split_operation = operation.trim().split(" ").collect::<Vec<_>>();
        //eprintln!("{split_operation:?}");
        let number: i64 = split_operation.iter().filter_map(|s| s.parse().ok()).next().unwrap();
        let operator: &str = split_operation.iter().filter(|&&x| x.len() == 1 && (x == "+" || x == "-")).next().unwrap();
        let negative = if operator == "-" { -1 } else { 1 };

        let condition: Option<Condition> = condition_opt.map(|condition| {
            let split_condition = condition.trim().split(" ").collect::<Vec<_>>();

            //eprintln!("{split_condition:?}");
            Condition {
                lt: split_condition[0] == "<",
                num: split_condition[1].parse().unwrap(),
                cmp: if split_condition[0] == "<" {Comparison::LT} else {Comparison::GT}
            }
        });

        //eprintln!("{number} | {operator} | {split_condition:?}");

        vec.push(Instruction {
            number, negative, condition
        })

    }

    vec
}

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let instructions = parse_input(input_data);

    let mut acc = 412;
    for inst in instructions {
        eprintln!("{acc} | {inst}");
        acc = inst.apply(acc);
    }
    acc
}

fn normalize_pair((cmp, num): (Comparison, i64)) -> (Comparison, i64) {
    match cmp {
        Comparison::GTEQ => (Comparison::GT, num-1),
        Comparison::LTEQ => (Comparison::LT, num+1),
        _ => (cmp, num),
    }
}

// this is dfs
fn recursive_solution(instructions: &Vec<Instruction>, y: i64, depth: usize) -> usize {
    if depth == instructions.len() {
        // base case
        return 1;
    }

    if depth < 50 {
        eprintln!("{: >tabsize$}recursive_solution({y},{depth})", "", tabsize = depth*2);
    }
    let inst = &instructions[instructions.len()-1-depth];
    if let Some(_) = inst.condition {
        let first_solution = inst.apply_opposite(y);
        let second_solution = y;

        let mut sum = 0;
        //eprintln!("{: >tabsize$}=>{inst}=>obj: {y} => {first_solution}, {second_solution}", "", tabsize = depth*2);

        if inst.apply(first_solution) == y {
            sum += recursive_solution(instructions, first_solution, depth+1);
        }
        if inst.apply(second_solution) == y {
            sum += recursive_solution(instructions, second_solution, depth+1);
        }
        sum
    } else {
        //eprintln!("{: >tabsize$}=>{inst}=>obj: {y} => {}", "", inst.apply_opposite(y), tabsize = depth*2);
        recursive_solution(
            instructions, 
            inst.apply_opposite(y), 
            depth+1
        )
    }
}

// this is bfs
type BfsType = BTreeSet<i64>;
fn bfs_solution(instructions: &Vec<Instruction>) -> i64 {
    //let mut objectives = FxHashSet::default();// HashSet::with_capacity_and_hasher(20_000_000, FxBuildHasher::default());
    let mut objectives: BfsType = BTreeSet::new(); // Vec::with_capacity(50_000_000);
    let mut new_objectives: BfsType = BTreeSet::new(); // Vec::with_capacity(50_000_000);
    objectives.insert(2026);

    //let style = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta} {msg}").unwrap().progress_chars("##-");
    //let bar = ProgressBar::new(instructions.len() as u64).with_style(style);
    let mut i = 0;
    for instruction in instructions.iter().rev() {
        i += 1;
        eprintln!("{i} => {}", objectives.len());
        //eprintln!("{objectives:?}");
        //bar.inc(1);
        //let loop_start = Instant::now();
        //let mut new_objectives = FxHashSet::default(); //with_capacity_and_hasher(20_000_000, FxBuildHasher::default());
        if let Some(_) = instruction.condition {
            // instead of creating a new set, we clear the old one, this way we
            // prevent allocs when inserting.
            new_objectives.clear();
            //eprintln!("  objs: {objectives:?}");
            //let style2 = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta} objectives").unwrap().progress_chars("##-");

            //let mut apply_time = Duration::new(0, 0);
            //let mut insert_time = Duration::new(0, 0);
            //let objectives_loop_start = Instant::now();
            for &y in objectives.iter()/*.progress_with_style(style2)*/ {
                // we need to check whether the objective could've come from this or not.
                //NOTE: i've abandoned this analytical approach... now i'm brute-forcing this 
                //part by checking the xs the other way around.

                //let application_start = Instant::now();
                let first_solution = instruction.apply_opposite(y);
                let second_solution = y;
                //apply_time += application_start.elapsed();

                //new_objectives.extend(
                //    vec![first_solution, second_solution].iter()
                //        .filter(|&&tentative_x | instruction.apply(tentative_x) == y)
                //);

                //eprintln!("{instruction}=>obj: {y} => {first_solution}, {second_solution}");
                if instruction.apply(first_solution) == y {
                    //let insert_start = Instant::now();
                    //new_objectives.insert(first_solution);
                    new_objectives.insert(first_solution);
                    //insert_time += insert_start.elapsed();
                }
                if instruction.apply(second_solution) == y {
                    //let insert_start = Instant::now();
                    //new_objectives.insert(second_solution);
                    new_objectives.insert(second_solution);
                    //insert_time += insert_start.elapsed();
                }
            }
            //let objectives_clone_start = Instant::now();
            //let new_objectives_set = FxHashSet::from_iter(new_objectives.into_iter());
            //new_objectives.sort_unstable();
            //new_objectives.dedup();
            objectives.clone_from(&new_objectives);
            //let objectives_clone_end = Instant::now();
            //objectives = HashSet::from_iter(new_objectives.into_iter());
            //eprintln!("instruction finished (condition). ");
            //eprintln!("  total time: {}s", (objectives_clone_end - loop_start).as_secs_f64());
            //eprintln!("  loop time:  {}s", (objectives_clone_start - objectives_loop_start).as_secs_f64());
            //eprintln!("    apply time:  {}s", apply_time.as_secs_f64());
            //eprintln!("    insert time: {}s", insert_time.as_secs_f64());
            //eprintln!("  clone time: {}s", (objectives_clone_end - objectives_clone_start).as_secs_f64());
        } else {
            //let objectives_iter_start = Instant::now();
            objectives = objectives.iter().map(|&x| instruction.apply_opposite(x)).collect();
            //let objectives_iter_end = Instant::now();
            //eprintln!("instruction finished (no condition). ");
            //eprintln!("  total time: {}s", (objectives_iter_end - loop_start).as_secs_f64());
            //eprintln!("   iter time: {}s", (objectives_iter_end - objectives_iter_start).as_secs_f64());
        }

        //bar.set_message(format!("{}", objectives.len()));
    }
    objectives.len() as i64
}
// parallel bfs
type PbfsType = Vec<i64>;
fn pbfs_solution(instructions: &Vec<Instruction>) -> i64 {
    //let mut objectives = FxHashSet::default();// HashSet::with_capacity_and_hasher(20_000_000, FxBuildHasher::default());
    let mut objectives: PbfsType = Vec::new(); // Vec::with_capacity(50_000_000);
    let mut new_objectives: Arc<Mutex<PbfsType>> = Arc::new(Mutex::new(Vec::new())); // Vec::with_capacity(50_000_000);
    objectives.push(2026);

    //let style = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta} {msg}").unwrap().progress_chars("##-");
    //let bar = ProgressBar::new(instructions.len() as u64).with_style(style);
    let mut i = 0;
    for instruction in instructions.iter().rev() {
        i += 1;
        eprint!("{i} => {} => ", objectives.len());
        //eprintln!("{objectives:?}");
        //bar.inc(1);
        //let loop_start = Instant::now();
        //let mut new_objectives = FxHashSet::default(); //with_capacity_and_hasher(20_000_000, FxBuildHasher::default());
        if let Some(_) = instruction.condition {
            // instead of creating a new set, we clear the old one, this way we
            // prevent allocs when inserting.
            //new_objectives.get_mut().unwrap().clear();
            new_objectives.lock().unwrap().clear();
            //eprintln!("  objs: {objectives:?}");
            //let style2 = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta} objectives").unwrap().progress_chars("##-");

            //let mut apply_time = Duration::new(0, 0);
            //let mut insert_time = Duration::new(0, 0);
            //let objectives_loop_start = Instant::now();
            const MAX_SPLITS: usize = 50;
            const MIN_ELEM_PER_SPLIT: usize = 10000;
            let num_splits = (objectives.len() / MIN_ELEM_PER_SPLIT).min(MAX_SPLITS).max(1);
            let elems_per_split = objectives.len() / num_splits;

            thread::scope(|s| {
                //let (tx, rx) = mpsc::channel();

                for spliti in 0..num_splits {
                    //let split_tx = tx.clone();
                    let slice_start = spliti * elems_per_split;
                    let slice_end = if spliti == num_splits-1 {objectives.len()} else {(spliti+1)*elems_per_split};
                    let objectives_slice = &objectives[slice_start..slice_end];
                    let new_objectives_ref = new_objectives.clone();
                    s.spawn(move || {
                        let mut thread_new_objectives = Vec::new();

                        for &y in objectives_slice.iter()/*.progress_with_style(style2)*/ {
                            // we need to check whether the objective could've come from this or not.
                            //NOTE: i've abandoned this analytical approach... now i'm brute-forcing this 
                            //part by checking the xs the other way around.

                            let first_solution = instruction.apply_opposite(y);
                            let second_solution = y;

                            if instruction.apply(first_solution) == y {
                                thread_new_objectives.push(first_solution);
                            }
                            if instruction.apply(second_solution) == y {
                                thread_new_objectives.push(second_solution);
                            }
                        }

                        eprint!("{spliti} ");
                        new_objectives_ref.lock().unwrap().extend(thread_new_objectives);
                        //split_tx.send(thread_new_objectives).unwrap();
                    });
                }

                //drop(tx);
                //for received in &rx {
                //    eprintln!("received {}", received.len());
                //    //new_objectives.extend(received.into_iter());
                //}
            });


            //let objectives_clone_start = Instant::now();
            //let new_objectives_set = FxHashSet::from_iter(new_objectives.into_iter());
            eprint!("| sorting...");
            new_objectives.lock().unwrap().sort_unstable();
            new_objectives.lock().unwrap().dedup();
            eprint!(" cloning...");
            objectives.clone_from(&new_objectives.lock().unwrap());
            eprint!("  done");
            //let objectives_clone_end = Instant::now();
            //objectives = HashSet::from_iter(new_objectives.into_iter());
            //eprintln!("instruction finished (condition). ");
            //eprintln!("  total time: {}s", (objectives_clone_end - loop_start).as_secs_f64());
            //eprintln!("  loop time:  {}s", (objectives_clone_start - objectives_loop_start).as_secs_f64());
            //eprintln!("    apply time:  {}s", apply_time.as_secs_f64());
            //eprintln!("    insert time: {}s", insert_time.as_secs_f64());
            //eprintln!("  clone time: {}s", (objectives_clone_end - objectives_clone_start).as_secs_f64());
        } else {
            //let objectives_iter_start = Instant::now();
            objectives = objectives.iter().map(|&x| instruction.apply_opposite(x)).collect();
            //let objectives_iter_end = Instant::now();
            //eprintln!("instruction finished (no condition). ");
            //eprintln!("  total time: {}s", (objectives_iter_end - loop_start).as_secs_f64());
            //eprintln!("   iter time: {}s", (objectives_iter_end - objectives_iter_start).as_secs_f64());
        }

        eprintln!("");

        //bar.set_message(format!("{}", objectives.len()));
    }
    objectives.len() as i64
}



// this is dfs i think
type DfsInnerType = BTreeSet<i64>;
type DfsType = Vec<DfsInnerType>;
fn dfs_solution(instructions: &Vec<Instruction>) -> i64 {
    //let mut objectives = FxHashSet::default();// HashSet::with_capacity_and_hasher(20_000_000, FxBuildHasher::default());
    let mut objectives: Vec<DfsInnerType> = vec![BTreeSet::new(); instructions.len()+1];
    let objlen = objectives.len();
    objectives[0].insert(2026);

    const MAX_BATCH_SIZE: i64 = 10000;
    // sum of lengths of all objectives, but the last.
    let calc_objective_lengths_sum = |obj: &DfsType| {
        obj[0..obj.len()-1].iter().fold(0, |acc, e| acc + e.len())
    };
    let show_obj_lens = |obj: &DfsType| {
        let mut total = 0;
        let mut partial = String::new();
        let mut first_num = true;
        for (i, o) in obj.iter().enumerate() {
            if o.len() != 0 || !first_num {
                total += o.len();
                if first_num && i != 0 {
                    partial += format!("skipped {i} ").as_str();
                }
                partial += format!("{:3} ", o.len()).as_str();
                first_num = false;
            }
        }

        eprintln!("{total} - {partial}");
    };

    let mut objective_lengths_sum = calc_objective_lengths_sum(&objectives);
    while objective_lengths_sum > 0 {
        show_obj_lens(&objectives);
        //eprintln!("{objective_lengths_sum} - {}", objectives.last().unwrap().len());
        for bi in (0..objlen-1).rev() {
            let [bucket, next_bucket] = objectives.get_disjoint_mut([bi, bi+1]).unwrap();
            // we start from the back, we ignore the last bucket, and we go through
            // each of the buckets, operating on up to MAX_BATCH_SIZE elements.
            let instruction = &instructions[instructions.len()-1-bi];
            //eprintln!("  currently in {bi}: {} ({instruction})", bucket.len());

            let mut el_count = 0;
            //while el_count < MAX_BATCH_SIZE && let Some(y) = bucket.pop() {
            while el_count < MAX_BATCH_SIZE && let Some(y) = bucket.iter().next().cloned() {
                bucket.remove(&y);

                //eprint!("    {y} => ");
                if let Some(_) = instruction.condition {
                    let first_solution = instruction.apply_opposite(y);
                    let second_solution = y;

                    if instruction.apply(first_solution) == y {
                        //eprint!("{first_solution} ");
                        //let insert_start = Instant::now();
                        //new_objectives.insert(first_solution);
                        next_bucket.insert(first_solution);
                        //insert_time += insert_start.elapsed();
                    }
                    if instruction.apply(second_solution) == y {
                        //eprint!("{second_solution}");
                        //let insert_start = Instant::now();
                        //new_objectives.insert(second_solution);
                        next_bucket.insert(second_solution);
                        //insert_time += insert_start.elapsed();
                    }
                } else {
                    let solution = instruction.apply_opposite(y);
                    //eprint!("{solution}");
                    next_bucket.insert(solution);
                }
                //eprintln!();
                //next_bucket.sort_unstable();
                //next_bucket.dedup();
                el_count += 1;
            }
        }
        objective_lengths_sum = calc_objective_lengths_sum(&objectives);
    }

    objectives.last().unwrap().len() as i64
}

#[derive(Debug)]
struct MRange {
    start: i64,
    end: i64
}
impl MRange {
    fn one(num: i64) -> MRange {
        MRange::from_len(num, 1)
    }
    fn from_bounds(start: i64, end: i64) -> MRange {
        MRange { start, end }
    }
    fn from_len(start: i64, len: i64) -> MRange {
        MRange { start, end: start+len}
    }
    fn as_native(&self) -> Range<i64> {
        self.start..self.end
    }
    fn contains(&self, num: i64) -> bool {
        (self.start..self.end).contains(&num)
    }
    fn is_beside(&self, num: i64) -> bool {
        num == self.start-1 || num == self.end
    }
    fn len(&self) -> usize {
        (self.end-self.start) as usize
    }
    /// extend if beside
    fn extend(&mut self, num: i64) -> bool {
        if num == self.start-1 {
            self.start -= 1;
            true
        } else if num == self.end{
            self.end += 1;
            true
        } else {
            false
        }
    }
}

fn bfs_ranges(instructions: &Vec<Instruction>) -> i64 {
    let mut objectives: Vec<MRange> = Vec::new(); // Vec::with_capacity(50_000_000);
    let mut new_objectives: Vec<i64> = Vec::new(); // Vec::with_capacity(50_000_000);
    objectives.push(MRange::one(2026));

    //let style = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta} {msg}").unwrap().progress_chars("##-");
    //let bar = ProgressBar::new(instructions.len() as u64).with_style(style);
    let mut i = 0;
    for instruction in instructions.iter().rev() {
        i += 1;
        eprintln!("{i} => {}", objectives.len());
        eprintln!("{objectives:?}");
        eprintln!("need to apply {instruction}");
        //bar.inc(1);
        if let Some(_) = instruction.condition {
            // instead of creating a new set, we clear the old one, this way we
            // prevent allocs when inserting.
            new_objectives.clear();

            for range in objectives.iter()/*.progress_with_style(style2)*/ {
                let run_for_y = |y: i64| {
                    let first_solution = instruction.apply_opposite(y);
                    let second_solution = y;
                    (if instruction.apply(first_solution) == y {
                        Some(first_solution)
                    } else {None},
                    if instruction.apply(second_solution) == y {
                        Some(second_solution)
                    } else {None})
                };

                if range.len() > 1 {
                    let range_start = run_for_y(range.start);
                    let range_final = run_for_y(range.end-1);

                    let solution_diff = |a: Option<i64>, b: Option<i64>| {
                        if let Some(av) = a && let Some(bv) = b {
                            Ok(Some(bv-av))
                        } else {
                            if a == b {
                                Ok(None)
                            } else {
                                // one of them must be none, if they're different, one is NOT none
                                Err(())
                            }
                        }
                    };

                    let diff_first = solution_diff(range_start.0, range_final.0);
                    let diff_second = solution_diff(range_start.1, range_final.1);
                    let prediction = if let Ok(first) = diff_first && 
                                              let Ok(second) = diff_second && 
                                              (first == None || second == None || first.unwrap().eq(&second.unwrap())) {
                        true
                    } else {
                        false
                    };

                    eprintln!("  prediction: {prediction} {range_start:?} | {range_final:?}");
                }


                // we need to check whether the objective could've come from this or not.
                for y in range.as_native() {
                    let first_solution = instruction.apply_opposite(y);
                    let second_solution = y;
                    if instruction.apply(first_solution) == y {
                        new_objectives.push(first_solution);
                    }
                    if instruction.apply(second_solution) == y {
                        new_objectives.push(second_solution);
                    }
                }
            }
            //let objectives_clone_start = Instant::now();
            //let new_objectives_set = FxHashSet::from_iter(new_objectives.into_iter());
            //objectives.clone_from(&new_objectives);
            //let objectives_clone_end = Instant::now();
            //objectives = HashSet::from_iter(new_objectives.into_iter());
            //eprintln!("instruction finished (condition). ");
            //eprintln!("  total time: {}s", (objectives_clone_end - loop_start).as_secs_f64());
            //eprintln!("  loop time:  {}s", (objectives_clone_start - objectives_loop_start).as_secs_f64());
            //eprintln!("    apply time:  {}s", apply_time.as_secs_f64());
            //eprintln!("    insert time: {}s", insert_time.as_secs_f64());
            //eprintln!("  clone time: {}s", (objectives_clone_end - objectives_clone_start).as_secs_f64());
        } else {
            //let objectives_iter_start = Instant::now();
            new_objectives = objectives.iter().flat_map(|range| range.as_native().map(|y| instruction.apply_opposite(y))).collect();

            //let objectives_iter_end = Instant::now();
            //eprintln!("instruction finished (no condition). ");
            //eprintln!("  total time: {}s", (objectives_iter_end - loop_start).as_secs_f64());
            //eprintln!("   iter time: {}s", (objectives_iter_end - objectives_iter_start).as_secs_f64());
        }
        new_objectives.sort_unstable();
        new_objectives.dedup();
        objectives = new_objectives.iter().fold(Vec::new(), |mut acc, &num| {
            if acc.len() == 0 {
                // we need to add the first range.
                acc.push(MRange::one(num));
            } else {
                //eprint!("trying to extend {:?} with {}", acc.last().unwrap(), num);
                // now we just need to see if the last range is beside us.
                // if that's the case, we extend it.
                // otherwise, we make a new one.
                if !acc.last_mut().unwrap().extend(num) {
                    //eprintln!("didn't do it");
                    // thsi is the otherwise
                    acc.push(MRange::one(num));
                } else {
                    //eprintln!("did it");
                }
            }
            acc
        });

        //bar.set_message(format!("{}", objectives.len()));
    }
    eprintln!("{objectives:?}");
    objectives.into_iter().fold(0, |acc, range| acc + range.len()) as i64
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    let instructions = parse_input(input_data);

    // I can see two ways of solving this:
    //
    // (1) we track the way this goes down. meaning, we get the full -inf..inf
    // range, and we start splitting it depending on ifs, and applying the 
    // operations, and when we reach the end, we see which of the end ranges
    // is generated by which of the initial ranges.
    // e.g.: (starting)
    //   (-inf, inf)                              | (1) acc < 460
    //   (-inf, 460), [460, inf)                  | (1) acc + 48
    //   (-inf, 508), [508, inf)                  | (2) 1538 - acc
    //   (-inf, 1030), [1030, inf)                | (3) acc > 1055
    //   (-inf, 1030), [1030, 1055), [1055, inf)  | ...
    // I'm starting to think this one is not very fruitful.
    //
    // (2) learning to apply the operations in reverse, and how that gives
    // us a range of numbers.
    //
    // this works like so, with an example and then a general solution:
    //   acc + 48    if acc < 460
    // that means:
    //          { acc + 48    if acc < 460
    //   acc' = {
    //          { acc         otherwise
    // in another way:
    //   y = x + 48    (x < 460)    -> y < 460 + 48 < 508 
    //   x = y - 48    (y < 508)
    //
    //   y = x         (x >= 460)   -> y >= 460
    //   x = y         (y >= 460)
    //   
    // when y is in [460, 508) it could have gone in through either of the
    // branches. for example:
    //   - x = 460 -> y = 460
    //   - x = 412 -> y = 412 + 48 = 460
    // 
    // applying this reasoning, we have four possible scenarios.
    // we'll deal with a general form with the following names:
    //   y = x + a     (x $op$ b)
    //   
    //   - a is positive, $op$ is <   (the one in the example).
    //     double values in [b, b+a). 
    //     the main equation (the one with +a) has y < b+a,
    //     and the other equation has              y >= b
    //
    //   - a is negative, $op$ is <:
    //     no values in [b-a, a)
    //     the main equation has                   y < b-a,
    //     and the other equation has              y >= b
    //
    //   - a is positive, $op$ is >:
    //     no values in (a, b+a]
    //     the main equation has                   y < b+a,
    //     and the other equation has              y <= b
    //
    //   - a is negative, $op$ is >:
    //     no values in (b-a, b)
    //     the main equation has                   y > b-a,
    //     and the other equation has              y <= b
    // 
    //
    // i just noticed we can also have -y be negative. we have another 4 cases... :facepalm:
    // let's do this in code.
    
    //recursive_solution(&instructions, 2026, 0) as i64
    //dfs_solution(&instructions)
    //pbfs_solution(&instructions)
    bfs_ranges(&instructions)
}

//for instruction: acc = -acc + 4765 if acc < 2382
//for instruction: Instruction { number: 4765, negative: -1, condition: Some(Condition { lt: true, num: 2382, cmp: LT }) }
//  limits for main: x < 2382 -> y < 2383
//  limits for seco: x >= 2382 -> y >= 2382
//  [(GTEQ, 2382), (LT, 2383)]
//  [(GT, 2381), (LT, 2383)]
//  inwards: true
//  objs: [2385]
//    2385 => [false, true]
// x=2380 | y = 4765-x if x < 2382 => x = 4765-y  if y < 
// x=2385 | y = x

fn main() {
    runner(solve_pt1, solve_pt2);
}
