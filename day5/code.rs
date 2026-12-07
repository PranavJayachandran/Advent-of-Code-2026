use std::fs;
use std::collections::HashSet;

fn operation(start_value: i64, command: &str) -> i64 {
    match command.as_bytes().get(1) {
        Some(b'*') => {
            let mult: i64 = command[2..command.len() - 1]
                .parse()
                .expect("Convert");
            start_value * mult
        }

        Some(b'/') => {
            let div: i64 = command[2..command.len() - 1]
                .parse()
                .expect("Convert");
            start_value / div
        }

        Some(b'o') => {
            format!("{:o}", start_value)
                .parse()
                .expect("Convert")
        }

        Some(b'b') => start_value / 10,

        _ => {
            let bytes = command.as_bytes();
            let mut first = 0i64;
            let mut second = 0i64;
            let mut i = 1;

            while i < bytes.len() && bytes[i] != b'-' {
                if bytes[i] == b']'{
                    i += 1;
                    continue;
                }
                first = first * 10 + (bytes[i] - b'0') as i64;
                i += 1;
            }
            if i == bytes.len() {
               return start_value * 10 + first;
            }

            i += 2;

            while bytes[i] != b']' {
                second = second * 10 + (bytes[i] - b'0') as i64;
                i += 1;
            }

            let mut digits: Vec<char> =
                start_value.to_string().chars().collect();

            for digit in digits.iter_mut() {
                if digit.to_digit(10) == Some(first as u32) {
                    *digit = char::from_digit(second as u32, 10)
                        .expect("Invalid digit");
                }
            }

            digits.iter().collect::<String>()
                .parse()
                .expect("Convert")
        }
    }
}

fn operate(
    start_value: i64,
    commands: &[&str],
    times: i32,
    ans: &mut HashSet<i64>
) {
    if start_value > 9999 {
        return;
    }

    println!("{start_value}");
    if start_value <= 0 && times != 3 {
        return;
    }

    if ans.contains(&start_value){
        return;
    }
    ans.insert(start_value);
    // if times == 0 {
    //     ans.insert(start_value);
    //     return;
    // }
    //
    // if times == 1{
    //     ans.insert(start_value);
    // }

    for command in commands {
        let value = operation(start_value, command);
        if value == start_value {
            continue;
        }
        operate(value, commands, times - 1, ans);
    }
}

fn main() {
    let content = fs::read_to_string("data.txt")
        .expect("Cannot read");

    let mut commands: Vec<&str> = content.trim().split_whitespace().collect();

    println!("{:?}", commands);

    let first_val = commands.iter()
        .min_by_key(|command| command.len())
        .expect("No commands")
        .to_string();

    let mut ans : HashSet<i64> = HashSet::new();
    let mut start_val = 0;
    operate(start_val, &commands, 3, &mut ans);
    let total : i64= ans.iter().sum();
    println!("{:?} : {}",ans, total);

}
