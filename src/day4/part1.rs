pub fn solution(input: String) -> u64 {
    let map = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut count = 0;

    for y in 0..map.len() {
        let row = &map[y];

        for x in 0..row.len() {
            if map[y][x] == '@' {
                let mut empty_spaces_count = 0;

                let x = x as i32;
                let y = y as i32;
                'outer: for x_check in x - 1..=x + 1 {
                    for y_check in y - 1..=y + 1 {
                        let mut is_empty = false;

                        if x_check >= 0
                            && x_check < row.len() as i32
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
                                count += 1;
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
    }

    count
}
