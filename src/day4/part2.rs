use std::collections::HashSet;

pub fn solution(input: String) -> u64 {
    let mut map = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut count = 0;
    let mut rolls_to_remove = HashSet::new();

    loop {
        for y in 0..map.len() {
            for x in 0..map[y].len() {
                if map[y][x] == '@' {
                    let mut empty_spaces_count = 0;

                    let x_r = x as i32;
                    let y_r = y as i32;
                    'outer: for x_check in x_r - 1..=x_r + 1 {
                        for y_check in y_r - 1..=y_r + 1 {
                            let mut is_empty = false;

                            if x_check >= 0
                                && x_check < map[y].len() as i32
                                && y_check >= 0
                                && y_check < map.len() as i32
                            {
                                if map[y_check as usize][x_check as usize] == '.' {
                                    is_empty = true;
                                }
                            } else {
                                is_empty = true;
                            }

                            if is_empty {
                                empty_spaces_count += 1;

                                if empty_spaces_count == 5 {
                                    map[y][x] = '.';
                                    rolls_to_remove.insert((x as usize, y as usize));
                                    count += 1;
                                    break 'outer;
                                }
                            }
                        }
                    }
                }
            }
        }

        if rolls_to_remove.len() > 0 {
            for (x, y) in &rolls_to_remove {
                map[*y][*x] = '.';
            }
            rolls_to_remove.clear();
        } else {
            break;
        }
    }

    count
}