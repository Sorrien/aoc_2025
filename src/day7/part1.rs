use std::collections::{HashSet, VecDeque};

pub fn solution(input: String) -> u32 {
    let mut start_y = 0;
    let mut start_x = 0;
    let map = input
        .lines()
        .enumerate()
        .map(|(y, line)| {
            let chars = line.chars().enumerate().collect::<Vec<_>>();
            for (x, char) in &chars {
                if *char == 'S' {
                    start_y = y;
                    start_x = *x;
                }
            }
            chars.iter().map(|(_, char)| *char).collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut beam_starts = HashSet::new();

    let mut beam_ends: HashSet<(usize, usize)> = HashSet::new();
    //beam_starts.insert((start_x, start_y));
    let mut beam_queue = VecDeque::new();
    beam_queue.push_front((start_x, start_y));
    let mut end_count = 0;

    let mut debug_map = map.clone();

    let debug = false;

    while let Some((beam_x, beam_y)) = beam_queue.pop_back() {
        //println!("beam: {},{}", beam_x, beam_y);
        let mut y = beam_y;
        loop {
            y += 1;
            if y >= map.len() - 1 {
                debug_map[y][beam_x] = '|';

                /*                 if !beam_ends.contains(&(beam_x, y)) {
                    beam_ends.insert((beam_x, y));
                    end_count += 1;
                } */
                break;
            } else {
                if map[y][beam_x] == '.' {
                    debug_map[y][beam_x] = '|';
                    continue;
                } else if map[y][beam_x] == '^' {
                    let beam_1 = (beam_x - 1, y);
                    let beam_2 = (beam_x + 1, y);
                    if !beam_ends.contains(&(beam_x, y)) {
                        beam_ends.insert((beam_x, y));
                        end_count += 1;
                    }
                    if !beam_starts.contains(&beam_1) {
                        //println!("beam 1: {:?}", beam_1);
                        debug_map[beam_1.1][beam_1.0] = '|';
                        //beam_starts.insert(beam_1);
                        beam_queue.push_front(beam_1);
                        //end_count += 1;
                    }

                    if !beam_starts.contains(&beam_2) {
                        //println!("beam 2: {:?}", beam_2);
                        debug_map[beam_2.1][beam_2.0] = '|';
                        beam_starts.insert(beam_2);
                        beam_queue.push_front(beam_2);
                        //end_count += 1;
                    }
                    break;
                } else {
                    panic!("what else is there?!");
                }
            }
        }
        if debug {
            //end_count = beam_starts.len() as u32;
            println!("beam count: {}", end_count);
            print_map(&debug_map);
            let mut buffer = String::new();
            let stdin = std::io::stdin(); // We get `Stdin` here.
            stdin.read_line(&mut buffer).unwrap();
        }
    }

    end_count
}

pub fn print_map(map: &Vec<Vec<char>>) {
    println!("");
    for row in map {
        let mut string = String::new();

        for c in row {
            string.push(*c);
        }
        println!("{}", string);
    }
    println!("");
}
