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
use plotters::prelude::*;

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
    
    // how about multiple rules? Should I split? I propably should. 
    //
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
    // Ok. Lets see x -> y + 1 +2 
    //              y -> x - 1 -2 
    //  And between:
    //  b between a and c
    //     a -> b -> c 
    //   a -> b == b -> c
    //   I just need to rewrite all rules so that they make sense. 
    //   
    //
    //   1. Resolve as many as possible to static rules.
    //   2. Modify all rules where x -> y + offset 
    //      to y -> x + offset 
    //   3. Resolve rules again.
    //   4. Add variations to between rules as well.
    //
    //

    let mut list:Vec<(i32,i32)> = vec![];
    let keys: Vec<String> = map.keys().cloned().collect();

    for key in keys {
        match find(&key, &map) {
            Some(coord) => {
                println!("{key}: {coord:?}");
                list.push((coord.x,coord.y));
            },
            None => _,

        }; 
    }





    /*
    let place = match find("X",&map) {
        Some(data) => data,
        None => panic!("Did not find"),
    };*/

     println!("final: {:?}",list);

     // Not it. 
     // plot_coordinates(&list,"test.png");

}

fn find_all_nodes(map:&HashMap<String,Data>) -> Vec<String> {
    // one we have 
    // x is at // fine. 
    // y relative to z // we need to verify if z is there. 
    //
    //
}

pub fn plot_coordinates(
    coords: &[(i32, i32)],
    filename: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if coords.is_empty() {
        return Err("Cannot plot an empty list of coordinates".into());
    }

    // 1. Dynamically calculate the min and max bounds with a 5% padding
    let min_x = coords.iter().map(|p| p.0).min().unwrap();
    let max_x = coords.iter().map(|p| p.0).max().unwrap();
    let min_y = coords.iter().map(|p| p.1).min().unwrap();
    let max_y = coords.iter().map(|p| p.1).max().unwrap();

    let pad_x = ((max_x - min_x) as f64 * 0.05).max(10.0) as i32;
    let pad_y = ((max_y - min_y) as f64 * 0.05).max(10.0) as i32;

    let x_range = (min_x - pad_x)..(max_x + pad_x);
    let y_range = (min_y - pad_y)..(max_y + pad_y);

    // 2. Set up the canvas
    let root = BitMapBackend::new(filename, (1000, 1000)).into_drawing_area();
    root.fill(&WHITE)?;

    // 3. Build the chart with extra label space for 5-digit numbers
    let mut chart = ChartBuilder::on(&root)
        .caption("Coordinates Plot", ("sans-serif", 30))
        .margin(20)
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(x_range, y_range)?;

    chart.configure_mesh().draw()?;

    // 4. Draw each coordinate as a small filled circle
    chart.draw_series(
        coords
            .iter()
            .map(|&(x, y)| Circle::new((x, y), 3, BLUE.filled())),
    )?;

    root.present()?;
    Ok(())
}
fn main() {
 //    first("test.txt");
   first("input.txt");
   second("input.txt");
   // second("input.txt");
}
