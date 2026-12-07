use std::{fs, collections::HashMap};

fn traverse(node: &str, commands: &HashMap<String, Vec<String>>) -> (i64, i64) {
    println!("{node}");
    let command = commands.get(node).unwrap();
    if command[1] == "at"{
        let numbers: Vec<_> = command[2].split(',')
            .map(|x| x.parse::<i64>().unwrap())
            .collect();
        return (numbers[0], numbers[1]);
    }
    else if command[2] == "from" {
        let (x, y) = traverse(&command[3], commands);
        let numbers : Vec<_> = command[1].split(',')
            .map(|x| x.parse::<i64>().unwrap())
            .collect();
        return (x + numbers[0], y + numbers[1]);
    }
    else{
        let (x2, y2) = traverse(&command[4], commands);
        let (x1, y1) = traverse(&command[2], commands);

        return ((x1 + x2)/2 ,(y1 + y2)/2);
    }
}
fn main(){
    let content: Vec<Vec<String>> = fs::read_to_string("data.txt")
        .expect("Cannot read")
        .lines()
        .map(|line| line.split_whitespace().map(String::from).collect())
        .collect();

    println!("{:?}", content);

    let mut commands : HashMap<String, Vec<String>> = HashMap::new();

    for line in content {
        commands.insert(line[0].clone(), line[1..].to_vec());
    }

    let (x, y) = traverse("X", &commands);
    println!("{},{}", x, y);
}
