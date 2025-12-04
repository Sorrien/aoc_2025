use std::collections::HashSet;

pub fn solution(input: String) -> u128 {
    let can_keep = 12;
    input
        .lines()
        .map(|line| {
            let mut skipped = HashSet::new();

            let mut can_skip = line.len() - can_keep;

            let integers = (0..line.len())
                .map(|i| line.get(i..i + 1).unwrap().parse::<u8>().unwrap())
                .collect::<Vec<_>>();

            let mut i = 0;
            'outer: while can_skip > 0 && i < integers.len() - 1 {
                let mut j = i + 1;

                while j - i <= can_skip && j < integers.len() {
                    if integers[i] < integers[j] {
                        can_skip -= j - i;
                        for x in i..j {
                            skipped.insert(x);
                        }
                        i = j;
                        continue 'outer;
                    } else {
                        j += 1;
                    }
                }

                i += 1;
            }
            let mut str = String::new();

            for i in 0..integers.len() {
                if !skipped.contains(&i) {
                    str.push_str(&integers[i].to_string());
                }
            }

            let str = &str[0..can_keep];

            assert_eq!(str.len(), can_keep);

            str.parse::<u128>().unwrap()
        })
        .sum()
}
