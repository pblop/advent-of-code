mod rust_runner;
mod dfs;
mod pbfs;
mod bfs;
mod ranges;

use core::{fmt, num, slice};
use std::{collections::{BTreeSet, HashSet}, ops::Range, sync::{Arc, Mutex, mpsc}, thread, time::{Duration, Instant}};

use indicatif::{ProgressBar, ProgressIterator, ProgressStyle};
use rust_runner::runner;
use rustc_hash::{FxBuildHasher, FxHashSet};

use crate::{bfs::bfs_solution, ranges::bfs_ranges};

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
    fn opposite_strict(&self) -> Comparison {
        match self {
            Comparison::LT => Comparison::GT,
            Comparison::GT => Comparison::LT,
            _ => panic!("non-strict comparison doesn't have a strict alternative")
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
    num: i64,
    cmp: Comparison
}
impl Condition {
    fn is_true(&self, acc: i64) -> bool {
        self.cmp.cmp(acc, self.num)
    }
    fn is_true_opposite(&self, acc: i64) -> bool {
        self.cmp.opposite().cmp(acc, self.num)
    }
    fn is_true_opposite_strict(&self, acc: i64) -> bool {
        self.cmp.opposite_strict().cmp(acc, self.num)
    }

    fn with_num(&self, num: i64) -> Condition {
        Condition {
            num,
            cmp: self.cmp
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

        self.apply_nocond(acc)
    }
    fn apply_nocond(&self, acc: i64) -> i64 {
        self.negative * acc + self.number
    }
    fn apply_opposite_nocond(&self, y: i64) -> i64 {
        // y = a - x; y-a=-x; x=-y+a
        // y = a + x; y-a=x;  x=y-a
        let opposite_negative = if self.negative < 0 { 1 } else { -1 };
        self.negative * y + opposite_negative * self.number // =x
    }
    fn apply_opposite(&self, y: i64) -> Vec<i64> {
        // The comments for this function are wrong, but the code is correct. I 
        // don't know why the code is correct. For me it would make sense if this
        // was as the comments say, but it's the other way around. :shrug:
        let mut possibilities = Vec::new();

        // Cases for just returning x=y:
        // - we have a condition 'x < b' => it's true that 'y >= b' (opposite)
        //                       'x > b' => it's true that 'y <= b'
        // For this, we use the original limit, so we use the original condition.
        if self.condition.as_ref().is_some_and(|condition| condition.is_true_opposite(y)) {
            //eprintln!("    has_condition: {}", self.condition.is_some());
            //eprintln!("    (1) {y} => {y}");
            possibilities.push(y);
            //possibilities.push(self.apply_opposite_nocond(y));
        }

        // if self.condition is 'x < b', cond_applied_num is 'x < f(b)'
        let cond_applied_num = self.condition.as_ref().map(|c| {
            let limit = c.num;
            let new_limit = self.apply_nocond(limit);
            //eprintln!("    limits for main: {c} -> {new_limit}");
            c.with_num(new_limit)
        });

        // Cases for applying the equation in reverse:
        // - we don't have a condition
        // - we have a condition:
        //   - acc is positive: 
        //     we have a condition 'x < b' => it's true that 'y < f(x)' (same)
        //                         'x > b' => it's true that 'y > f(x)'
        //   - acc is negative: 
        //     we have a condition 'x < b' => it's true that 'y > f(x)' (opposite, but always strict)
        //                         'x > b' => it's true that 'y < f(x)'
        if cond_applied_num.as_ref().is_none_or(|condition| {
            if self.negative == 1 {
                // acc is positive
                condition.is_true(y)
            } else {
                // acc is negative
                condition.is_true_opposite_strict(y)
            }
        }) {
            //eprintln!("    (2) {y} => {}", self.apply_opposite_nocond(y));
            possibilities.push(self.apply_opposite_nocond(y));
        }
                
        possibilities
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

    let mut acc = 2026;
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
    //bfs_solution(&instructions)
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
