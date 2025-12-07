pub fn solution(input: String) -> u64 {
    let numbers_len = input.lines().count() - 1;

    let mut operators = vec![];
    let mut column_widths = vec![];

    let mut start_index = 0;
    let mut end_index = 0;
    for (i, c) in input.lines().last().unwrap().chars().enumerate() {
        if c != ' ' {
            operators.push(c.to_string());
            if end_index == 0 {
            } else {
                end_index = i;
                column_widths.push(end_index - start_index - 1);
                start_index = i;
            }
        }
        end_index += 1;
    }
    column_widths.push(end_index - start_index);

    assert_eq!(column_widths.len(), operators.len());

    let mut columns = operators
        .iter()
        .map(|operator| match operator.as_str() {
            "+" => 0,
            "*" => 1,
            _ => panic!("forgot one"),
        })
        .collect::<Vec<_>>();
    let mut column_strs = Vec::new();
    for column_width in &column_widths {
        column_strs.push(vec![String::new(); *column_width]);
    }
    for (i, line) in input.lines().into_iter().enumerate() {
        if i == numbers_len {
            continue;
        }
        let mut column_index = 0;
        let mut sub_column_index = 0;
        for c in line.chars() {
            if c.is_ascii_whitespace() {
                sub_column_index += 1;
            } else {
                column_strs[column_index][sub_column_index].push(c);
                sub_column_index += 1;
            }

            if sub_column_index > column_widths[column_index] {
                sub_column_index = 0;
                column_index += 1;
                if column_index >= operators.len() {
                    column_index = 0;
                }
            }
        }
    }

    for (i, column) in column_strs.iter().enumerate() {
        for str in column {
            let num = str.parse::<u64>().unwrap();
            match operators[i].as_str() {
                "+" => columns[i] += num,
                "*" => columns[i] *= num,
                _ => panic!("forgot one"),
            }
        }
    }

    columns.iter().sum()
}
