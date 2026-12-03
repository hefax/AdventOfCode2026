use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
//usese std::str::FromStr;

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


fn check_squares(x:i32,y:i32,map:&Vec<Vec<char>>) -> i32 {
    
    if map[y as usize][x as usize] == '.' {
        return 0;
    }

    let mut count:i32 =0;

    for step in 1..map.len() as i32 {

        if check_square_corners(x,y,step,0,&map) == true {
            count +=1;
        }
    }

    count
}

// x 
// y 
// side length of the side
// rot
fn check_square_corners(x:i32,y:i32,side:i32,rot:i32,map:&Vec<Vec<char>>) -> bool {
    if map[y as usize][x as usize] == '.' {
        return false;
    }

    let mut cx:i32 = x+side;
    let mut cy:i32 = y+rot;

    // huge assumption. The map is square and valid.
    //
    // x,y is start first go left and 
    if cy >= map.len() as i32 || cx >= map[cy as usize].len() as i32 {
        // first step would be out of bounds
        return false;
    }

    if map[cy as usize][cx as usize] == '.' {
        return false;
    }

    cy = cy+side;
    cx = cx-rot;
    // x,y is start first go left and 
    if cy >= map.len() as i32 || cx >= map[cy as usize].len() as i32 {
        // first step would be out of bounds
        return false;
    }
    if cx < 0 || cy < 0 {
        return false;
    }

    if map[cy as usize][cx as usize] == '.' {
        return false;
    }

    cy = cy-rot;
    cx = cx-side;
    // x,y is start first go left and 
    if cy >= map.len() as i32 || cx >= map[cy as usize].len() as i32 {
        // first step would be out of bounds
        return false;
    }
    if cx < 0 || cy < 0 {
        return false;
    }

    if map[cy as usize][cx as usize] == '.' {
        return false;
    }

    true
}

fn check_squares_rot(x:i32,y:i32,map:&Vec<Vec<char>>) -> i32 {
    
    if map[y as usize][x as usize] == '.' {
        return 0;
    }

    let mut count:i32 =0;


    // step == lenth of side
    for step in 1..map.len() as i32 {

        // is this ok? it worked. 
        for rot in 0..map.len() as i32 {
            // if this debug print is on it takes a while.
            // println!("X:{}, Y:{}, side: {}, rot: {}",x,y,step,rot);
            if check_square_corners(x,y,step,rot,&map) == true {
                count +=1;
            }
        }
    }

    count
}

fn first(filename:&str) {


    let input = get_file_data(filename);

    let mut map:Vec<Vec<char>> = vec![];

    for (_,rivi) in input.lines().enumerate() {
        let row_r: Vec<char> = rivi
            .chars()
            .collect();

        map.push(row_r);

    }
    
    let mut squares:i32=0;
    for y in 0..map.len() {
        for x in 0..map[y as usize].len() {
            squares += check_squares(x as i32, y as i32,&map);
        }
    }


    println!("Input \n{}Answer: {}",input,squares);
}

fn second(filename:&str) {


    let input = get_file_data(filename);

    let mut map:Vec<Vec<char>> = vec![];

    for (_,rivi) in input.lines().enumerate() {
        let row_r: Vec<char> = rivi
            .chars()
            .collect();

        map.push(row_r);

    }
    
    let mut squares:i32=0;
    for y in 0..map.len() {
        for x in 0..map[y as usize].len() {
            squares += check_squares_rot(x as i32, y as i32,&map);
        }
    }

    println!("Input \n{}Answer: {}",input,squares);
}

fn main() {
    
   // first("test.txt");
   // first("test2.txt");
  //  first("test3.txt");
  //  first("test4.txt");
  //  first("test5.txt");
 //   first("input.txt");
  //  second("test.txt");
   // second("test7.txt");
 //  second("test5.txt");
//    second("test6.txt");
    second("input.txt");
}
