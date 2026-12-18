use std::cmp::min;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

fn find_shelters(starting_positions : &Vec::<(usize, usize)>, maze : &Vec::<Vec::<char>>) -> usize {
    let mut result = 0;
    let mut visited = HashMap::<(usize, usize), usize>::new();
    let mut route = Vec::<(usize, usize)>::new();
    let deltas = [(1, 2), (2, 1), (0, 1), (1, 0)]; //Given most puzzles show the robots in the top
                                                   //left and the shelters in the bottom right, we
                                                   //try the directions in that order
    for starting_position in starting_positions {
        let mut pos = *starting_position;
        visited.clear();
        route.clear();
        route.push(*starting_position);
        visited.insert(*starting_position, usize::MAX);
        'outer: loop {
            let mut changed = false;
            'inner: for (i, j) in deltas.iter() {
                let probe_pos = (pos.0 + i - 1, pos.1 + j - 1);
                if !route.contains(&probe_pos) {
                    match visited.get(&probe_pos) {
                        Some(d) if *d<usize::MAX => {
                            let d = d.clone();
                            visited.entry(pos).and_modify(|x| *x = min(*x, d+1)).or_insert(d+1);
                        },
                        None => {
                            match maze[probe_pos.0][probe_pos.1] {
                                '.' => {
                                    route.push(pos); //We add a tile to the route only __after__ we have ensured it is connected to anything
                                    pos = probe_pos;
                                    changed = true;
                                    visited.insert(pos, usize::MAX); //We add a tile to visited as soon as we probe it successfully
                                    break 'inner;
                                },
                                'S' => {
                                    for (l, tile) in route.iter().rev().enumerate() {
                                        visited.entry(*tile).and_modify(|x| *x = min(*x, l+2)).or_insert(l+2);
                                    }
                                    break 'inner;
                                },
                                _   => (),
                            }
                        },
                        _ => ()
                    }
                }
            }
            if !changed { 
                match route.pop() {
                    Some(x) => { pos = x; },
                    None    => { break 'outer; },
                }

            }
        }
        // println!("Shortest path for robot in {starting_position:?} is {} long", visited.get(starting_position).unwrap());
        result+=visited.get(starting_position).unwrap();
    }
    // println!();
    // println!("Total number of steps was {result}");
    // println!();
    // println!();
    return result;
}

fn main() {
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut mazes = Vec::<Vec::<Vec::<char>>>::new();
    let mut robots   = Vec::<Vec::<(usize, usize)>>::new();
    let mut shelters = Vec::<Vec::<(usize, usize)>>::new();
    for problem in r.split_terminator("\n\n"){
        let mut maze = Vec::<Vec::<char>>::with_capacity(problem.len());
        let mut maze_robots   = Vec::<(usize, usize)>::new();
        let mut maze_shelters = Vec::<(usize, usize)>::new();
        for (i, line) in problem.lines().enumerate() {
            if line.contains('@') {
                maze_robots.append(&mut line.match_indices('@').map(|(j, _)| (i, j)).collect::<Vec::<(usize, usize)>>());
            }
            if line.contains('S') {
                maze_shelters.append(&mut line.match_indices('S').map(|(j, _)| (i, j)).collect::<Vec::<(usize, usize)>>());
            }
            maze.push(line.chars().collect::<Vec::<char>>());
        }
        robots.push(maze_robots);
        shelters.push(maze_shelters);
        mazes.push(maze);
    }
    // println!("{} {} {}", mazes.len(), mazes[0].len(), mazes[0][0].len());
    // for i in 0..mazes.len() {
    //     println!("Robots are at coordinates {:?}"  , robots[i]  );
    //     println!("Shelters are at coordinates {:?}", shelters[i]);
    //     let x = (0..mazes[i][0].len()).collect::<Vec::<usize>>();
    //     println!("   {x:3?}");
    //     for j in 0..mazes[i].len() {
    //         println!("{j:2} {:?}", mazes[i][j]);
    //     }
    //     println!();
    // }
    let mut result = 1;
    for i in 0..mazes.len() {
        result*=find_shelters(&robots[i], &mazes[i]);
    }
    println!("{result}");
}
