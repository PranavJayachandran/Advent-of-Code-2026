use std::fs;

fn main(){
    let contents = fs::read_to_string("data.txt");
    let grid : Vec<Vec<char>> = contents
        .expect("couldnt")
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let n = grid.len();
    let m = grid[0].len();
    let mut ans = 0;
    println!("{n} {m}");
    for i in 0..n{
        for j in 0..m{
            for k in j+1..m{
                for l in i..n{
                    let diff1 = k - j;
                    let diff2 = l - i;

                    if (i + diff1) >=n || (l + diff1 >= n) || (j < diff2) || (k < diff2) {
                        continue;
                    } 
                    if grid[i][j] == '#' && grid[l][k] == '#' && grid[i + diff1][j-diff2] == '#' && grid[l + diff1][k-diff2] == '#'{
                        ans+=1;
                    }
                }
            }
        }
    }

    println!("{ans}");
}
