mod rust_runner;

use std::{cmp::Ordering, collections::{BinaryHeap, HashMap}};

use rust_runner::runner;

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let nums:Vec<i32> = input_data.split("\n")
        .map(|x| i32::from_str_radix(x, 10).unwrap())
        .collect();

    let mut map: HashMap<i32, i32> = HashMap::new();
    let mut top3 = vec![];
    for num in nums {
        *map.entry(num).or_default() += 1;
        let val = *map.entry(num).or_default();

        if top3.contains(&num) {
            continue;
        }

        if top3.len() < 3 {
            top3.push(num);
        } else {
            for i in 0..top3.len() {
                let topnum = top3[i];
                let topval = *map.entry(topnum).or_default();
                if val > topval {
                    top3[i] = num;
                    break;
                }
            }
        }
    }
    
    eprintln!("{:?}", top3);
    top3.into_iter().fold(1, |acc, x| acc * x as i64)
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct numfreq {
    num: i32,
    freq: i32
}


// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for numfreq {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other.freq.cmp(&self.freq)
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for numfreq {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    let nums:Vec<i32> = input_data.split("\n")
        .map(|x| i32::from_str_radix(x, 10).unwrap())
        .collect();

    let mut map: HashMap<i32, i32> = HashMap::new();
    for num in nums {
        *map.entry(num).or_default() += 1;
    }

    let mut heap: BinaryHeap<numfreq> = BinaryHeap::new();
    for num in map.keys() {
        let val = *map.get(num).unwrap_or(&0);
        heap.push(numfreq {num: *num, freq: val})
    }
    
    let top3 = vec![heap.pop().unwrap(), heap.pop().unwrap(), heap.pop().unwrap()];
    eprintln!("{:?}", top3);
    top3.into_iter().fold(1, |acc, x| acc * x.num as i64)
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
