use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::str::FromStr;
use std::collections::HashMap;
use std::cmp::Reverse;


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



fn first(filename:&str) {
    let input = get_file_data(filename);

    let mut map = HashMap::new();


    for (_,rivi) in input.lines().enumerate() {

        let num:i64  = match FromStr::from_str(rivi) {
            Ok(num) => num,
            Err(_) => panic!("jotain kusi"),
        };

        match map.get(&num) {
            Some(count) => { map.insert(num, count + 1); }
            None => { map.insert(num, 1); }
        }


    }

    let mut v: Vec<_> = map.into_iter().collect();

    v.sort_by_key(|&(_,count)| Reverse(count));
    let top_keys: Vec<_> = v.into_iter().take(3).map(|(k, _)| k).collect();

    println!("{:?}",top_keys);
    let total:i64 = top_keys.iter().product();

    println!("Answer: {}",total);
}

fn second(filename:&str) {

    let input = get_file_data(filename);

    let mut map = HashMap::new();


    for (_,rivi) in input.lines().enumerate() {

        let num:i64  = match FromStr::from_str(rivi) {
            Ok(num) => num,
            Err(_) => panic!("jotain kusi"),
        };

        match map.get(&num) {
            Some(count) => { map.insert(num, count + 1); }
            None => { map.insert(num, 1); }
        }


    }

    let mut v: Vec<_> = map.into_iter().collect();

    v.sort_by_key(|&(_,count)| count);

    let top_keys: Vec<_> = v.into_iter().take(3).map(|(k, _)| k).collect();

    println!("{:?}",top_keys);
    let total:i64 = top_keys.iter().product();

    println!("Answer: {}",total);
}

fn main() {
    
    first("test.txt");
    first("input.txt");
    second("test.txt");
    second("input.txt");
}
