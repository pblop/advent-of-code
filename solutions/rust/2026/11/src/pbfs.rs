use std::{sync::{Arc, Mutex}, thread};

use crate::Instruction;

// parallel bfs
type PbfsType = Vec<i64>;
pub fn pbfs_solution(instructions: &Vec<Instruction>) -> i64 {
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

                            let first_solution = instruction.apply_opposite_nocond(y);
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
            objectives = objectives.iter().map(|&x| instruction.apply_opposite_nocond(x)).collect();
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
