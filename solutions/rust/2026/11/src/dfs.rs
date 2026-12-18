use std::collections::BTreeSet;

use crate::Instruction;

// this is dfs i think
type DfsInnerType = BTreeSet<i64>;
type DfsType = Vec<DfsInnerType>;
pub fn dfs_solution(instructions: &Vec<Instruction>) -> i64 {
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
                    let first_solution = instruction.apply_opposite_nocond(y);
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
                    let solution = instruction.apply_opposite_nocond(y);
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

// this is dfs
pub fn recursive_solution(instructions: &Vec<Instruction>, y: i64, depth: usize) -> usize {
    if depth == instructions.len() {
        // base case
        return 1;
    }

    if depth < 50 {
        eprintln!("{: >tabsize$}recursive_solution({y},{depth})", "", tabsize = depth*2);
    }
    let inst = &instructions[instructions.len()-1-depth];
    if let Some(_) = inst.condition {
        let first_solution = inst.apply_opposite_nocond(y);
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
            inst.apply_opposite_nocond(y), 
            depth+1
        )
    }
}
