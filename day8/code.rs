use std::fs;

fn f(start: i64, length: i64) -> i64{

    // println!("{} : {}", start, length);
    if start >= length{
        return length;
    }

    let mut n = ((length - start)*2).isqrt();
    if n * (n + 1) < ((length - start) * 2){
        n += 1;
    }
    let total_size = start + (n * (n + 1))/2;
    let index = total_size - length;
    return f(start, n + index);
}

fn main(){
    let content = fs::read_to_string("data.txt")
        .expect("Reading from file");

    let lines : Vec<_> = content.lines().collect();


    let mut seed = lines
        .get(0)
        .unwrap()
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .to_string();
    fn parse_value(line: &str) -> i64 {
        line.split_once(':')
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap()
    }

    let start = parse_value(lines[1]);
    let length = parse_value(lines[2]);

    let mut ans = String::new();
    for i in start..(start + length){
        let val: i64 = f(seed.len() as i64, i);
        ans.push(seed.chars().nth((val - 1) as usize).unwrap());
    }

    println!("{}", ans);
}
