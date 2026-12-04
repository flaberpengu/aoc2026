use std::fs;

fn main() {
    let file_path = "input.txt";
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
    // Don't check bottom row as square cannot be below
    for i in 0..(map.len() - 1) {
        // Don't check final column as square cannot be to right
        for j in 0..(map[i].len() - 1) {
            if map[i][j] {
                for k in i + 1..map.len() {
                    for l in 0..=j {
                        if map[k][l] {
                            let x_dist = j - l;
                            let y_dist = k - i;
                            if (i + x_dist < map.len())
                                && (j + y_dist < map[i].len())
                                && (k + x_dist < map.len())
                                && (l + y_dist < map[k].len())
                                && map[i + x_dist][j + y_dist]
                                && map[k + x_dist][l + y_dist]
                            {
                                squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    println!("Total squares: {squares}");
}
