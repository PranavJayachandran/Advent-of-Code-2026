use std::{fs};
use std::collections::HashMap;

fn main(){
    println!("starting");
    let file_path = "data.txt";
    let content : Vec<i32> = fs::read_to_string(file_path)
        .expect("Can read the file")
        .lines()
        .map(|s| {
            s.parse().unwrap()
        })
        .collect();

    let mut count = HashMap::new();
    let mut max_value = 0;
    for val in content{
        let temp = count.entry(val).or_insert(0);
        *temp += 1;
    }

    let mut freq : Vec<_> = count.into_iter().collect();
    freq.sort_by(|a,b| a.1.cmp(&b.1));
    let top3: i32 = freq.iter()
        .take(3)
        .map(|(val, _)| *val)
        .product();

    println!("{:?}", top3);
}
