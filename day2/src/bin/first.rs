use std::fs;
use std::collections::HashMap;

const FILE_PATH: &str = &"input.txt";

fn main() {
    let contents = fs::read_to_string(FILE_PATH)
        .expect("Unable to read file");
    
    let input = contents.lines()
        .collect::<Vec<_>>()[0];

    let indices: HashMap<char, u32> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let mut total_dist: u32 = 0;
    let mut last_char = 'r';
    for c in input.chars() {
        total_dist += dist_between(last_char, c, &indices);
        last_char = c;
    }
    println!("Total: {total_dist}");
    
}

fn dist_between(src: char, dest: char, indices: &HashMap<char, u32>) -> u32 {
    let num_chars: u32 = indices.len() as u32;
    if src == dest {
        return num_chars
    }
    else {
        return sub_mod(*indices.get(&dest).expect("Char not in hashmap"), *indices.get(&src).expect("Char not in hashmap"), num_chars)
    }
}

fn sub_mod(lhs: u32, rhs: u32, num_chars: u32) -> u32 {
    if lhs > rhs {
        return lhs - rhs
    }
    else {
        return (lhs + num_chars) - rhs
    }
}
