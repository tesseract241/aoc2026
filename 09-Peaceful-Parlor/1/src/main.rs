use std::fs::File;
use std::io::Read;

fn fill_in(table : &mut Vec::<Vec::<char>>) -> bool {
    let mut changed = false;
    let height = table.len();
    let width = table[0].len();
    for i in 1..height-1{
        for j in 1..width-1 {
            let (a, b, x, c, d) = (table[i-1][j], table[i][j-1], table[i][j], table[i][j+1], table[i+1][j]);
            if x == '.' {
                // F 7 L J
//          
//          0 a 0
//          b . c 
//          0 d 0
                match (                  a,                     b,                     c,                     d) {
                    //Characters that prevent connection
                    ('#' | '-' | 'J' | 'L', '#' | '|' | '7' | 'J',                     _,                    _ ) => {table[i][j] = 'F'; changed = true; }
                    ('#' | '-' | 'J' | 'L',                     _, '#' | '|' | 'F' | 'L',                    _ ) => {table[i][j] = '7'; changed = true; }
                    ('#' | '-' | 'J' | 'L',                     _,                     _, '#' | '-' | 'F' | '7') => {table[i][j] = '-'; changed = true; }
                    (                    _, '#' | '|' | '7' | 'J', '#' | '|' | 'F' | 'L',                    _ ) => {table[i][j] = '|'; changed = true; }
                    (                    _, '#' | '|' | '7' | 'J',                     _, '#' | '-' | 'F' | '7') => {table[i][j] = 'L'; changed = true; }
                    (                    _,                     _, '#' | '|' | 'F' | 'L', '#' | '-' | 'F' | '7') => {table[i][j] = 'J'; changed = true; }
                    //Characters that cause connection
                    (  '|' | 'F' | '7', '-' | 'F' | 'L',               _,               _ ) => { table[i][j] = 'J'; changed = true; }
                    (  '|' | 'F' | '7',               _,  '-' | 'J' | '7',              _ ) => { table[i][j] = 'L'; changed = true; } 
                    (  '|' | 'F' | '7',               _,               _, '|' | 'J' | 'L' ) => { table[i][j] = '|'; changed = true; }
                    (                _, '-' | 'F' | 'L', '-' | 'J' | '7',               _ ) => { table[i][j] = '-'; changed = true; }
                    (                _, '-' | 'F' | 'L',               _, '|' | 'J' | 'L' ) => { table[i][j] = '7'; changed = true; }
                    (                _,               _, '-' | 'J' | '7', '|' | 'J' | 'L' ) => { table[i][j] = 'F'; changed = true; }
                    _   => (),
                };
            } 
        }
    }
    return changed;
}

fn calculate_cost(table : Vec::<Vec::<char>>) -> usize {
    let mut sum = 0usize;
    for i in 1..table.len()-1 {
        for j in 1..table[0].len()-1 {
            let cost;
            match table[i][j] {
                '|' => cost = 2,
                '-' => cost = 3,
                'F' => cost = 5,
                '7' => cost = 7,
                'L' => cost = 11,
                'J' => cost = 13,
                _   => cost = 0
            }
            sum += cost * ( 1000 * (j-1) + i );
        }
    }
    return sum;
}

fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut table = Vec::<Vec::<char>>::new();
    table.push(vec!['#'].repeat(r.lines().next().unwrap().len() + 2));
    table.append(&mut r.lines().map(|x| {let mut y = vec!['#']; y.append(&mut x.chars().collect::<Vec::<char>>()); y.push('#'); y }).collect::<Vec::<Vec::<char>>>());
    table.push(vec!['#'].repeat(r.lines().next().unwrap().len() + 2));
    // println!("Starting circuit:");
    // for i in 0..table.len(){
    //     println!("{:?}", table[i]);
    // }
    for _ in 0.. {
        if !fill_in(&mut table) { break; }
    }
    // println!();
    // println!();
    // println!("Final circuit:");
    // for i in 0..table.len(){
    //     println!("{:?}", table[i]);
    // }
    println!("{}", calculate_cost(table));
}


