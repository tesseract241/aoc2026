
use std::fs::File;
use std::io::Read;

const ADD : &str = "acc = acc + ";

fn main() {
    let mut acc = 2026;
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    for line in r.lines() {
        // println!("{line}");
        if line.starts_with(ADD) {
            let temp = line.get(ADD.len()..).unwrap().split_whitespace().collect::<Vec::<&str>>();
            let x = temp[0].parse::<i64>().unwrap();
            if temp.len() > 1 {
                let y = temp[4].parse::<i64>().unwrap();
                if temp[3]=="<" {
                    // println!("{ADD}{x} if acc < {y}");  
                    if acc < y {
                        acc += x;
                    }
                } else {
                    // println!("{ADD}{x} if acc > {y}");  
                    if acc > y {
                        acc += x;
                    }
                }
            } else {
                // println!("{ADD}{x}");
                acc += x;
            }
        } else {
            let temp = line.get("acc = ".len()..).unwrap().split_whitespace().collect::<Vec::<&str>>();
            let x = temp[0].parse::<i64>().unwrap();
            if temp.len() > 3 {
                let y = temp[6].parse::<i64>().unwrap();
                if temp[5] == "<" {
                    // println!("acc = {x} - acc if acc < {y}");  
                    if acc < y {
                        acc = x - acc;
                    }  
                } else {
                    // println!("acc = {x} - acc if acc > {y}");  
                    if acc > y {
                        acc = x - acc;
                    }
                } 
            } else {
                // println!("acc = {x} - acc");
                acc = x - acc;
            }
        }
    }
    println!("{acc}");
}
