pub fn solution(input: String) -> u64 {
    input.lines().map(|line| {
        let mut max_int_first = 0;
        let mut max_int_first_index = 0;
        let mut max_int_second = 0;
        //let mut max_int_second_index = 0;

        for i in 0..line.len()-1 {
            let x = line.get(i..i+1).unwrap().parse::<u8>().unwrap();
            if x > max_int_first {
                max_int_first = x;
                max_int_first_index = i;
            }
        }

        for i in max_int_first_index+1..line.len() {
            let x = line.get(i..i+1).unwrap().parse::<u8>().unwrap();
            if x > max_int_second {
                max_int_second = x;
            }
        }

        ((max_int_first * 10) + max_int_second) as u64
    }).sum()
}
