pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::day1;
    use crate::day2;
    use crate::day3;
    use crate::day4;
    use crate::day5;
    use crate::day6;
    use crate::day7;

    #[test]
    fn day1_part1_ex() {
        let input_string =
            fs::read_to_string("inputs/day1_ex.txt").expect("failed to load input file");

        let result = day1::part1::solution(input_string);
        assert_eq!(result, 3);
    }

    #[test]
    fn day1_part1() {
        let input_string =
            fs::read_to_string("inputs/day1.txt").expect("failed to load input file");

        let result = day1::part1::solution(input_string);
        assert_eq!(result, 1182);
        assert_ne!(result, 67);
        //println!("result: {}", result);
    }

    #[test]
    fn day1_part2_ex() {
        let input_string =
            fs::read_to_string("inputs/day1_ex.txt").expect("failed to load input file");

        let result = day1::part2::solution(input_string);
        assert_eq!(result, 6);
    }
    /*
    #[test]
    fn day1_part2_ex_1() {
        let (result, rot) = day1::part2::turn_dial(false, 68, 50);
        assert_eq!(result, 82);
        assert_eq!(rot, 1);
    }

    #[test]
    fn day1_part2_ex_2() {
        let (result, rot) = day1::part2::turn_dial(false, 30, 82);
        assert_eq!(result, 52);
        assert_eq!(rot, 0);
    }

    #[test]
    fn day1_part2_ex_3() {
        let (result, rot) = day1::part2::turn_dial(true, 48, 52);
        assert_eq!(result, 0);
        assert_eq!(rot, 1);
    }

    #[test]
    fn day1_part2_ex_4() {
        let (result, rot) = day1::part2::turn_dial(false, 5, 0);
        assert_eq!(result, 95);
        assert_eq!(rot, 0);
    }

    #[test]
    fn day1_part2_ex_5() {
        let (result, rot) = day1::part2::turn_dial(true, 60, 95);
        assert_eq!(result, 55);
        assert_eq!(rot, 1);
    }

    #[test]
    fn day1_part2_ex_6() {
        let (result, rot) = day1::part2::turn_dial(false, 55, 55);
        assert_eq!(result, 0);
        assert_eq!(rot, 1);
    }

    #[test]
    fn day1_part2_ex_7() {
        let (result, rot) = day1::part2::turn_dial(false, 1, 0);
        assert_eq!(result, 99);
        assert_eq!(rot, 0);
    }

    #[test]
    fn day1_part2_ex_8() {
        let (result, rot) = day1::part2::turn_dial(false, 99, 99);
        assert_eq!(result, 0);
        assert_eq!(rot, 1);
    }

    #[test]
    fn day1_part2_ex_9() {
        let (result, rot) = day1::part2::turn_dial(true, 14, 0);
        assert_eq!(result, 14);
        assert_eq!(rot, 0);
    }

    #[test]
    fn day1_part2_ex_10() {
        let (result, rot) = day1::part2::turn_dial(false, 82, 14);
        assert_eq!(result, 32);
        assert_eq!(rot, 1);
    }

    #[test]
    fn day1_part2_1000() {
        let (result, rot) = day1::part2::turn_dial(true, 1000, 50);
        assert_eq!(result, 50);
        assert_eq!(rot, 10);
    } */

    #[test]
    fn day1_part2() {
        let input_string =
            fs::read_to_string("inputs/day1.txt").expect("failed to load input file");

        let result = day1::part2::solution(input_string);
        //println!("result: {}", result);
        assert_eq!(result, 6907);
    }

    #[test]
    fn day2_part1_ex() {
        let input_string =
            fs::read_to_string("inputs/day2_ex.txt").expect("failed to load input file");

        let result = day2::part1::solution(input_string);
        //println!("result: {}", result);
        assert_eq!(result, 1227775554);
    }

    #[test]
    fn day2_part1() {
        let input_string =
            fs::read_to_string("inputs/day2.txt").expect("failed to load input file");

        let result = day2::part1::solution(input_string);
        assert_eq!(result, 19219508902);
        //println!("result: {}", result);
    }

    #[test]
    fn day2_part2_ex() {
        let input_string =
            fs::read_to_string("inputs/day2_ex.txt").expect("failed to load input file");

        let result = day2::part2::solution(input_string);
        //println!("result: {}", result);
        assert_eq!(result, 4174379265);
    }

    #[test]
    fn day2_part2() {
        let input_string =
            fs::read_to_string("inputs/day2.txt").expect("failed to load input file");

        let result = day2::part2::solution(input_string);
        assert_eq!(result, 27180728081);
        //println!("result: {}", result);
    }

    #[test]
    fn day3_part1_ex() {
        let input_string =
            fs::read_to_string("inputs/day3_ex.txt").expect("failed to load input file");

        let result = day3::part1::solution(input_string);
        //println!("result: {}", result);
        assert_eq!(result, 357);
    }

    #[test]
    fn day3_part1() {
        let input_string =
            fs::read_to_string("inputs/day3.txt").expect("failed to load input file");

        let result = day3::part1::solution(input_string);
        //println!("result: {}", result);
        assert_eq!(result, 17263)
    }

    #[test]
    fn day3_part2_ex() {
        let input_string =
            fs::read_to_string("inputs/day3_ex.txt").expect("failed to load input file");

        let result = day3::part2::solution(input_string);
        //println!("result: {}", result);
        assert_eq!(result, 3121910778619);
    }

    #[test]
    fn day3_part2() {
        let input_string =
            fs::read_to_string("inputs/day3.txt").expect("failed to load input file");

        let result = day3::part2::solution(input_string);
        //println!("result: {}", result);
        assert_eq!(result, 170731717900423);
    }

    #[test]
    fn day4_part1_ex() {
        let input_string =
            fs::read_to_string("inputs/day4_ex.txt").expect("failed to load input file");

        let result = day4::part1::solution(input_string);
        assert_eq!(result, 13);
    }

    #[test]
    fn day4_part1() {
        let input_string =
            fs::read_to_string("inputs/day4.txt").expect("failed to load input file");

        let result = day4::part1::solution(input_string);
        assert_eq!(result, 1502);
    }

    #[test]
    fn day4_part2_ex() {
        let input_string =
            fs::read_to_string("inputs/day4_ex.txt").expect("failed to load input file");

        let result = day4::part2::solution(input_string);
        assert_eq!(result, 43);
    }

    #[test]
    fn day4_part2() {
        let input_string =
            fs::read_to_string("inputs/day4.txt").expect("failed to load input file");

        let result = day4::part2::solution(input_string);
        assert_eq!(result, 9083);
    }

    #[test]
    fn day5_part1_ex() {
        let input_string =
            fs::read_to_string("inputs/day5_ex.txt").expect("failed to load input file");

        let result = day5::part1::solution(input_string);
        assert_eq!(result, 3);
    }

    #[test]
    fn day5_part1() {
        let input_string =
            fs::read_to_string("inputs/day5.txt").expect("failed to load input file");

        let result = day5::part1::solution(input_string);
        assert_eq!(result, 607);
    }

    #[test]
    fn day5_part2_ex() {
        let input_string =
            fs::read_to_string("inputs/day5_ex.txt").expect("failed to load input file");

        let result = day5::part2::solution(input_string);
        assert_eq!(result, 14);
    }

    #[test]
    fn day5_part2() {
        let input_string =
            fs::read_to_string("inputs/day5.txt").expect("failed to load input file");

        let result = day5::part2::solution(input_string);
        assert_eq!(result, 342433357244012);
    }

    #[test]
    fn day6_part1_ex() {
        let input_string =
            fs::read_to_string("inputs/day6_ex.txt").expect("failed to load input file");

        let result = day6::part1::solution(input_string);
        assert_eq!(result, 4277556);
    }

    #[test]
    fn day6_part1() {
        let input_string =
            fs::read_to_string("inputs/day6.txt").expect("failed to load input file");

        let result = day6::part1::solution(input_string);
        assert_eq!(result, 5733696195703);
    }

    #[test]
    fn day6_part2_ex() {
        let input_string =
            fs::read_to_string("inputs/day6_ex.txt").expect("failed to load input file");

        let result = day6::part2::solution(input_string);
        assert_eq!(result, 3263827);
    }
    #[test]
    fn day6_part2() {
        let input_string =
            fs::read_to_string("inputs/day6.txt").expect("failed to load input file");

        let result = day6::part2::solution(input_string);
        assert_eq!(result, 10951882745757);
    }

    #[test]
    fn day7_part1_ex() {
        let input_string =
            fs::read_to_string("inputs/day7_ex.txt").expect("failed to load input file");

        let result = day7::part1::solution(input_string);
        assert_eq!(result, 21);
    }

    #[test]
    fn day7_part1() {
        let input_string =
            fs::read_to_string("inputs/day7.txt").expect("failed to load input file");

        let result = day7::part1::solution(input_string);
        assert_eq!(result, 1605);
    }

    #[test]
    fn day7_part2_ex() {
        let input_string =
            fs::read_to_string("inputs/day7_ex.txt").expect("failed to load input file");

        let result = day7::part2::solution(input_string);
        assert_eq!(result, 40);
    }

    #[test]
    fn day7_part2() {
        let input_string =
            fs::read_to_string("inputs/day7.txt").expect("failed to load input file");

        let result = day7::part2::solution(input_string);
        assert_eq!(result, 29893386035180);  
    }
}
