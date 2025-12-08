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
