use std::fs::File;
use std::io::Read;
use std::collections::HashMap;
fn main() {
    let mut output = 1;
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut map = HashMap::<u64, u64>::new();
    for line in r.lines() {
        let number = line.parse::<u64>().unwrap();
        map.entry(number).and_modify(|count| *count+=1).or_insert(1);
    }
    println!("{map:?}");
    for _ in 0..3 {
        let (k, v) = map.iter_mut().min_by_key(|x| *x.1).unwrap();
        println!("{k} {v}");
        output*=*k;
        *v = u64::MAX;
    }
    println!("{output}");
}
