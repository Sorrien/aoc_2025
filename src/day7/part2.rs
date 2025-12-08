/* use std::collections::{HashMap, HashSet, VecDeque};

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

    let mut tree = HashMap::new();
    tree.insert((start_x, start_y), Node::new((start_x, start_y)));

    let mut beam_starts = HashSet::new();

    //let mut beam_ends = HashSet::new();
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
                //end_count += 1;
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
                    /*                     if !beam_ends.contains(&(beam_x, y)) {
                        beam_ends.insert((beam_x, y));
                        end_count += 1;
                    } */

                    //if let Some(parent) = tree.get(&(beam_x, beam_y)) {}

                    if !beam_starts.contains(&beam_1) {
                        //println!("beam 1: {:?}", beam_1);
                        debug_map[beam_1.1][beam_1.0] = '|';
                        beam_starts.insert(beam_1);
                        beam_queue.push_front(beam_1);

                        let parent = tree.get_mut(&(beam_x, beam_y)).unwrap();
                        parent.branches.push(beam_1);
                        tree.insert(beam_1, Node::new(beam_1));
                    }

                    if y == 14 && beam_x == 9 {
                        println!("where is beam 2");
                    }
                    if !beam_starts.contains(&beam_2) {
                        //println!("beam 2: {:?}", beam_2);
                        debug_map[beam_2.1][beam_2.0] = '|';
                        beam_starts.insert(beam_2);
                        beam_queue.push_front(beam_2);

                        let parent = tree.get_mut(&(beam_x, beam_y)).unwrap();
                        parent.branches.push(beam_2);
                        tree.insert(beam_2, Node::new(beam_2));
                    }

                    /*                     if let Some(child1) = tree.get(&beam_1) {
                        end_count += child1.gather_children(&tree) as u32;
                    }
                    if let Some(child2) = tree.get(&beam_2) {
                        end_count += child2.gather_children(&tree) as u32;
                    } */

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
            //let mut buffer = String::new();
            //let stdin = std::io::stdin(); // We get `Stdin` here.
            //stdin.read_line(&mut buffer).unwrap();
        }
    }

    //println!("{:?}", tree);

    /*
    while let Some((beam_x, beam_y)) = beam_queue.pop_back() {
        //println!("beam: {},{}", beam_x, beam_y);
        let mut y = beam_y;
        loop {
            y += 1;
            if y >= map.len() - 1 {
                debug_map[y][beam_x] = '|';
                //end_count += 1;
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
                    /*                     if !beam_ends.contains(&(beam_x, y)) {
                        beam_ends.insert((beam_x, y));
                        end_count += 1;
                    } */

                    //if let Some(parent) = tree.get(&(beam_x, beam_y)) {}

                    /*                     if !beam_starts.contains(&beam_1) {
                        //println!("beam 1: {:?}", beam_1);
                        debug_map[beam_1.1][beam_1.0] = '|';
                        beam_starts.insert(beam_1);
                        beam_queue.push_front(beam_1);

                        let parent = tree.get_mut(&(beam_x, beam_y)).unwrap();
                        parent.branches.push(beam_1);
                        tree.insert(beam_1, Node2::new());
                    }

                    if !beam_starts.contains(&beam_2) {
                        //println!("beam 2: {:?}", beam_2);
                        debug_map[beam_2.1][beam_2.0] = '|';
                        beam_starts.insert(beam_2);
                        beam_queue.push_front(beam_2);

                        let parent = tree.get_mut(&(beam_x, beam_y)).unwrap();
                        parent.branches.push(beam_2);
                        tree.insert(beam_2, Node2::new());
                    } */

                    if let Some(child1) = tree.get(&beam_1) {
                        end_count += child1.gather_children(&tree) as u32;
                    } else {
                        panic!("");
                    }
                    if let Some(child2) = tree.get(&beam_2) {
                        end_count += child2.gather_children(&tree) as u32;
                    } else {
                        panic!("");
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
    } */

    println!("tree len: {}", tree.len());
    let mut debug_map = map.clone();
    {
        let branches = {
            let root = tree.get_mut(&(start_x, start_y)).unwrap();
            root.val += 1;
            root.branches.clone()
        };
        for child in &branches {
            let child = tree.get_mut(child).unwrap();
            child.val = 1;
        }
    }
    //.gather_children(&tree, &mut debug_map, 1,0) as u32;

    //print_map(&debug_map);

    let end_count = tree
        .values()
        .into_iter()
        .filter_map(|node| {
            if node.branches.len() == 0 {
                Some(node.val)
            } else {
                None
            }
        })
        .sum();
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

#[derive(Debug)]
pub struct Node {
    coord: (usize, usize),
    branches: Vec<(usize, usize)>,
    val: u32,
}

impl Node {
    pub fn new(coord: (usize, usize)) -> Self {
        Self {
            coord,
            branches: Vec::new(),
            val: 0,
        }
    }

    /*     pub fn gather_children(
        &self,
        map: &HashMap<(usize, usize), Node>,
        debug_map: &mut Vec<Vec<char>>,
        x: u32,
        x_2: u32,
    ) -> u32 {
        /*         println!("coord: {},{}", self.coord.0, self.coord.1);

        if debug_map[self.coord.1][self.coord.0] == '|' {
            debug_map[self.coord.1][self.coord.0] = '*';
        } else {
            debug_map[self.coord.1][self.coord.0] = '|';
        }
        print_map(&debug_map); */

        if self.branches.len() != 0 {
            let count = self
                .branches
                .iter()
                .map(|child| map.get(child).unwrap().gather_children(map, debug_map, x))
                .sum::<u32>();

            println!("count: {}", count);
            count
        } else {
            0
        }
    } */
    pub fn gather_children(
        &mut self,
        map: &mut HashMap<(usize, usize), Node>,
        debug_map: &mut Vec<Vec<char>>,
        x: u32,
    ) {
        self.val = x;
        /*         println!("coord: {},{}", self.coord.0, self.coord.1);

        if debug_map[self.coord.1][self.coord.0] == '|' {
            debug_map[self.coord.1][self.coord.0] = '*';
        } else {
            debug_map[self.coord.1][self.coord.0] = '|';
        }
        print_map(&debug_map); */

        if self.branches.len() != 0 {
            self.branches
                .iter()
                .for_each(|child| map.get_mut(child).unwrap().gather_children(map, debug_map, x + 1));
        }
    }
}

//example:
//22 splitters
//21 unique beams
//40 timelines
 */

pub fn solution(input: String) -> u64 {
    let line_len = input.lines().last().unwrap().len();
    let data = input
        .lines()
        .filter(|line| !line.chars().all(|b| b == '.'))
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut paths = vec![0; line_len];
    paths[data[0].iter().position(|&b| b == 'S').unwrap()] = 1;

    for row in data[1..].iter() {
        for i in 0..paths.len() {
            if row[i] == '^' {
                let count = paths[i];
                paths[i] = 0;
                paths[i - 1] += count;
                paths[i + 1] += count;
            }
        }
    }

    paths.iter().sum()
}
