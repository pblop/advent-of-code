mod rust_runner;

use std::collections::HashSet;

use rust_runner::runner;

type Num = u32;

#[derive(Debug)]
enum Button {
    Append(Num),
    Multiply(Num),
    Divide(Num),
    Replace(Num, Num),
    Octal,
    Backspace
}

fn operate(cur: Num, operation: &Button) -> Num {
    match operation {
        Button::Append(n) =>   cur * 10 + n,
        Button::Multiply(n) => cur * n,
        Button::Divide(n) =>   cur / n,
        Button::Replace(old, new) => 
            cur.to_string()
                .replace(old.to_string().as_str(), new.to_string().as_str())
                .parse::<u32>().unwrap(),
        Button::Octal => format!("{cur:o}").parse::<u32>().unwrap(),
        Button::Backspace => cur / 10,
    }
}

fn recusrse_tree(buttons: &Vec<Button>, depth: usize, current_num: Num, reached: &mut HashSet<Num>, max_depth: usize) {
    if depth == 0 {
        return;
    }

    for btn in buttons {
        let new_num = operate(current_num, btn);
        //eprintln!("{: >tabsize$} {btn:?} => {new_num}", "", tabsize = (max_depth-depth)*2);
        reached.insert(new_num);
        recusrse_tree(buttons, depth - 1, new_num, reached, max_depth);
    }
}

fn parse_btns(input_data: &str) -> Vec<Button> {
    let mut buttons: Vec<Button> = Vec::new();
    
    for btntext in input_data.split(" ") {
        let btninner = &btntext[1..btntext.len()-1];
        let btninnerv: Vec<char> = btninner.chars().collect();
        
        let btn = match btninnerv[0] {
            '*' | '/' => {
                let btnnum = (&btninner[1..].parse::<Num>()).clone().unwrap();
                if btninnerv[0] == '*' {
                    Button::Multiply(btnnum)
                } else {
                    Button::Divide(btnnum)
                }
            }
            'o' => { // can only be oct
                Button::Octal
            }
            'b' => { // can only be bksp 
                Button::Backspace
            }
            _ => {
                // only append and "->" remaining
                match btninner.parse::<Num>() {
                    Ok(btnnum) => {
                        Button::Append(btnnum)
                    },
                    Err(_) => {
                        // this is only "->"
                        let strsplit: Vec<&str> = btninner.split("->").collect();
                        let lhs = strsplit[0].parse::<Num>().unwrap();
                        let rhs = strsplit[1].parse::<Num>().unwrap();
                        Button::Replace(lhs, rhs) 
                    }
                }
            }
        };
        buttons.push(btn);
    }

    buttons
}

fn solve_pt1(input_data: &str, args: &[String]) -> i64 {
    let buttons = parse_btns(input_data);
    
    eprintln!("buttons: {buttons:?}");
    let mut reached: HashSet<Num> = HashSet::new();
    recusrse_tree(&buttons, 3, 0, &mut reached, 3);
    eprintln!("{reached:?}");
    // i just sort them for debugging, this is not needed
    let mut sorted: Vec<Num> = reached.iter().map(|x| *x).collect();
    sorted.sort();
    eprintln!("{sorted:?}");
    sorted.iter().sum::<Num>() as i64
}

fn recusrse_tree2(buttons: &Vec<Button>, current_num: Num, reached: &mut HashSet<Num>) {
    for btn in buttons {
        let new_num = operate(current_num, btn);

        // for this recursive function, the base case check is here.
        // if the resulting number is over 4 digits, we cut this branch.
        // (ilog10 doesn't allow 0, because it's "not positive")
        if new_num == 0 || new_num.ilog10() >= 4 {
            continue;
        }

        // we can also cut branches where we've already been. if we've reached
        // a number already, this branch will be the same as that one.
        if reached.contains(&new_num) {
            continue;
        }

        //eprintln!("{: >tabsize$} {btn:?} => {new_num}", "", tabsize = (max_depth-depth)*2);
        reached.insert(new_num);
        recusrse_tree2(buttons, new_num, reached);
    }
}

fn solve_pt2(input_data: &str, args: &[String]) -> i64 {
    let buttons = parse_btns(input_data);
    
    eprintln!("buttons: {buttons:?}");
    let mut reached: HashSet<Num> = HashSet::new();
    recusrse_tree2(&buttons, 3, &mut reached);
    eprintln!("{reached:?}");
    let mut sorted: Vec<Num> = reached.iter().map(|x| *x).collect();
    sorted.sort();
    eprintln!("{sorted:?}");
    sorted.iter().sum::<Num>() as i64
}

fn main() {
    runner(solve_pt1, solve_pt2);
}
