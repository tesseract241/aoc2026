use std::fs::File;
use std::io::Read;

fn main() {
    let mut output = 0u64;
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let length = r.lines().count();
    let mut vec = Vec::<Vec::<bool>>::with_capacity(length);
    for line in r.lines() {
        let mut vec_line = Vec::<bool>::with_capacity(length);
        for char in line.chars() {
            match char {
                '#' => vec_line.push(true),
                '.' => vec_line.push(false),
                 _  => panic!("There shouldn't be any {char} characters here!")
            }
        }
        vec.push(vec_line);
    }
    //println!("{vec:#?}");
    for square_side in 1..length {
        for d in 0..square_side {
            let y_d = d;
            let x_d = square_side - d;
            for i in 0..(length-square_side) {
                for j in y_d..(length-x_d) {
                    if vec[i][j]&vec[i+y_d][j+x_d]&vec[i+x_d][j-y_d]&vec[i+y_d+x_d][j+x_d-y_d] {
                        output+=1;
                        //println!("Found a square of side {square_side} at position ({i} {j})");
                    }
                }
            }
        }
    }
    println!("{output}");
}
