pub fn solution(input: String) -> u64 {
    let mut count = 0;
    let mut ranges = Vec::new();
    let lines = input.lines();

    let mut ingredients = Vec::new();
    let mut ingredients_mode = false;

    for line in lines {
        if line == "" {
            ingredients_mode = true;
            continue;
        }

        if ingredients_mode {
            let ingredient = line.parse::<u64>().unwrap();
            ingredients.push(ingredient);
        } else {
            let mut split = line.split('-');

            let start = split.next().unwrap().parse::<u64>().unwrap();
            let end = split.next().unwrap().parse::<u64>().unwrap();

            ranges.push((start, end));
        }
    }

    ranges.sort_by(|(a, c), (b, d)| if a == b { c.cmp(d) } else { a.cmp(b) });

    let ranges = dedup_ranges(ranges);

    for ingredient in ingredients {
        for (start, end) in &ranges {
            if ingredient >= *start && ingredient <= *end {
                count += 1;
                break;
            }
        }
    }
    count
}

pub fn dedup_ranges(ranges: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    let mut ranges_2: Vec<(u64, u64)> = vec![];
    let mut i = 0;

    'outer: while i < ranges.len() {
        let mut j = i + 1;
        let mut new_start = ranges[i].0;
        let mut new_end = ranges[i].1;
        while j < ranges.len() {
            if new_start <= ranges[j].0 && new_end <= ranges[j].1 && new_end >= ranges[j].0 {
                new_end = ranges[j].1;
            } else if new_start >= ranges[j].0 && new_end >= ranges[j].1 && new_end <= ranges[j].0 {
                new_start = ranges[j].0;
            } else if !(new_start <= ranges[j].0 && new_end >= ranges[j].1) {
                i = j;
                ranges_2.push((new_start, new_end));
                continue 'outer;
            }
            if j == ranges.len() - 1 {
                ranges_2.push((new_start, new_end));
                break 'outer;
            }
            j += 1;
        }
        ranges_2.push((new_start, new_end));

        i += 1;
    }

    ranges_2
}
