use std::fs::File;
use std::io::Read;

const TABLE : [[u8; 6]; 6]= [ 
    //r, v, b, g, y, o
    [6, 5, 4, 3, 2, 1], //r
    [1, 6, 5, 4, 3, 2], //v
    [1, 2, 6, 5, 4, 3], //b
    [1, 2, 3, 6, 5, 4], //g
    [1, 2, 3, 4, 6, 5], //y
    [1, 2, 3, 4, 5, 6]  //o
];

const CHARS : [char; 6] = [ 'r', 'v', 'b', 'g', 'y', 'o' ];

fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut state = 0;
    let mut output = 0u64;
    let mut counts = [0u64;6];
    println!("{r}");
    for c in r.chars() {
        match c {
            'r' => counts[0]+=1,
            'v' => counts[1]+=1, 
            'b' => counts[2]+=1, 
            'g' => counts[3]+=1, 
            'y' => counts[4]+=1, 
            'o' => counts[5]+=1, 
            '\n'=> {},
            _   => panic!("Char {c} should not appear in the input")
        }
    }
    for i in 0..6 {
        if counts[i] != 0 {
            println!("Moving from {} to {} of which there are {}", CHARS[state], CHARS[i], counts[i]);
            print!("output is now {output}+{}+6*{} = ", TABLE[state][i], counts[i]-1);
            output+=TABLE[state][i] as u64;
            output+=6*(counts[i]-1);
            state = i;
            println!("{output}");
        } else {
            println!("No {} present.", CHARS[i]);
        }
    }
    println!("Final output is {output}");
}
