use std::fs::File;
use std::io::Read;
use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Position {
    Absolute(i64, i64),
    Relative(i64, i64, String),
    Between(String, String)
}

fn deduce_position(label : String, map : &HashMap<String, Position>) -> Position{
    let p = match map.get(&label.to_string()).unwrap() {
        Position::Absolute(x, y) => Position::Absolute(*x, *y),
        Position::Relative(x, y, s) => { 
            if let Position::Absolute(u, v) = deduce_position(s.to_string(), map) {
                Position::Absolute(x + u, y + v)
            } else {
                panic!("deduce_position returned something other than absolute position")
            } 
        },
        Position::Between(l1, l2) => { 
            if let (Position::Absolute(x1, y1), Position::Absolute(x2, y2)) = (deduce_position(l1.to_string(), map), deduce_position(l2.to_string(), map)) {
                Position::Absolute( (x1+x2)/2, (y1+y2)/2)       
            } else {
                panic!("deduce_position returned something other than absolute position")
            }
        }
    };
    p
}
fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut map = HashMap::<String, Position>::new();
    for line in r.lines() {
        let words = line.split_whitespace().map(|x| x.to_string()).collect::<Vec::<String>>();
        let location = words[0].clone();
        let position = match words[2].as_str() {
            "at" => { 
                let coordinates = words[3].split(',').map(|x| x.parse::<i64>().unwrap()).collect::<Vec::<i64>>();
                Position::Absolute(coordinates[0], coordinates[1])
            },
            "between" => Position::Between(words[3].clone(), words[5].clone()),
            _ => {
                let coordinates = words[2].split(',').map(|x| x.parse::<i64>().unwrap()).collect::<Vec::<i64>>();
                Position::Relative(coordinates[0], coordinates[1], words[4].clone())
            },
        };
        map.insert(location, position);
    }
    println!("{map:#?}");
    println!("{:?}", deduce_position("SHOVEL".to_string(), &map));
}
