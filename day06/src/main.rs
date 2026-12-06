use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::str::FromStr;
// use itertools::iproduct;
// use itertools::Itertools;
// use std::collections::{HashSet, VecDeque};
use std::collections::VecDeque;

use std::collections::HashMap;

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


fn parse_row(row:&str) -> Vec<(i32,i32)> {
    

    let (from, to) = row
        .trim()
        .split_once("-")
        .unwrap();


    let from_i:i32  = match FromStr::from_str(from) {
        Ok(num) => num,
        Err(_) => panic!("ei numeroa from -> {}",from),
    };

    let list = to
        .split(",");

    let mut result:Vec<(i32,i32)> = vec![];

    for target in list {
        let to_i:i32  = match FromStr::from_str(target) {
            Ok(num) => num,
            Err(_) => panic!("ei numeroa target ->  {}",target),
        };

        result.push((from_i,to_i));
    }

    result
}

#[derive(Debug,Clone)]
enum Node {
    Corner(i32,i32),
    Side(i32,i32,i32),
    Middle(i32,i32,i32,i32),
}

fn count_neighbours(list:&[(i32,i32)]) -> HashMap<i32,usize> {

    let mut counts = HashMap::new();
    for i in list {
        *counts.entry(i.0).or_insert(0) += 1;
        *counts.entry(i.1).or_insert(0) += 1;
    }
    counts
} 


fn make_node_map(list:&[(i32,i32)],counts:&HashMap<i32,usize>) -> HashMap<i32,Node> {
    
    let mut map:HashMap<i32,Node> = HashMap::new();
    
    let mut vec_map:HashMap<i32,Vec<i32>> = HashMap::new();

    for i in list {
        vec_map.entry(i.0).or_default().push(i.1);
        vec_map.entry(i.1).or_default().push(i.0);
    }



    for (i,c) in counts {
        let node = match c {
            2 => {
                Node::Corner(
                    vec_map[i][0],
                    vec_map[i][1]
                )
            },
            3 => {
                Node::Side(
                    vec_map[i][0],
                    vec_map[i][1],
                    vec_map[i][2],
                )
            },
            4 => {
                Node::Middle(
                    vec_map[i][0],
                    vec_map[i][1],
                    vec_map[i][2],
                    vec_map[i][3]
                )
            },
            _ => panic!("What now?"),
        };

        map.insert(*i,node);
    }
    
    map
}



fn get_corners(counts:&HashMap<i32,usize>) -> Vec<i32> {
    let mut list:Vec<i32> = vec![];

    for (i,c) in counts {
        if *c == 2 as usize {
            list.push(*i);
        }
    }
    list
}

fn get_sides(counts:&HashMap<i32,usize>) -> Vec<i32> {
    let mut list:Vec<i32> = vec![];

    for (i,c) in counts {
        if *c == 3 as usize {
            list.push(*i);
        }
        if *c == 2 as usize {
            list.push(*i);
        }
    }
    list
}

fn get_boolmap(counts:&HashMap<i32,usize>) -> HashMap<i32,bool> {
    let mut map:HashMap<i32,bool> = HashMap::new();

    for (i,_c) in counts {
        map.insert(*i,true);
    }
    
    map
}

fn first(filename:&str) {

    let input = get_file_data(filename);

    let mut set:Vec<(i32,i32)> = vec![];
    for (_,rivi) in input.lines().enumerate() {

        let tmp = parse_row(rivi);
        
        set.extend(tmp);



    }

    println!("{:?}",set);
    let counts = count_neighbours(&set);
    println!("{:?}",counts);
    let corners = get_corners(&counts);
    let sides = get_sides(&counts);

    let nodes = make_node_map(&set,&counts);
    

    let mut map = get_boolmap(&counts);

    // i have all nodes
    for i in corners {
        // Mark all coners as false. 
        map.insert(i, false);
    }
    let mut queue = VecDeque::new();

    for i in sides {
        // mark all sides as false. Add those nodes to a 
        map.insert(i, false);
        queue.push_back(i);
    }

    let mut last:i32=0;
    while let Some(index) = queue.pop_front() {
        last = index;
        match nodes[&index] {
            Node::Corner(i1,i2) => {
                if map[&i1] == true {
                    map.insert(i1,false);
                    queue.push_back(i1);
                }
                if map[&i2] == true {
                    map.insert(i2,false);
                    queue.push_back(i2);
                }
            },
            Node::Side(i1,i2,i3) => {
                if map[&i1] == true {
                    map.insert(i1,false);
                    queue.push_back(i1);
                }
                if map[&i2] == true {
                    map.insert(i2,false);
                    queue.push_back(i2);
                }
                if map[&i3] == true {
                    map.insert(i3,false);
                    queue.push_back(i3);
                }

            },
            Node::Middle(i1,i2,i3,i4) => {
                if map[&i1] == true {
                    map.insert(i1,false);
                    queue.push_back(i1);
                }
                if map[&i2] == true {
                    map.insert(i2,false);
                    queue.push_back(i2);
                }
                if map[&i3] == true {
                    map.insert(i3,false);
                    queue.push_back(i3);
                }
                if map[&i4] == true {
                    map.insert(i4,false);
                    queue.push_back(i4);
                }
            },
        }
    }

    // get all nodes which have a neighbour that is false. 
    // mark those as false
    // repeat until only one number exists. 
    

    println!("Last was {}",last);



}

enum State {
    Start,
    FirstRow,
    Middle,
    LastRow,
}


#[allow(dead_code)]
fn second(filename:&str) {
    let input = get_file_data(filename);

    let mut set:Vec<(i32,i32)> = vec![];
    for (_,rivi) in input.lines().enumerate() {

        let tmp = parse_row(rivi);
        
        set.extend(tmp);
    }

   // println!("{:?}",set);
    let counts = count_neighbours(&set);
   // println!("{:?}",counts);
    let corners = get_corners(&counts);
    let sides = get_sides(&counts);


    let nodes = make_node_map(&set,&counts);
    

  //   let mut map = get_boolmap(&counts);

    let mut queue = VecDeque::new();


    let mut map:Vec<Vec<i32>> = vec![];

    // get one corner at random 
    queue.push_back(corners[0]);

    let mut status = State::Start;
    let mut seen:Vec<i32> = vec![];
    let mut handled:Vec<i32> = vec![];
//  let mut next:Vec<i32> = vec![];
    let mut this_row:Vec<i32> = vec![];
    let mut next:i32=0;

    while let Some(index) = queue.pop_front() {
        // we handle this node
        // add this to the current row. 
        this_row.push(index);
        handled.push(index);

        // println!("We handle: {}",index);

        match nodes[&index] {
            Node::Corner(i1,i2) => {

                match status {
                    State::Start => {
                        // we just started. Pick a direction and go for it. 
                        queue.push_back(i1); // handle next. 
                        next = i2; // beginning of next row.
                        status = State::FirstRow;
                    },
                    State::FirstRow => {
                        // end of first row. Push the row in to the map. Push all the next entries to handle queue 
                        // and reset next as well.
                        map.push(this_row.clone());
                        this_row.clear();
                        queue.push_back(next);
                        status = State::Middle;
                    },
                    State::Middle => {
                        // this is the beginning of last queue.
                        status = State::LastRow;
                        if handled.contains(&i1) {
                            queue.push_back(i2);
                        }
                        else {
                            queue.push_back(i1);
                        }
                    },
                    State::LastRow => {
                        // ok. This is the end now.
                        map.push(this_row.clone());
                    },
                }

                if seen.contains(&index) == false {
                    seen.push(index);
                }
                if seen.contains(&i1) == false {
                    seen.push(i1);
                }
                if seen.contains(&i2) == false {
                    seen.push(i2);
                }

            },
            Node::Side(i1,i2,i3) => {
                match status {
                    State::Start => {
                        panic!("This is not a valid combination of states.");
                    },
                    State::FirstRow => {

                        if handled.contains(&i1) {
                            // ignore i1 as it has been handled already. 
                            if sides.contains(&i2) {
                                queue.push_back(i2);
                            }
                            else {
                                queue.push_back(i3);
                            }
                        }
                        else if handled.contains(&i2) {

                            if sides.contains(&i1) {
                                queue.push_back(i1);
                            }
                            else {
                                queue.push_back(i3);
                            }
                        }
                        else if seen.contains(&i3) {

                            if sides.contains(&i1) {
                                queue.push_back(i1);
                            }
                            else {
                                queue.push_back(i2);
                            }
                        }
                        else {
                            panic!("What is this?");
                        }
                    },
                    State::Middle => {
                        // This is either the beginning of the row OR the end of the row. 
                        if this_row.len() == 1 {
                            // contains only this node. 
                            if handled.contains(&i1) {
                                if seen.contains(&i2) {
                                    next = i3;
                                    queue.push_back(i2);
                                }
                                else {
                                    next = i2;
                                    queue.push_back(i3);
                                }
                            } else if handled.contains(&i2) {
                                if seen.contains(&i1) {
                                    next = i3;
                                    queue.push_back(i1);
                                }
                                else {
                                    next = i1;
                                    queue.push_back(i3);
                                }
                            } else if handled.contains(&i3) {
                                if seen.contains(&i2) {
                                    next = i1;
                                    queue.push_back(i2);
                                }
                                else {
                                    next = i2;
                                    queue.push_back(i1);
                                }
                            }
                            else {
                                panic!("life is hard.");
                            }
                        }
                        else {
                            map.push(this_row.clone());
                            this_row.clear();
                            queue.push_back(next);
                        }
                    },
                    State::LastRow => {
                        if handled.contains(&i1) == false {
                            queue.push_back(i1);
                        }
                
                        if handled.contains(&i2) == false {
                            queue.push_back(i2);
                        }
                        
                        if handled.contains(&i3) == false {
                            queue.push_back(i3);
                        }
                    },
                }

                if seen.contains(&i1) == false {
                    seen.push(i1);
                }
                if seen.contains(&i2) == false {
                    seen.push(i2);
                }
                if seen.contains(&i3) == false {
                    seen.push(i3);
                }

                // if this is the first row we want to pick the next from the neighbours list.
                // if we are in middle the pick nodes in seen list. first side starts the row. the
                // second ends it
                // the last row we just eat up our seen list.
                //  

            },
            Node::Middle(i1,i2,i3,i4) => {
                // each middle node contains 4 connections. 
                // each connection will have 2 nodes that are handled
                // 1 that has been seen 
                // 1 that has not been seen. sooooo.. 
            


                if handled.contains(&i1) == false {
                    if seen.contains(&i1) {
                        queue.push_back(i1);
                    }    
                }
                
                if handled.contains(&i2) == false {
                    if seen.contains(&i2) {
                        queue.push_back(i2);
                    }    
                }
                
                if handled.contains(&i3) == false {
                    if seen.contains(&i3) {
                        queue.push_back(i3);
                    }    
                }
                
                if handled.contains(&i4) == false {
                    if seen.contains(&i4) {
                        queue.push_back(i4);
                    }    
                }

                if queue.is_empty() {
                    println!("I: {}, {},{},{},{}",index,i1,i2,i3,i4);
                    println!("{:?}",handled);
                    println!("{:?}",seen);
                    panic!("WHat?");
                }

                if seen.contains(&i1) == false {
                    seen.push(i1);
                }
                if seen.contains(&i2) == false {
                    seen.push(i2);
                }
                if seen.contains(&i3) == false {
                    seen.push(i3);
                }
                if seen.contains(&i4) == false {
                    seen.push(i4);
                }
            },
        }

    }

    // println!("{:?}",handled);
    // println!("{:?}",seen);
    // get all nodes which have a neighbour that is false. 
    // mark those as false
    // repeat until only one number exists. 
    

    // println!("Last was\n {:?}",map);
    let (one_x,one_y) = find_node(&map,1);
    let (two_x,two_y) = find_node(&map,2);
    let (three_x,three_y) = find_node(&map,3);
    let (rr_x,rr_y) = find_node(&map,2026);

    let diff_x = 47 - one_x;
    let diff_y = 30 - one_y;


    println!("   1: {},{}",one_x + diff_x,one_y+diff_y);
    println!("   2: {},{}",two_x + diff_x,two_y +diff_y);
    println!("   3: {},{}",three_x + diff_x,three_y+diff_y);
    println!("2026: {},{}",rr_x+diff_x,rr_y  +diff_y);

    
    

}

fn find_node(map:&Vec<Vec<i32>>,id:i32) -> (i32,i32) {
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            if map[y][x] == id {
                return (x as i32,y as i32);
            }
        }
    }
    (0,0)
}

fn main() {
  //  first("test.txt");
   first("input.txt");
   second("input.txt");
   // second("input.txt");
}
