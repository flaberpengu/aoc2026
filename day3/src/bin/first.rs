use std::fs;

fn main() {
    let file_path = format!("input.txt");
    let contents = fs::read_to_string(file_path).expect("Unable to read file");

    let mut map: Vec<Vec<bool>> = vec![]; // true = tree; false = ground
    for (i, line) in contents.lines().enumerate() {
        map.push(vec![false; line.len()]);
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                map[i][j] = true;
            }
        }
    }

    let mut squares: u32 = 0;
    for i in 0..(map.len()-1) {             // Don't check bottom row as square cannot be below
        for j in 0..(map[i].len()-1) {      // Don't check final column as square cannot be to right
            if map[i][j] {
                for k in i+1..map.len() {
                    if map[k][j] {
                        let dist = k - i;
                        if (j + dist < map[i].len()) && map[i][j + dist] && map[k][j + dist] {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Total squares: {squares}");
}
