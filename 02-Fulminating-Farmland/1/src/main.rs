use std::fs::File;
use std::io::Read;

const TABLE : [[u8; 6]; 6]= [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6]
    ];

fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut state = 0;
    let mut output = 0u64;
    for c in r.chars() {
        match c {
            'r' => { output+=TABLE[state][0] as u64; state = 0},
            'o' => { output+=TABLE[state][1] as u64; state = 1},
            'y' => { output+=TABLE[state][2] as u64; state = 2},
            'g' => { output+=TABLE[state][3] as u64; state = 3},
            'b' => { output+=TABLE[state][4] as u64; state = 4},
            'v' => { output+=TABLE[state][5] as u64; state = 5},
            '\n'=> {},
            _   => panic!("Char {c} should not appear in the input")
        }
    }
    println!("{output}");
}
