use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
//use std::str::FromStr;
// use itertools::iproduct;
// use itertools::Itertools;
// use std::collections::{HashSet, VecDeque};
//use std::collections::VecDeque;

use std::collections::HashMap;
use std::collections::HashSet;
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

#[derive(Debug,Clone,Copy)]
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


fn find(name: &str, map: &HashMap<String, Vec<Data>>) -> Option<Coord> {
    let mut visited = HashSet::new();
    find_inner(name, map, &mut visited)
}

fn find_inner(
    name: &str,
    map: &HashMap<String, Vec<Data>>,
    visited: &mut HashSet<String>,
) -> Option<Coord> {
    // 1. Cycle check: if `name` is already in the current recursion stack, abort this path
    if !visited.insert(name.to_string()) {
        return None;
    }

    // 2. Try each Data rule for `name` until one resolves
    let result = map.get(name)?.iter().find_map(|data| match data {
        Data::Exact(coord) => Some(coord.clone()),

        Data::Relative(to, dx, dy) => {
            let rel = find_inner(to, map, visited)?;
            Some(Coord {
                x: rel.x + dx,
                y: rel.y + dy,
            })
        }

        Data::Between(first, second) => {
            let f = find_inner(first, map, visited)?;
            let s = find_inner(second, map, visited)?;
            Some(Coord {
                x: (f.x + s.x) / 2,
                y: (f.y + s.y) / 2,
            })
        }
    });

    // 3. Backtrack: remove `name` from the active path so other branches can still use it
    visited.remove(name);

    result
}

// solves all exsiting keys. Not the "hidden ones though."
#[allow(dead_code)]
fn solve_all(map: &HashMap<String, Vec<Data>>) -> HashMap<String, Coord> {
    let mut known: HashMap<String, Coord> = HashMap::new();

    // 1. Seed `known` with all `Exact` coordinates first
    for (name, rules) in map {
        for rule in rules {
            if let Data::Exact(coord) = rule {
                known.insert(name.clone(), *coord);
            }
        }
    }

    // 2. Repeatedly scan rules until a full pass adds zero new coordinates
    loop {
        let mut progress = false;

        for (node, rules) in map {
            for rule in rules {
                match rule {
                    Data::Exact(_) => {}

                    // Forward & Backward Relative (assuming you already added reverse edges,
                    // or handle both directions right here!)
                    Data::Relative(target, dx, dy) => {
                        if !known.contains_key(node) {
                            if let Some(t) = known.get(target) {
                                known.insert(node.clone(), Coord { x: t.x + dx, y: t.y + dy });
                                progress = true;
                            }
                        } else if !known.contains_key(target) {
                            let n = known[node];
                            known.insert(target.clone(), Coord { x: n.x - dx, y: n.y - dy });
                            progress = true;
                        }
                    }

                    // All 3 algebraic permutations of Midpoint: M = (A + B) / 2
                    Data::Between(a, b) => {
                        let m_coord = known.get(node).copied();
                        let a_coord = known.get(a).copied();
                        let b_coord = known.get(b).copied();

                        match (m_coord, a_coord, b_coord) {
                            // Case 1: Know A and B -> find M
                            (None, Some(ca), Some(cb)) => {
                                known.insert(node.clone(), Coord {
                                    x: (ca.x + cb.x) / 2,
                                    y: (ca.y + cb.y) / 2,
                                });
                                progress = true;
                            }
                            // Case 2: Know M and A -> find B = 2M - A
                            (Some(cm), Some(ca), None) => {
                                known.insert(b.clone(), Coord {
                                    x: 2 * cm.x - ca.x,
                                    y: 2 * cm.y - ca.y,
                                });
                                progress = true;
                            }
                            // Case 3: Know M and B -> find A = 2M - B
                            (Some(cm), None, Some(cb)) => {
                                known.insert(a.clone(), Coord {
                                    x: 2 * cm.x - cb.x,
                                    y: 2 * cm.y - cb.y,
                                });
                                progress = true;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        if !progress {
            break;
        }
    }

    known
}


fn first(filename:&str) {

    let input = get_file_data(filename);

    let mut map: HashMap<String,Vec<Data>> = HashMap::new();

    for (_,rivi) in input.lines().enumerate() {

        let (name,data) = parse_row(rivi);
        
        map.entry(name).or_default().push(data);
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

    let mut map: HashMap<String,Vec<Data>> = HashMap::new();

    for (_,rivi) in input.lines().enumerate() {

        let (name,data) = parse_row(rivi);
        
        map.entry(name).or_default().push(data);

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
    // Not it. 
    // plot_coordinates(&list,"test.png");
    // 
    //
    //
    // I give up. This required some gaussian elimination algorithm etc. 

    // let keys: Vec<String> = map.keys().cloned().collect();

    // add_reverse_relatives(&mut map);
    let fin = resolve_full_graph(&mut map);


     println!("final: {:?}",fin.get("X"));


}

#[allow(dead_code)]
fn resolve_all(map: &mut HashMap<String, Vec<Data>>) {
    // substitute relative with exact values. 
    let resolved: Vec<(String, Coord)> = map
        .keys()
        .filter_map(|key| find(key, map).map(|coord| (key.clone(), coord)))
        .collect();

    for (key, coord) in resolved {
        map.insert(key, vec![Data::Exact(coord)]);
    }
}

#[allow(dead_code)]
fn add_reverse_relatives(map: &mut HashMap<String, Vec<Data>>) {
    // add reverse nodes as well. 
    let mut reverse_entries: Vec<(String, Data)> = Vec::new();

    for (source_key, items) in map.iter() {
        for item in items {
            if let Data::Relative(target_key, dx, dy) = item {
                reverse_entries.push((
                    target_key.clone(),
                    Data::Relative(source_key.clone(), -dx, -dy),
                ));
            }
        }
    }

    for (target_key, reversed_data) in reverse_entries {
        map.entry(target_key).or_default().push(reversed_data);
    }
}

// AI stuff.. 
#[allow(dead_code)]
fn plot_coordinates(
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

// ya nah. This was full of worms.  Not my jam. The initial stuff was fun to figure out but 
// in the end.. 
fn resolve_full_graph(map: &mut HashMap<String, Vec<Data>>) -> HashMap<String, Coord> {
    // 1. Ensure every mentioned node (even those only in targets) exists as a key in `map`
    let mut all_nodes = HashSet::new();
    for (node, rules) in map.iter() {
        all_nodes.insert(node.clone());
        for rule in rules {
            match rule {
                Data::Exact(_) => {}
                Data::Relative(t, _, _) => {
                    all_nodes.insert(t.clone());
                }
                Data::Between(a, b) => {
                    all_nodes.insert(a.clone());
                    all_nodes.insert(b.clone());
                }
            }
        }
    }
    for node in &all_nodes {
        map.entry(node.clone()).or_default();
    }

    // 2. Fast iterative propagation (handles single-variable steps in all directions)
    let mut known: HashMap<String, Coord> = HashMap::new();
    for (node, rules) in map.iter() {
        for rule in rules {
            if let Data::Exact(c) = rule {
                known.insert(node.clone(), *c);
            }
        }
    }

    loop {
        let mut progress = false;
        for (node, rules) in map.iter() {
            for rule in rules {
                match rule {
                    Data::Exact(_) => {}
                    Data::Relative(target, dx, dy) => {
                        if !known.contains_key(node) {
                            if let Some(t) = known.get(target) {
                                known.insert(node.clone(), Coord { x: t.x + dx, y: t.y + dy });
                                progress = true;
                            }
                        } else if !known.contains_key(target) {
                            let n = known[node];
                            known.insert(target.clone(), Coord { x: n.x - dx, y: n.y - dy });
                            progress = true;
                        }
                    }
                    Data::Between(a, b) => {
                        let m_c = known.get(node).copied();
                        let a_c = known.get(a).copied();
                        let b_c = known.get(b).copied();
                        match (m_c, a_c, b_c) {
                            (None, Some(ca), Some(cb)) => {
                                known.insert(node.clone(), Coord { x: (ca.x + cb.x) / 2, y: (ca.y + cb.y) / 2 });
                                progress = true;
                            }
                            (Some(cm), Some(ca), None) => {
                                known.insert(b.clone(), Coord { x: 2 * cm.x - ca.x, y: 2 * cm.y - ca.y });
                                progress = true;
                            }
                            (Some(cm), None, Some(cb)) => {
                                known.insert(a.clone(), Coord { x: 2 * cm.x - cb.x, y: 2 * cm.y - cb.y });
                                progress = true;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if !progress {
            break;
        }
    }

    // 3. Solve remaining coupled equations via Gaussian Elimination
    // Unknown variables list
    let unknowns: Vec<String> = all_nodes
        .into_iter()
        .filter(|n| !known.contains_key(n))
        .collect();

    if !unknowns.is_empty() {
        let idx_map: HashMap<&str, usize> = unknowns
            .iter()
            .enumerate()
            .map(|(i, name)| (name.as_str(), i))
            .collect();
        let n = unknowns.len();

        // Build augmented matrices [A | bx] and [A | by]
        // Note: X and Y share the exact same left-hand coefficient matrix A!
        let mut mat_x: Vec<Vec<f64>> = Vec::new();
        let mut mat_y: Vec<Vec<f64>> = Vec::new();

        for (node, rules) in map.iter() {
            for rule in rules {
                let mut row = vec![0.0; n + 1];
                let mut rhs_x = 0.0;
                let mut rhs_y = 0.0;
                let mut has_unknown = false;

                match rule {
                    Data::Exact(_) => continue,
                    Data::Relative(target, dx, dy) => {
                        // Equation: node - target = (dx, dy)
                        rhs_x += *dx as f64;
                        rhs_y += *dy as f64;

                        if let Some(&i) = idx_map.get(node.as_str()) {
                            row[i] += 1.0;
                            has_unknown = true;
                        } else if let Some(c) = known.get(node) {
                            rhs_x -= c.x as f64;
                            rhs_y -= c.y as f64;
                        }

                        if let Some(&i) = idx_map.get(target.as_str()) {
                            row[i] -= 1.0;
                            has_unknown = true;
                        } else if let Some(c) = known.get(target) {
                            rhs_x += c.x as f64;
                            rhs_y += c.y as f64;
                        }
                    }
                    Data::Between(a, b) => {
                        // Equation: 2*node - a - b = 0
                        if let Some(&i) = idx_map.get(node.as_str()) {
                            row[i] += 2.0;
                            has_unknown = true;
                        } else if let Some(c) = known.get(node) {
                            rhs_x -= 2.0 * (c.x as f64);
                            rhs_y -= 2.0 * (c.y as f64);
                        }

                        if let Some(&i) = idx_map.get(a.as_str()) {
                            row[i] -= 1.0;
                            has_unknown = true;
                        } else if let Some(c) = known.get(a) {
                            rhs_x += c.x as f64;
                            rhs_y += c.y as f64;
                        }

                        if let Some(&i) = idx_map.get(b.as_str()) {
                            row[i] -= 1.0;
                            has_unknown = true;
                        } else if let Some(c) = known.get(b) {
                            rhs_x += c.x as f64;
                            rhs_y += c.y as f64;
                        }
                    }
                }

                if has_unknown {
                    let mut rx = row.clone();
                    rx[n] = rhs_x;
                    mat_x.push(rx);

                    row[n] = rhs_y;
                    mat_y.push(row);
                }
            }
        }

        let solved_x = rref_solve(&mut mat_x, n);
        let solved_y = rref_solve(&mut mat_y, n);

        for (i, name) in unknowns.into_iter().enumerate() {
            if let (Some(x), Some(y)) = (solved_x[i], solved_y[i]) {
                known.insert(name, Coord {
                    x: x.round() as i32,
                    y: y.round() as i32,
                });
            }
        }
    }

    // 4. Write all resolved Exact coordinates back into `map`
    for (name, coord) in &known {
        map.insert(name.clone(), vec![Data::Exact(*coord)]);
    }

    known
}

// Reduced Row Echelon Form (RREF) solver to extract uniquely determined variables
fn rref_solve(mat: &mut [Vec<f64>], num_vars: usize) -> Vec<Option<f64>> {
    let rows = mat.len();
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    for col in 0..num_vars {
        if pivot_row >= rows {
            break;
        }
        // Find best pivot
        let mut best = pivot_row;
        for r in (pivot_row + 1)..rows {
            if mat[r][col].abs() > mat[best][col].abs() {
                best = r;
            }
        }
        if mat[best][col].abs() < 1e-9 {
            continue; // Free variable
        }
        mat.swap(pivot_row, best);

        let div = mat[pivot_row][col];
        for c in col..=num_vars {
            mat[pivot_row][c] /= div;
        }

        for r in 0..rows {
            if r != pivot_row && mat[r][col].abs() > 1e-9 {
                let factor = mat[r][col];
                for c in col..=num_vars {
                    mat[r][c] -= factor * mat[pivot_row][c];
                }
            }
        }

        pivot_cols.push((pivot_row, col));
        pivot_row += 1;
    }

    let mut result = vec![None; num_vars];
    for (r, col) in pivot_cols {
        // Variable `col` is uniquely solved iff no other variable in row `r` has a non-zero coefficient
        let is_unique = (0..num_vars).all(|c| c == col || mat[r][c].abs() < 1e-7);
        if is_unique {
            result[col] = Some(mat[r][num_vars]);
        }
    }
    result
}

fn main() {
 //    first("test.txt");
   first("input.txt");
   second("input.txt");
   // second("input.txt");
}
