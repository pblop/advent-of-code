use std::collections::BTreeSet;

use crate::Instruction;

// this is bfs
type BfsType = BTreeSet<i64>;
pub fn bfs_solution(instructions: &Vec<Instruction>) -> i64 {
    //let mut objectives = FxHashSet::default();// HashSet::with_capacity_and_hasher(20_000_000, FxBuildHasher::default());
    let mut objectives: BfsType = BTreeSet::new(); // Vec::with_capacity(50_000_000);
    let mut new_objectives: BfsType = BTreeSet::new(); // Vec::with_capacity(50_000_000);
    objectives.insert(2026);

    //let style = ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {eta} {msg}").unwrap().progress_chars("##-");
    //let bar = ProgressBar::new(instructions.len() as u64).with_style(style);
    let mut i = 0;
    for instruction in instructions.iter().rev() {
        i += 1;
        eprintln!("{i} => {}, {instruction}", objectives.len());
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
                let first_solution = instruction.apply_opposite_nocond(y);
                let second_solution = y;
                //apply_time += application_start.elapsed();

                //new_objectives.extend(
                //    vec![first_solution, second_solution].iter()
                //        .filter(|&&tentative_x | instruction.apply(tentative_x) == y)
                //);

                //eprintln!("{instruction}=>obj: {y} => {first_solution}, {second_solution}");
                let my_opposites = instruction.apply_opposite(y);
                eprint!("  {y} => ");
                let is_first_solution_ok = instruction.apply(first_solution) == y;
                let is_second_solution_ok = instruction.apply(second_solution) == y;
                if is_first_solution_ok {
                    //let insert_start = Instant::now();
                    //new_objectives.insert(first_solution);
                    new_objectives.insert(first_solution);
                    //insert_time += insert_start.elapsed();
                    eprint!("{first_solution}, ");
                }
                if is_second_solution_ok {
                    //let insert_start = Instant::now();
                    //new_objectives.insert(second_solution);
                    new_objectives.insert(second_solution);
                    //insert_time += insert_start.elapsed();
                    eprint!("{second_solution}");
                }
                eprintln!(" | {my_opposites:?}");
                assert_eq!(is_first_solution_ok as usize + is_second_solution_ok as usize, my_opposites.len(), "solutions don't match");
                if is_first_solution_ok {
                    assert!(my_opposites.contains(&first_solution), "first solution not in my_opposites");
                }
                if is_second_solution_ok {
                    assert!(my_opposites.contains(&second_solution), "second solution not in my_opposites");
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
            objectives = objectives.iter().map(|&x| instruction.apply_opposite_nocond(x)).collect();
            //let objectives_iter_end = Instant::now();
            //eprintln!("instruction finished (no condition). ");
            //eprintln!("  total time: {}s", (objectives_iter_end - loop_start).as_secs_f64());
            //eprintln!("   iter time: {}s", (objectives_iter_end - objectives_iter_start).as_secs_f64());
        }

        eprintln!("  res: {objectives:?}");

        //bar.set_message(format!("{}", objectives.len()));
    }
    objectives.len() as i64
}
