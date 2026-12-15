use std::fs::File;
use std::io::Read;
fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut seed = r.lines().next().unwrap().split_whitespace().skip(1).next().unwrap().to_string();
    let seed_length = seed.len();
    let password_start =  r.lines().skip(1).next().unwrap().split_whitespace().skip(2).next().unwrap().parse::<usize>().unwrap();
    let password_length =  r.lines().skip(2).next().unwrap().split_whitespace().skip(2).next().unwrap().parse::<usize>().unwrap();
    //Using the formula for the sum of the first n natural numbers Σx = x(x+1)/2 we can find the
    //minimum value of n by solving the quadratic inequality:
    //n^2 + n - c >= 0 => n <= ( -1 - sqrt(1 + 4c))/2 V n >= ( -1 + sqrt(1 + 4c))/2
    //where
    //c = 2*(password_start + password_length - seed_length)
    let n = ((( -1f32 + (1f32 + 8f32*((password_start + password_length - seed_length) as f32)).sqrt())/2.0).ceil()) as usize;
    for i in 0..n {
        let s = seed.clone();
        let t = s.get(i..2*i+1).unwrap();
        seed += &t.chars().rev().collect::<String>();
    }
    let solution = seed[password_start-1..password_start+password_length-1].to_string();
    println!("{solution}");
}
