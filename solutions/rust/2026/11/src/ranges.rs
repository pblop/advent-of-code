use std::ops::Range;

use crate::Instruction;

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


pub fn bfs_ranges(instructions: &Vec<Instruction>) -> i64 {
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
                    let first_solution = instruction.apply_opposite_nocond(y);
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
                    let first_solution = instruction.apply_opposite_nocond(y);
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
            new_objectives = objectives.iter().flat_map(|range| range.as_native().map(|y| instruction.apply_opposite_nocond(y))).collect();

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
