use std::fs;
fn main(){
    // let content : Vec<Vec<char>> = fs::read_to_string("data.txt")
    //     .expect("Cannot read")
    //     .lines()
    //     .map(|line| line.chars().collect())
    //     .collect();
    //
    

    let line: Vec<char> = fs::read_to_string("data.txt")
        .expect("Cannot read")
        .trim()
        .replace(['\n', '\r'], "")
        .chars()
        .collect();

    let mut ans = 0;
    // for line in content {
        for val in 1..=line.len(){
            let mut pos = true;
            for i in 0..val{
                let mut start = i;
                let mut character = '?';
                while start < line.len() {
                    if line[start] != '?'{
                        if character == '?' {
                            character = line[start];
                        }
                        else {
                            if character != line[start]{
                                pos = false;
                                break;
                            }
                        }
                    }
                    start += val;
                }
            }
            if pos{
                println!("{val}: {:?}", line);
                ans += val;
                break;
            }
        }
    // }
    println!("{ans}");
}
