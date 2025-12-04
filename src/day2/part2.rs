pub fn solution(input: String) -> u64 {
    input
        .split(',')
        .into_iter()
        .map(|str| {
            let mut map = str
                .split('-')
                .map(|x| x.parse::<u64>().expect("int parse failed!"));
            let first = map.next().unwrap();
            let second = map.next().unwrap();

            (first..=second)
                .filter_map(|x| {
                    let x_str = x.to_string();
                    for check_length in 1..=x_str.len() / 2 {
                        let mut start_index = 0;

                        let expected_match_count = x_str.len() % check_length;

                        if expected_match_count != 0 {
                            continue;
                        }
                        while start_index + check_length <= (x_str.len() / 2) {
                            let pattern_string = &x_str[0..start_index + check_length];

                            let mut check_index = start_index + check_length;

                            let mut passes = true;
                            while check_index + check_length <= x_str.len() {
                                let check_string = &x_str[check_index..check_index + check_length];

                                if pattern_string != check_string {
                                    passes = false;
                                    break;
                                }
                                check_index += check_length;
                            }

                            if passes {
                                return Some(x);
                            }

                            start_index += check_length;
                        }
                    }

                    return None;
                })
                .sum::<u64>()
        })
        .sum()
}
