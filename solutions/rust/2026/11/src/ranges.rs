use std::ops::Range;

use crate::{Comparison, Condition, Instruction};

#[derive(Debug, Clone)]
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
    fn last(&self) -> i64 {
        self.end-1
    }
    fn first(&self) -> i64 {
        self.start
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

impl Comparison {
    // This function needs to check a few things:
    // It needs to say whether the range is:
    // - completely contained within the solution.
    // - completely outside of the solution.
    // - partially contained within the solution.
    // If it's the last case, it also needs to return the split ranges that are contained and not
    // contained.
    // To do this, we'll return two groups of ranges: the ones that are contained and the ones that
    // are not.
    fn cmp_range(&self, range: &MRange, num: i64) -> (Vec<MRange>, Vec<MRange>) {
        let native = range.as_native();
        // Whether we need to split the range or not.
        // This is mostly the same as whether num is contained within the range
        // for the < and > comparisons, but not for the <= and >= comparisons.
        // In the case of >= and <= there are some cases where the number can
        // be contained within the range, but the range is not split.
        // e.g. [0,1) >= 0. 0 is in [0,1), but the range is not split because all numbers in the
        // range are >= 0.
        // e.g. [0,2) <= 1. 1 is in [0,2), but the range is not split because all numbers in the
        // range are <= 1.
        let first_matches = self.cmp(range.first(), num);
        let last_matches = self.cmp(range.last(), num);
        let split = first_matches != last_matches;

        if split {
            // comparisons go in pairs. let's do it with an example [1, 10).
            //  > and <=: r > 5 or r <= 5
            //  [1, 6) <= 5 and [6, 10) > 5
            //
            //  < and >=: r < 5 or r >= 5
            //  [1, 5) < 5 and [5, 10) >= 5
            // the only thing that changes is which of the groups goes in which of the sides of
            // the output tuple. the two groups that we make are always the same for the pairs of
            // comparisons.
            let groups = match self {
                // first > and <=
                Comparison::GT | Comparison::LTEQ => {
                    (MRange::from_bounds(range.start, num+1),
                     MRange::from_bounds(num+1, range.end))
                }
                // then < and >=
                Comparison::LT | Comparison::GTEQ => {
                    (MRange::from_bounds(range.start, num),
                     MRange::from_bounds(num, range.end))
                }
            };

            // ok now we just need to choose which of the two groups goes in which side of the
            // output tuple.
            match self {
                // the left column is the one that matches for these two, and the
                // right column doesn't match.
                Comparison::LT | Comparison::LTEQ => (vec![groups.0], vec![groups.1]),
                // the right column is the one that matches for these two, and the
                // left column doesn't match.
                Comparison::GT | Comparison::GTEQ => (vec![groups.1], vec![groups.0]),
            }
        } else {
            if first_matches {
                // all numbers match the comparison
                (vec![range.clone()], vec![])
            } else {
                // no numbers match the comparison
                (vec![], vec![range.clone()])
            }
        }
    }
}

impl Condition {
    fn check_range(&self, range: &MRange) -> (Vec<MRange>, Vec<MRange>) {
        self.cmp.cmp_range(range, self.num)
    }
    fn check_opposite_range(&self, range: &MRange) -> (Vec<MRange>, Vec<MRange>) {
        self.cmp.opposite().cmp_range(range, self.num)
    }
    fn check_opposite_strict_range(&self, range: &MRange) -> (Vec<MRange>, Vec<MRange>) {
        self.cmp.opposite_strict().cmp_range(range, self.num)
    }
}

impl Instruction {
    fn apply_opposite_nocond_range(&self, range: &MRange) -> MRange {
        let first = range.first();
        let last = range.last();

        let first_applied = self.apply_opposite_nocond(first);
        let last_applied = self.apply_opposite_nocond(last);

        // they might switch places if the accumulator is negative, so we need to check which one
        // is smaller.
        let start = first_applied.min(last_applied);
        let end = first_applied.max(last_applied)+1;
        MRange::from_bounds(start, end)
    }
    fn apply_opposite_range(&self, range: &MRange) -> Vec<MRange> {
        // Ignoring that i do not exactly know why the 'apply_oppostite' function works (but it does),
        // I will try to implement the same logic here but for ranges.
        //
        // Ranges are a bit more complicated than single numbers. We need to contemplate three options
        // for each of the two possible solutions that we have:
        //   1. The range is completely contained within the solution.
        //   2. The range is completely outside of the solution.
        //   3. The range is partially contained within the solution.
        // For the (1) case, we can apply the same logic as we do for single numbers to both ends
        // of the range.
        // For the (2) case, we do as we do for single numbers: nothing.
        // The (3) case is the most interesting one. We need to split the range in two parts:
        //   - the part that is contained, that we will operate like (1).
        //   - the part that is not, that we will operate like (2).
        // Sounds easy enough. Let's rock.
        let mut possibilities = Vec::new();

        if let Some(ref condition) = self.condition {
            let (contained, _) = condition.check_opposite_range(&range);
            // eprintln!("    has_condition: {}", self.condition.is_some());
            // eprintln!("    (1) {y} => {y}");

            // this is equivalent to:
            // possibilities.push(y);
            possibilities.extend(contained);
        }

        // if self.condition is 'x < b', cond_applied_num is 'x < f(b)'
        let cond_applied_num = self.condition.as_ref().map(|c| {
            let limit = c.num;
            let new_limit = self.apply_nocond(limit);
            //eprintln!("    limits for main: {c} -> {new_limit}");
            c.with_num(new_limit)
        });

        if let Some(ref condition_applied) = cond_applied_num {
            let (contained, _) = if self.negative == 1 {
                // acc is positive
                condition_applied.check_range(&range)
            } else {
                condition_applied.check_opposite_strict_range(&range)
            };
            //eprintln!("    (2) {y} => {}", self.apply_opposite_nocond(y));

            // this is equivalent to:
            // possibilities.push(self.apply_opposite_nocond(y));
            let contained_applied = contained.into_iter().map(|r| self.apply_opposite_nocond_range(&r));
            possibilities.extend(contained_applied);
        } else {
            possibilities.push(self.apply_opposite_nocond_range(range));
        } 
                
        possibilities
    }
}

/// https://www.geeksforgeeks.org/dsa/merging-intervals/
/// [Expected Approach] Checking Last Merged Interval – O(n*log(n)) Time and O(n) Space
fn merge_ranges(ranges: &mut Vec<MRange>) -> Vec<MRange> {

    // Sort the intervals based on their starting points so that overlapping intervals appear consecutively.
    ranges.sort_unstable_by_key(|r| r.start);

    let mut res: Vec<MRange> = Vec::new();
    // Iterate through the sorted intervals while maintaining the last merged interval.
    for i in 0..ranges.len() {
        let curr = &ranges[i];
        //  tentative
        let tent_last = res.last_mut();
        // If the current interval overlaps with the last merged interval, merge them by updating the ending point.
        // Otherwise, append the last merged interval to the result and start a new merged interval with the current interval.

        // NOTE: not sure if this must be <= last.end or <= last.last(). that's an off-by-one error
        if let Some(last) = tent_last && curr.start <= last.end {
            last.end = last.end.max(curr.end);
        } else {
            res.push(curr.clone());
        }
    }

    res
}

pub fn bfs_ranges(instructions: &Vec<Instruction>) -> i64 {
    let mut objectives: Vec<MRange> = Vec::new(); // Vec::with_capacity(50_000_000);
    //let mut new_objectives: Vec<i64> = Vec::new(); // Vec::with_capacity(50_000_000);
    let mut new_objectives: Vec<MRange> = Vec::new(); // Vec::with_capacity(50_000_000);
    objectives.push(MRange::one(2026));

    let mut i = 0;
    for instruction in instructions.iter().rev() {
        i += 1;
        eprintln!("{i} => {}", objectives.len());
        //eprintln!("{objectives:?}");
        //eprintln!("need to apply {instruction}");

        if let Some(_) = instruction.condition {
            for range in objectives.iter()/*.progress_with_style(style2)*/ {
                //eprintln!("  applying to range: {range:?}");
                // we need to check whether the objective could've come from this or not.
                //let mut solutions: Vec<i64> = Vec::new();
                //for y in range.as_native() {
                //    let my_opposites = instruction.apply_opposite(y);
                //    solutions.extend(my_opposites.iter());
                //    new_objectives.extend(my_opposites.into_iter());
                //}
                //solutions.sort_unstable();
                //solutions.dedup();
                //eprintln!("    => {solutions:?}");

                let mut my_opposites = instruction.apply_opposite_range(&range);
                //eprintln!("    => {my_opposites:?}");
                let merged = merge_ranges(&mut my_opposites);
                //eprintln!(" (mer) {merged:?}");
                new_objectives.extend(merged);
            }
            objectives = new_objectives.clone();
            new_objectives.clear();
        } else {
            //new_objectives = objectives.iter().flat_map(|range| range.as_native().map(|y| instruction.apply_opposite_nocond(y))).collect();
            objectives = objectives.iter().map(|range| instruction.apply_opposite_nocond_range(range)).collect();
        }
        //new_objectives.sort_unstable();
        //new_objectives.dedup();
        //objectives = new_objectives.iter().fold(Vec::new(), |mut acc, &num| {
        //    if acc.len() == 0 {
        //        // we need to add the first range.
        //        acc.push(MRange::one(num));
        //    } else {
        //        //eprint!("trying to extend {:?} with {}", acc.last().unwrap(), num);
        //        // now we just need to see if the last range is beside us.
        //        // if that's the case, we extend it.
        //        // otherwise, we make a new one.
        //        if !acc.last_mut().unwrap().extend(num) {
        //            //eprintln!("didn't do it");
        //            // thsi is the otherwise
        //            acc.push(MRange::one(num));
        //        } else {
        //            //eprintln!("did it");
        //        }
        //    }
        //    acc
        //});

    }
    //eprintln!("{objectives:?}");
    objectives.into_iter().fold(0, |acc, range| acc + range.len()) as i64
}
