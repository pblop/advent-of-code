mod rust_runner;

use std::collections::HashMap;

use rust_runner::runner;

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let order = "roygbv";

    let mut pos: i64 = 0;
    for c in input_data.chars() {
        let dest = order.find(c).expect("pattern contains invalid char") as i64;
        
        let pos_wrap = pos % (order.len() as i64);
        let mut jump = dest - pos_wrap;
        // if we're moving zero relatively, we must be moving 6 forward.
        // in the same fashion, if we move less than zero, that means that from
        // the current to the next point there's 6 - jump distance
        if jump <= 0 {
            jump += 6;
        }

        let new_pos = pos + jump;
        eprintln!("{c} ({dest}). current {pos} ({pos_wrap}), moves {jump}, new_pos {new_pos}");
        pos = new_pos;
    }

    pos
}

fn wanted_char(frequencies: &mut HashMap<char, usize>, cur_char: char, cur_i: i64, order_list: &Vec<char>) -> char {
    //let mut order: Vec<i64> = (0..order_list.len()).rev().map(|x| (x as i64 - cur_i).rem_euclid(6)).collect();
    //order.rotate_right(1);
    let mut order: Vec<usize> = (0..order_list.len()).rev().collect();
    order.rotate_right(1);
    // WHY DOES THIS WORK?!?!?!?
    // I THOUGHT IT WOULD BE NEEDED FOR THE ORDER TO BE DEPENDENT ON THE 
    // NUMBER. SOMETHING LIKE
    // 0 -> 0 5 4 3 2 1
    // 1 -> 1 0 5 4 3 2 
    // BUT I GUESS NOT.
    // Ah, maybe it's because when you're done with zeroes, you can go to ones
    // and then twos? Ah, is this just an ordered list? because we start at 0.
    eprintln!("=> {cur_char} ({cur_i}). {order:?}");

    for i in order {
        let c = order_list[i as usize];
        let current_entry = *frequencies.get(&c).unwrap_or(&0);
        eprintln!(" for {i} ({c}), {current_entry}");
        if current_entry > 0 {
            frequencies.entry(c).and_modify(|e| *e -= 1);
            eprintln!(" chosen {c}");
            return c;
        }
    }
    
    'd'
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    // here order is more of a "waypoint order"
    let order = "roygbv";
    let order_list: Vec<char> = order.chars().collect();

    // THIS IS A CLEANER PART 2
    // here order is more of an order in which to access the nums
    let mut order_nums: Vec<usize> = (0..order_list.len()).rev().collect();
    order_nums.rotate_right(1);

    let mut input_list: Vec<char> = input_data.chars().collect();
    input_list.sort_by(|a,b| {
        let a_i = order.find(*a).unwrap();
        let b_i = order.find(*b).unwrap();

        let a_order = order_nums.iter().position(|x| *x == a_i).unwrap();
        let b_order = order_nums.iter().position(|x| *x == b_i).unwrap();
        a_order.cmp(&b_order)
        // \/ this is a bit wrong. i thought find for vecs worked like for
        // strings. it turns out it doesn't.
        //order_nums.iter()
        //    .find(order.find(*a).unwrap())
        //    .unwrap()
        //    .cmp(&order_nums.iter()
        //        .find(order.find(*b).unwrap())
        //        .unwrap()
        //    )
        //
    }

    );
    eprintln!("{input_list:?}");

    let new_input_data = input_list.into_iter().collect::<String>();
    return solve_pt1(new_input_data.as_str(), args);
    // THIS IS THE END OF THE CLEANER PART 2

    let mut remaining_chars = input_data.len();
    let mut frequencies: HashMap<char, usize> = HashMap::new();
    for c in input_data.chars() {
        *frequencies.entry(c).or_default() += 1;
    }
    eprintln!("{frequencies:?}");

    let mut pos: i64 = 0;
    for i in 0..remaining_chars {
        let pos_wrap = pos % (order.len() as i64);
        let cur_char = order_list[pos_wrap as usize];

        // the best position would be the one for the char we're currently in.
        // after that, the char before it, and before it, and before it.
        let c = wanted_char(&mut frequencies, cur_char, pos_wrap, &order_list);

        let dest = order.find(c).expect("pattern contains invalid char") as i64;
        
        let mut jump = dest - pos_wrap;
        // if we're moving zero relatively, we must be moving 6 forward.
        // in the same fashion, if we move less than zero, that means that from
        // the current to the next point there's 6 - jump distance
        if jump <= 0 {
            jump += 6;
        }

        let new_pos = pos + jump;
        //eprintln!("{c} ({dest}). current {pos} ({pos_wrap}), moves {jump}, new_pos {new_pos}");
        pos = new_pos;
    }

    pos
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
