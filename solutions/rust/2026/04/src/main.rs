mod rust_runner;

use rust_runner::runner;

fn check_instr(input: &str, cnt: usize) -> bool {
    let COLOURS = "roygbv".chars().collect::<Vec<char>>();

    let chars: Vec<char> = input.chars().collect();
    // what each repeat should be. if the modulo (cnt) is 3 then this has 3 
    // elements, one for each of the accepted values of input for indexes mod 3.
    // e.g. (cnt=3) abcabcabc -> each = [a,b,c];
    // e.g. (cnt=4) abcdabcdabcd -> each = [a,b,c,d];
    let mut each: Vec<char> = (0..cnt).map(|_| '?').collect();

    // check if ok, fill the each vec.
    for i in 0..cnt {
        let mut j = 0;
        while i + cnt*j < input.len() {
            let elemi = i + cnt*j;
            //eprintln!(" checking {elemi}");
            if each[i] == '?' {
                //eprintln!(" each[{i}] == '?', so now each[{i}] = chars[{elemi}] = {}", chars[elemi]);
                each[i] = chars[elemi];
            }
            if chars[elemi] != '?' && each[i] != chars[elemi] {
                //eprintln!(" each[{i}]={} != chars[{elemi}]={}", each[i], chars[elemi]);
                return false;
            }
            j += 1;
        }
    }

    return true;
}

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let mut sum = 0;
    for line in input_data.split("\n") {
        //eprintln!("{line} =>");
        let mut min_instructions = line.len();
        for modd in 1..line.len() {
            let isvalid = check_instr(line, modd);
            //eprintln!("mod={modd} => {isvalid}");
            if isvalid {
                //eprintln!("mod={modd} => {isvalid}");
                min_instructions = modd;
                break;
            }
        }
        sum += min_instructions;
        //eprintln!("{line} => {min_instructions:?}");
    }
    sum as i64
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    let mut sum = 0;
    let line = input_data.split("\n").collect::<Vec<&str>>().join("");
    //eprintln!("{line} =>");
    let mut min_instructions = line.len();
    for modd in 1..line.len() {
        let isvalid = check_instr(line.as_str(), modd);
        //eprintln!("mod={modd} => {isvalid}");
        if isvalid {
            //eprintln!("mod={modd} => {isvalid}");
            min_instructions = modd;
            break;
        }
    }
    sum += min_instructions;
    //eprintln!("{line} => {min_instructions:?}");
    sum as i64
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
