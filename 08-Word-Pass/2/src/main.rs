use std::fs::File;
use std::io::Read;
use std::collections::VecDeque;

fn unravel(seed_length : usize, index : usize) -> usize {
    //Using the formula for the sum of the first n natural numbers Σx = x(x+1)/2 we can find the
    //minimum value of n by solving the quadratic inequality:
    //n^2 + n - c >= 0 => n <= ( -1 - sqrt(1 + 4c))/2 V n >= ( -1 + sqrt(1 + 4c))/2
    //where
    //c = 2*(password_start + password_length - seed_length)
    let mut index = index;
    while index > seed_length {
        let n = ((( -1f32 + (1f32 + 8f32*((index - seed_length) as f32)).sqrt())/2.0).ceil()) as usize;
        //println!("index is {index} and n is {n}, making the next index {}", seed_length + n*(n+3)/2 - index);
        index = seed_length + n*(n+3)/2 - index;
    }
    return index-1
}


fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let seed : VecDeque::<char> = VecDeque::<char>::from_iter(r.lines().next().unwrap().split_whitespace().skip(1).next().unwrap().chars());
    let seed_length = seed.len();
    let password_start =  r.lines().nth(1).unwrap().split_whitespace().nth(2).unwrap().parse::<usize>().unwrap() + 100000000000000;
    let password_length =  r.lines().nth(2).unwrap().split_whitespace().nth(2).unwrap().parse::<usize>().unwrap();
    //println!("{seed:?} {password_start} {password_length}");
    let indices = (password_start..password_start+password_length).map(|x| unravel(seed_length, x)).collect::<Vec::<usize>>();
    //println!("{indices:?}");
    let mut solution = String::new();
    for index in indices {
        solution+=&seed[index].to_string();
    }
    println!("{solution:?}");
}
