use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::str::FromStr;
use itertools::iproduct;
// use itertools::Itertools;
// use std::collections::{HashSet, VecDeque};
use std::collections::VecDeque;



//use std::collections::HashMap;


fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>> 
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}


fn get_file_data(filename:&str) -> String {
    let mut input = String::from("");

    if let Ok(lines) = read_lines(filename) {
        for line in lines {
            match line {
                Ok(rivi) => {
                    input = format!("{}{}\n",input,rivi);
                }
                Err(_) => {
                    panic!("reading failed!");
                }
            }
        }
    }
    input
}

#[allow(dead_code)]
#[derive(Debug,Clone)]
enum Atype {
    Set(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64,i64),
    Oct,
    Remove,
}

fn parse_action(action:&str) -> Atype {
    
    if action.contains("[oct]") {
        return Atype::Oct;
    }
    if action.contains("[bksp]") {
        return Atype::Remove;
    }

    if action.contains("->") {

        let (first, last) = action
            .trim()
            .trim_matches(&['[', ']'][..])
            .split_once("->")
            .unwrap();

        
        let i1:i64  = match FromStr::from_str(first) {
            Ok(num) => num,
            Err(_) => panic!("ei numeroa i1 -> {}",first),
        };

        let i2:i64  = match FromStr::from_str(last) {
            Ok(num) => num,
            Err(_) => panic!("ei numeroa i2 -> {}.. {}",last,action),
        };
        return Atype::Replace(i1,i2);
    }

    if action.contains("/") {
        let num = action.trim_matches(&['[',']','/'][..]);
        
        let i1:i64  = match FromStr::from_str(num) {
            Ok(num) => num,
            Err(_) => panic!("ei numeroa i1 / {}",num),
        };

        return Atype::Divide(i1);
    }
    if action.contains("*") {
        let num = action.trim_matches(&['[',']','*'][..]);
        
        let i1:i64  = match FromStr::from_str(num) {
            Ok(num) => num,
            Err(_) => panic!("ei numeroa i1 * {}",num),
        };

        return Atype::Multiply(i1);
    }

    // all legal actions are now parsed except for set. 
    let num = action.trim_matches(&['[',']'][..]);

    let i1:i64  = match FromStr::from_str(num) {
        Ok(num) => num,
        Err(_) => panic!("ei numeroa i1 set {}",num),
    };

    Atype::Set(i1)
}



#[allow(dead_code)]
fn do_action(current:i64, action:Atype) -> i64{
        
    match action {
        Atype::Set(num) => {
            if current == 0 {
                return num;
            }
            
            let str = format!("{}{}",current,num);

            let i1:i64  = match FromStr::from_str(&str) {
                Ok(num) => num,
                Err(_) => panic!("ei numeroa add"),
            };

            return i1;
        },
        Atype::Multiply(num) => {
            return current * num;
        },
        Atype::Divide(num) => {
            return current / num;

        },
        Atype::Replace(i1,i2) => {
            let str = current.to_string();
            let new = str.replace(&i1.to_string(),&i2.to_string());

            let res:i64  = match FromStr::from_str(&new) {
                Ok(num) => num,
                Err(_) => panic!("ei numeroa rep -> "),
            };

            return res;
        },
        Atype::Oct => {
            let oct = format!("{:o}", current);

            let res:i64  = match FromStr::from_str(&oct) {
                Ok(num) => num,
                Err(_) => panic!("ei numeroa oct"),
            };
            
            return res;
        },
        Atype::Remove => {
            let mut str = current.to_string(); //  format!("{}",current);
            str.pop().unwrap();

            if str.len() == 0 {
                return 0;
            }

            let res:i64  = match FromStr::from_str(&str) {
                Ok(num) => num,
                Err(_) => panic!("ei numeroa remove"),
            };
            
            return res;


        },
    };
    
}


fn find_reachable(actions: &[Atype]) -> [bool; 10_000] {
    let mut visited = [false; 10_000];

    // ringbuffer for numbers we have reached. 
    let mut queue = VecDeque::new();

    visited[0] = true;
    queue.push_back(0);

    while let Some(curr) = queue.pop_front() {
        // press every button once 
        for action in actions {
            let next = do_action(curr, action.clone());
            // if the number we reached is valid and new we will add it to the ringbuffer. Otherwise
            // we give up with that number. 
            if (0..=9999).contains(&next) {
                let idx = next as usize;
                if !visited[idx] {
                    visited[idx] = true;
                    queue.push_back(next);
                }
            }
        }
    }

    visited
}



fn first(filename:&str) {

    let input = get_file_data(filename);

    let parts = input.split_whitespace();

    let mut list:Vec<Atype> = vec![];
    let mut unique:Vec<i64> = vec![];

    for button in parts {
        let a = parse_action(button);
        list.push(a);
    }

    for (a, b, c) in iproduct!(&list, &list, &list) {
        let combo = [a.clone(), b.clone(), c.clone()];
        // print!("{:?}", combo);

        let mut current:i64 = 0;
        for i in combo {
            current =  do_action(current,i);
        }
        //println!(" -> {}",current);
        if !unique.contains(&current) {
            unique.push(current);
        }
    }
    for (a, b) in iproduct!(&list, &list) {
        let combo = [a.clone(), b.clone()];
        //print!("{:?}", combo);

        let mut current:i64 = 0;
        for i in combo {
            current =  do_action(current,i);
        }
        // println!(" -> {}",current);
        if !unique.contains(&current) {
            unique.push(current);
        }
    }

    for i in list {
        //print!("{:?}", i);
        
        let current =  do_action(0,i);
        //println!(" -> {}",current);
        if !unique.contains(&current) {
            unique.push(current);
        }
    }

    let result:i64 = unique.iter().sum();

    println!("Total: {}",result)

    
}


#[allow(dead_code)]
fn second(filename:&str) {
    let input = get_file_data(filename);

    let parts = input.split_whitespace();

    let mut list:Vec<Atype> = vec![];

    for button in parts {
        let a = parse_action(button);
        list.push(a);
    }


    let mut result:i64 = 0;
    let reachable = find_reachable(&list);
    for i in 0..=9999 {
        if reachable[i] == true {
            result+=i as i64;
        }
    }

    println!("Total: {}",result)
}

fn main() {
    first("test.txt");
    first("input.txt");
    second("test.txt");
    second("input.txt");
}
