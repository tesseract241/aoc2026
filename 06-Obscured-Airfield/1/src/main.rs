use std::fs::File;
use std::io::Read;
use std::collections::{HashMap, HashSet};

fn edge_crawl(corner_light : &u64, starting_light : &u64, corners : &Vec::<u64>, map : &HashMap::<u64,HashSet<u64>>) -> Vec::<u64> {
    let mut edge = Vec::<u64>::new();
    edge.push(*corner_light);
    let mut previous_outer_light = corner_light;
    let mut inner_light = map.get(corner_light).unwrap().iter().filter(|x| *x!=starting_light).next().unwrap();
    let mut outer_light = starting_light;
    //println!("Corner light is {corner_light}, starting with {outer_light} and {inner_light}");
    edge.push(*starting_light);
    while !(corners.contains(outer_light) && outer_light!=corner_light) {
        inner_light = map.get(outer_light).unwrap().intersection(map.get(inner_light).unwrap()).filter(|&x| x!=previous_outer_light).next().unwrap();
        let temp = outer_light;
        outer_light = map.get(outer_light).unwrap().iter().filter(|&&x| x != *previous_outer_light && x != *inner_light).next().unwrap();
        previous_outer_light = temp;
        edge.push(*outer_light);
        //println!("Moved to {outer_light} and {inner_light}");
    }
    return edge;
}

fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut map = HashMap::<u64, HashSet::<u64>>::new();
    for line in r.lines() {
        let pos = line.find('-').unwrap();
        let number = line[..pos].parse::<u64>().unwrap();
        let links = line[pos+1..].split(',').map(|x| x.parse::<u64>().unwrap()).collect::<HashSet::<u64>>();
        for x in links.clone() {
            map.entry(x).and_modify(|values| {values.insert(number);}).or_insert(HashSet::from([number]));
        }
        if map.contains_key(&number) {
            map.entry(number).and_modify(|values| { for x in links {values.insert(x);}});
        } else {
            map.insert(number, links);
        }
    }
    if map.iter().filter(|(_, v)| v.len()==4).count() == 1 {
        println!("Found the solution early: {}", map.iter().filter(|(_,v)| v.len()==4).next().unwrap().0);
    }
    let corners = map.clone().extract_if(|_, v| v.len()==2).map(|(k, _)| k).collect::<Vec::<u64>>();
    println!("{map:#?}");
    println!("{corners:#?}");
    let topleft = corners.iter().next().unwrap(); //The problem is invariant to reflections with respect to the diagonal, so only the relative positions of the corners matter.
    let upper_light = map.get(topleft).unwrap().iter().next().unwrap();
    let top_edge = edge_crawl(topleft, upper_light, &corners, &map);
    println!("Top left light is {}, top right is {}", topleft, top_edge.last().unwrap());
    let lower_corners = corners.clone().iter().filter(|&x| x!=topleft && x!=top_edge.last().unwrap()).map(|&x| x).collect::<Vec::<u64>>();
    let starting_light = map.get(lower_corners.first().unwrap()).unwrap().iter().next().unwrap();
    let some_edge = edge_crawl(lower_corners.first().unwrap(), starting_light, &corners, &map);
    let bottom_edge;
    if some_edge.last().unwrap() == lower_corners.last().unwrap() {
        bottom_edge = some_edge;
    } else if some_edge.last().unwrap() == topleft || some_edge.last().unwrap() == top_edge.last().unwrap() { //The second case gives us a bottom_edge that is right to left, but that's irrelevant to our problem as we'll only need the middle points
        bottom_edge = edge_crawl(lower_corners.first().unwrap(), map.get(lower_corners.first().unwrap()).unwrap().iter().skip(1).next().unwrap(), &corners, &map);
    } else {
        panic!("Somehow the edge we built out of {} ended up at {}, which is not a corner light", lower_corners.first().unwrap(), some_edge.last().unwrap());
    }
    let top_middle_light = top_edge.get(top_edge.len()/2).unwrap();
    let bottom_middle_light = bottom_edge.get(bottom_edge.len()/2).unwrap();
    let mut half_line = Vec::<u64>::new();
    half_line.push(*top_middle_light);
    let mut middle_light = *top_middle_light;
    let mut side_light = top_edge.get(top_edge.len()/2+1).unwrap();
    let mut previous_middle_light = *top_middle_light;
    println!("top_middle_light is {top_middle_light}, bottom_middle_light is {bottom_middle_light}");
    while middle_light != *bottom_middle_light {
        'outer: for candidate_middle_light in map.get(&middle_light).unwrap().iter().filter(|&x| *x!=previous_middle_light && *x!=*side_light) {
            for candidate_side_light in map.get(&side_light).unwrap().iter().filter(|&x| *x!=middle_light) {
                if map.get(candidate_middle_light).unwrap().contains(candidate_side_light) {
                    previous_middle_light = middle_light;
                    middle_light = *candidate_middle_light;
                    side_light = candidate_side_light;
                    break 'outer;
                }
            }
        }
        println!("Moved to {middle_light}");
        half_line.push(middle_light);
    }
    println!("Center light is {}", half_line[half_line.len()/2]);
}
