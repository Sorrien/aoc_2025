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

                    if x_str[0..x_str.len() / 2] == x_str[x_str.len() / 2..] {
                        Some(x)
                    } else {
                        None
                    }
                })
                .sum::<u64>()
        })
        .sum()
}
