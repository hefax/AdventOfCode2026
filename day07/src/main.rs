use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
//use std::str::FromStr;
// use itertools::iproduct;
// use itertools::Itertools;
// use std::collections::{HashSet, VecDeque};
//use std::collections::VecDeque;

use std::collections::HashMap;
use regex::Regex;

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

#[derive(Debug,Clone)]
struct Coord {
    x:i32,
    y:i32,
}

#[derive(Debug,Clone)]
enum Data {
    Exact(Coord),
    Relative(String,i32,i32),
    Between(String,String),
}

fn parse_row(row:&str) -> (String,Data) {

    if row.contains("at") {
        let re = Regex::new(r"^(?P<name>.+?)\s+is at\s+(?P<x>-?\d+),(?P<y>-?\d+)$").unwrap();

        if let Some(caps) = re.captures(row) {
            let name = &caps["name"];
            let x: i32 = caps["x"].parse().unwrap();
            let y: i32 = caps["y"].parse().unwrap();

            let location = Coord {
                x:x,
                y:y,
            };

            return (name.to_string(),Data::Exact( location ));
        }

    }

    if row.contains("from") {
        let re = Regex::new(
            r"^(?P<name>.+?)\s+is\s+(?P<dx>[+-]?\d+),(?P<dy>[+-]?\d+)\s+from\s+(?P<source>.+?)$"
        ).unwrap();

        if let Some(caps) = re.captures(row) {
            let name = &caps["name"];
            let source = &caps["source"];
            let dx: i32 = caps["dx"].parse().unwrap();
            let dy: i32 = caps["dy"].parse().unwrap();

            return (name.to_string(),Data::Relative(source.to_string(),dx,dy));
        }


    }

    if row.contains("between") {
        let re = Regex::new(
            r"^(?P<name>.+?)\s+is between\s+(?P<first>.+?)\s+and\s+(?P<second>.+?)$"
        ).unwrap();

        if let Some(caps) = re.captures(row) {
            let name = &caps["name"];
            let first = &caps["first"];
            let second = &caps["second"];

            return (name.to_string(),Data::Between(first.to_string(),second.to_string()));
        }
    }
    
    panic!("parse error");
}

fn find(name:&str,map:&HashMap<String,Data>) -> Option<Coord> {
    
    match map.get(name)? {
        Data::Exact(coord) => Some(coord.clone()),

        Data::Relative(to,dx,dy) => {
            let rel = find(to,map)?;

            Some( Coord {
                x: rel.x +dx,
                y: rel.y +dy,
            })
        },
        Data::Between(first,second) => {
            let f = find(first,map)?;
            let s = find(&second,&map)?;

            Some(Coord {
                x: ((f.x + s.x) / 2),
                y: ((f.y + s.y) / 2),
            })
        }
    }
}




fn first(filename:&str) {

    let input = get_file_data(filename);

    let mut map: HashMap<String,Data> = HashMap::new();

    for (_,rivi) in input.lines().enumerate() {

        let (name,data) = parse_row(rivi);
        
        map.insert(name,data);

    }
    
    // println!("{:?}",map);


    let place = match find("SHOVEL",&map) {
        Some(data) => data,
        None => panic!("Did not find"),
    };

    println!("final: {:?}",place);



}


#[allow(dead_code)]
fn second(filename:&str) {
    let input = get_file_data(filename);

    let mut map: HashMap<String,Data> = HashMap::new();

    for (_,rivi) in input.lines().enumerate() {

        let (name,data) = parse_row(rivi);
        
        map.insert(name,data);

    }

    let mut list:Vec<(i32,i32)> = vec![];
    let keys: Vec<String> = map.keys().cloned().collect();

    for key in keys {
        match find(&key, &map) {
            Some(coord) => {
                println!("{key}: {coord:?}");
                list.push((coord.x,coord.y));
            },
            None => {
                println!("{key}: Not found");
            },
        }; 
    }

    /*
    let place = match find("X",&map) {
        Some(data) => data,
        None => panic!("Did not find"),
    };*/

     println!("final: {:?}",list);

    

}

fn main() {
 //    first("test.txt");
   first("input.txt");
   second("input.txt");
   // second("input.txt");
}
