pub fn solution(input: String) -> u64 {
    let last = input.lines().last().unwrap();
    let operators = last.split(" ").filter(|str| *str != "").collect::<Vec<_>>();

    let mut columns = operators
        .iter()
        .map(|operator| match *operator {
            "+" => 0,
            "*" => 1,
            _ => panic!("forgot one"),
        })
        .collect::<Vec<_>>();
    for line in input.lines() {
        for (i, x) in line.split(" ").filter(|str| *str != "").enumerate() {
            if let Ok(x) = x.parse::<u64>() {
                match operators[i] {
                    "+" => columns[i] += x,
                    "*" => columns[i] *= x,
                    _ => panic!("forgot one"),
                }
            }
        }
    }

    columns.iter().sum()
}
