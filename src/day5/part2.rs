pub fn solution(input: String) -> u64 {
    let mut count = 0;
    let mut ranges = Vec::new();
    let lines = input.lines();

    for line in lines {
        if line == "" {
            break;
        }

        let mut split = line.split('-');

        let start = split.next().unwrap().parse::<u64>().unwrap();
        let end = split.next().unwrap().parse::<u64>().unwrap();

        ranges.push((start, end));
    }

    ranges.sort_by(|(a, c), (b, d)| if a == b { c.cmp(d) } else { a.cmp(b) });

    let ranges = dedup_ranges(ranges);

    for (start, end) in ranges {
        count += end - start + 1;
    }

    count
}
/*
pub fn dedup_ranges(ranges: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    let mut ranges_2: Vec<(u64, u64)> = vec![];

    for i in 0..ranges.len() {
        let mut found = false;
        for j in 0..ranges_2.len() {
            if ranges_2[j].0 <= ranges[i].0
                && ranges_2[j].1 <= ranges[i].1
                && ranges_2[j].1 >= ranges[i].0
            {
                ranges_2[j].1 = ranges[i].1;
                found = true;
            } else if ranges_2[j].0 >= ranges[i].0
                && ranges_2[j].1 >= ranges[i].1
                && ranges_2[j].1 <= ranges[i].0
            {
                ranges_2[j].0 = ranges[i].0;
                found = true;
            } else if ranges_2[j].0 <= ranges[i].0 && ranges_2[j].1 >= ranges[i].1 {
                found = true;
            }
        }
        if !found {
            ranges_2.push(ranges[i]);
        }
    }

    ranges_2
} */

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
