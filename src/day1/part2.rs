pub fn solution(input: String) -> u32 {
    let mut dial: i32 = 50;
    let mut hit_zero = 0;

    input.lines().for_each(|line| {
        let turn = (line[1..]).parse::<i16>().unwrap();
        let (new_dial, x) = turn_dial(line.chars().next().unwrap() == 'R', turn as i32, dial);

        dial = new_dial;
        hit_zero += x;
    });

    hit_zero as u32
}

const MAX: i32 = 100;

pub fn turn_dial(is_right: bool, turn: i32, dial: i32) -> (i32, i32) {
    let mut new_dial = dial;
    let mut x = 0;
    if is_right {
        new_dial += turn as i32;
        x += new_dial / MAX;
        new_dial = new_dial % MAX;
    } else {
        new_dial -= turn as i32;
        let flipped = (MAX - dial) % MAX;
        x += (flipped + turn) / MAX;
        new_dial = (new_dial % MAX + MAX) % MAX;
    }

    (new_dial, x)
}
