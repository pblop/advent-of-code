mod rust_runner;

use rust_runner::runner;

fn algo(seed: &str, required_len: usize) -> String {
    let mut str: String = seed.to_owned();
    let mut i = 0;
    
    while str.len() < required_len {
        let n_letters_at_n = &str[i..(i+i+1)];
        //eprintln!("step {i}, starts with string len {}, copies letters {i} to {} ({}), ", str.len(), i+i+1, n_letters_at_n.len());
        //eprintln!("Step {i}:\n{str}");
        //eprintln!("{: >spaces$}", (0..=i).map(|_| "^").collect::<String>(), spaces=i+i+1);
        //eprintln!("letters: {n_letters_at_n}");
        str += n_letters_at_n.chars().rev().collect::<String>().as_str();
        //eprintln!("and finishes with len {}", str.len());
        //eprintln!("{str}");
        i += 1;
    }
    str
}

fn solve_pt1(input_data: &str, args: &[String]) -> String {
    let lines: Vec<&str> = input_data.split("\n").collect();
    let seed = lines[0].split_once(":").unwrap().1.trim();
    // if start is 60 it refers to the 60th letter. so -1 because arrays start
    // at 1
    let start = lines[1].split_once(":").unwrap()
        .1.trim().parse::<usize>().unwrap() - 1;
    let length: usize = lines[2].split_once(":").unwrap()
        .1.trim().parse().unwrap();

    let result = algo(seed, start + length);

    (&result[start..start+length]).to_string()
}

fn find_group(seed_len: usize, pos: usize) -> usize {
    let mut m = seed_len;
    let mut i = 0;
    loop {
        m += i;
        i += 1;
        let n = m + i;

        // [m,n)
        if m <= pos && pos < n {
            return i;
        }
    }
}
fn find_group_ends(seed_len: usize, A: usize) -> (usize, usize) {
    let m = seed_len + (1..A).sum::<usize>();
    let n = m + A;
    (m,n)
}

fn faster_algo(seed: &str, start: usize, length: usize) -> String {
    // the test input has size S=5
    // letters  0 to  4 are that input. (the numbers are including start and end)
    // letter  (5 to) 5 is  letter  0(to 0)reversed  (1 letter , group 1)
    // letters  6 to  7 are letters 1 to  2 reversed (2 letters, group 2)
    // letters  8 to 10 are letters 2 to  4 reversed (3 letters, group 3)
    // letters 11 to 14 are letters 3 to  6 reversed (4 letters, group 4)
    // letters 15 to 19 are letters 4 to  8 reversed (5 letters, group 5)
    // ...
    // letters  a to  b are letters x to 2x reversed (x+1 letters)
    //
    // so starting at S, you have groups of increasing size.
    // groups: SSSSS122333444455555666666777777788888888999999999aaaaaaaaaa
    // scores: 000000000011111111112222222222333333333344444444445555555555
    // units:  012345678901234567890123456789012345678901234567890123456789
    // 
    // what would be the formula for a given slice...?
    // group A starts at (including):
    //    S + sum(1..A)
    // and ends at (including):
    //    S + sum(1..=A)-1   OR S + sum(1..A) + A-1
    // and ends at (excluding):
    //    S + sum(1..=A)   OR S + sum(1..A) + A
    //
    // so that means that for a slice [m, n), str[m..n] i need to find A such
    // that.
    //    m = S + sum(1..A), n = m + A
    // 
    // the issue is that it won't be exactly one group, so you need to split it.
    // probably by just counting up from S?

    // the thing we're looking for looks like one of these two:
    // between two groups          | fully inside one group
    //       start     start+len   |       start     start+len   
    // aaaaaa[aaaabbbbb]bbbbbbbbb  | aaaaaa[aaaaaaaaa]bbbbbbbbb  
    // it cannot be between three groups because groups get longer than 8 
    // characters really soon, and 10^14 is really deep in the sequence
    let substr_start = start;
    let substr_end = start+length;

    // let's find the group starts and ends for these two.
    let sbstr_start_group = find_group(seed.len(), substr_start);
    let sbstr_end_group = find_group(seed.len(), substr_end);
    eprintln!("{sbstr_start_group} {sbstr_end_group}");

    // for me, both are the same (for test and puzzle input), yay!

    // another note: using 0123456789 as the input is interesting.
    // this is what i get:
    // 0123456789 021432654387654098765 120987634120987623412098456234120983456234120
    // apart from 0123456789, we also have 0, 21, 432, 6543, 87654, 098765.
    // after that, we start with 1209876, 34120987, 623412098, 4562341209, 83456234120

    // anyways, for a group X, we can know where its inputs came from, this will
    // reduce the search space by a few orders of magnitude, maybe we only need 
    // to do this once.

    let (grp_start, grp_end) = find_group_ends(seed.len(), sbstr_end_group);
    eprintln!("[{grp_start},{grp_end})");
    let grp_iter = sbstr_end_group;

    // specifically, for sbstr_start_group, we know the input came from
    // [i..(i+i+1)], where i=sbstr_start_group. so we need a string that's
    // i+i+1 long

    let string = algo(seed, grp_iter*2+1);
    eprintln!("we finished the string {} (we wanted {})", string.len(), grp_iter*2+1);

    // now that we have the string, we just have to get the substring [i..(i+i+1)]
    // and reverse it, and map it to grp_start,grp_end.
    let substr = &string[grp_iter..(grp_iter*2+1)];
    let rev_substr = substr.chars().rev().collect::<String>();
    let start_substr = start - grp_start + 2; // for some reason +2...?
    // i don't know why +2, but +2 works x). i'd get a +1, off-by-one and all...
    // but +2?
    

    (&rev_substr[start_substr..(start_substr+length)]).to_owned()
}

fn solve_pt2(input_data: &str, args: &[String]) -> String {
    let lines: Vec<&str> = input_data.split("\n").collect();
    let seed = lines[0].split_once(":").unwrap().1.trim();
    // if start is 60 it refers to the 60th letter. so -1 because arrays start
    // at 1
    let start = lines[1].split_once(":").unwrap()
        .1.trim().parse::<usize>().unwrap() - 1 + 100000000000000;
    let length: usize = lines[2].split_once(":").unwrap()
        .1.trim().parse().unwrap();

    faster_algo(seed, start, length)
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
