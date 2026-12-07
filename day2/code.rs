use std::{fs,collections::HashMap};

fn main(){
    let file_path = "data.txt";
    let data: String = fs::read_to_string(file_path)
        .expect("Cannot read the file")
        .trim()
        .to_string();
    println!("{data}");
    let values = HashMap::from([
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
        ('r', 6),
    ]);

    let mut count = HashMap::new();
    for element in data.chars(){
        *count.entry(element).or_insert(0) += 1;
    }

    let mut sortedOrder: Vec<_> = count.into_iter().collect();

    sortedOrder.sort_by(|a,b| {
        let tempa = *values.get(&a.0).unwrap();
        let tempb = *values.get(&b.0).unwrap();

        tempb.cmp(&tempa)
    });

    let mut new_data = String::new();
    for (key, value) in &sortedOrder{
        println!("{key}:{value}");
        new_data.push_str(&key.to_string().repeat(*value as usize));
    }



    let mut current : i32 = 0;
    let mut ans : i32 = 0;
    for element in new_data.chars(){
        let temp = *values.get(&element).unwrap();

        if temp > current {
            ans += temp - current;
        }
        else if temp <= current {
            ans += temp + 6 - current;
        }
        current = temp;
        println!("{ans}");
    }
}
