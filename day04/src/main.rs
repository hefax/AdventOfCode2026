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

fn compare(a:char,b:char) -> Option<char> {
    if a == b {
        // they are the same.
        println!("{} == {}",a,b);
        return Some(a);
    }

    if a == '?' {
        // a is a wildcard so return b
        println!("? => {}",b);
        return Some(b);
    }

    if b == '?' {
        // b is a wildcard so return a
        println!("{} == ?",a);
        return Some(a);
    }

    println!("{} != {}",a,b);
    return None;
}

fn check_line(line:&str) -> i32{
    
    // jaa line 1 2 3 4 5 lohkoihin. vertaa "sarakkeita". Jos sarake on samaa tai ? niin ollaan
    // fine. Jos ei niin kasvata lohkon pituutta. 
    let mut count:i32 =0;

    // let mut prog:Vec<char> = vec![];

    let code: Vec<char> = line
        .chars()
        .collect();


    let mut window:i32 = 0;

    let max:i32 = code.len() as i32;

    loop {
        // we loop window size
        window +=1;
        if window >= max {

            break;
        }

        let mut works:bool = true;

        for col in 0..max {
            // we loop columns (or offsets)
        
            let mut c = '?';
            let mut row = 0;
            loop {

                if (col + row*window) >= max {
                    // we are outside of data;
                    break;
                } 

                // we loop inside a column.
                // column value is always col + row * window size
                let cha = code[(col + row*window) as usize];

                c = match compare(c,cha) {
                    Some(letter) => letter,
                    None => {
                        works = false;
                        break;
                    }
                };

                // 
                row +=1;
            }

            if works == false {
                break;
            }
        }

        if works == true {
            break;
        }
    }



    window
}

fn first(filename:&str) {

    let input = get_file_data(filename);

    let mut print:i32=0;

    for (_,rivi) in input.lines().enumerate() {
        let c=check_line(rivi);
    
        println!("Line: {} print: {}",rivi,c);
        print+=c;
    }
    
    println!("Answer: {}",print);
}

fn second(filename:&str) {

    let mut input = get_file_data(filename);

    input.retain(|c|  c!='\n' );
    let mut print:i32=0;

    for (_,rivi) in input.lines().enumerate() {
        let c=check_line(rivi);
    
        println!("Line: {} print: {}",rivi,c);
        print+=c;
    }
    
    println!("Answer: {}",print);

}

fn main() {
   first("test.txt");
    first("input.txt");
   second("test2.txt");
    second("input.txt");
}
