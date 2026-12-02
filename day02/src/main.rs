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



fn first(filename:&str) {

    let field = ['r','o','y','g','b','v'];

    let input = get_file_data(filename);

    let program:Vec<char> = input.chars().collect();
    //println!("{:?}",program);

    let mut steps:i64=0;
    let mut p:i64=0;

    for i in program.iter() {
        loop {
            if *i== '\n' {
                break;
            }

            p+=1;
            steps+=1;

            if p >= field.len() as i64 { 
                p = 0;
            }

            //println!("steps: {} p:{}|| i:{} == c:{}",steps,p,*i,field[p as usize]);

            if field[p as usize] == *i {
                break;
            }
        }
    }




    println!("Input {}Answer: {}",input,steps);
}

fn second(filename:&str) {
    let field = ['r','o','y','g','b','v'];

    let input = get_file_data(filename);

    let program:Vec<char> = input.chars().collect();

    let mut steps:i64=0;
    
    // this is just math. Get counts and keep track of offsets 
    //
    let r = program.iter().filter(|&n| *n=='r').count() as i64;
    let v = program.iter().filter(|&n| *n=='v').count() as i64;
    let b = program.iter().filter(|&n| *n=='b').count() as i64;
    let g = program.iter().filter(|&n| *n=='g').count() as i64;
    let y = program.iter().filter(|&n| *n=='y').count() as i64;
    let o = program.iter().filter(|&n| *n=='o').count() as i64;
    println!("r:{}, o:{}, y:{}, g:{}, b:{}, v:{}",r,o,y,g,b,v);

    let mut offset:i64 = 0;

    for i in field.iter() {
        match *i{
            'r' => {
                if r > 0 {
                    steps+= 6*r - offset; 
                    offset=1;
                }
                else {
                    offset+=1;
                }
            },
            'v' => {
                if v > 0 {
                    steps+= 6*v - offset; 
                    offset=1;
                }
                else {
                    offset+=1;
                }
            },
            'b' => {
                if b > 0 {
                    steps+= 6*b - offset; 
                    offset=1;
                }
                else {
                    offset+=1;
                }
            },
            'g' => {
                if g > 0 {
                    steps+= 6*g - offset; 
                    offset=1;
                }
                else {
                    offset+=1;
                }
            },
            'y' => {
                if y > 0 {
                    steps+= 6*y - offset; 
                    offset=1;
                }
                else {
                    offset+=1;
                }
            },
            'o' => {
                if o > 0 {
                    steps+= 6*o - offset; 
                    offset=1;
                }
                else {
                    offset+=1;
                }
            },
            _ => {
                panic!("Why?");
            }
        }

    }


    println!("Answer: {}",steps);
}

fn main() {
    
    first("test.txt");
    first("test2.txt");
    first("test3.txt");
    first("test4.txt");
    first("input.txt");
    second("test5.txt");
    second("test6.txt");
    second("test7.txt");
    second("test8.txt");
    second("input.txt");
}
