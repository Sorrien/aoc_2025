pub fn solution(input: String) -> u32 {
    let mut dial: i32 = 50;
    let mut hit_zero = 0;

    input.lines().for_each(|line| {
        let turn = (line[1..]).parse::<i16>().unwrap();

        dial = turn_dial(line.chars().next().unwrap() == 'R', turn as i32, dial);

        if dial == 0 {
            hit_zero += 1;
        }
    });

    hit_zero
}
const MAX: i32 = 100;

pub fn turn_dial(is_right: bool, turn: i32, dial: i32) -> i32 {
    let mut dial = dial;

    if is_right {
        dial += turn as i32;
    } else {
        dial -= turn as i32;
    }

    if dial > 99 {
        dial = dial % MAX;
    } else if dial < 0 {
        dial = (dial % MAX + MAX) % MAX;
    }

    dial
}
