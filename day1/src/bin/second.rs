use std::collections::HashMap;
use std::fs;

const FILE_PATH: &str = &"input.txt";

fn main() {
    let contents = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let mut ids: HashMap<u32, usize> = HashMap::new();

    for line in contents.lines().into_iter() {
        let key = line.parse::<u32>().expect("Failed to convert id to number");
        let mut total = 0;
        if ids.contains_key(&key) {
            total = ids[&key];
        }
        ids.insert(key, total + 1);
    }

    let mut freq_vec: Vec<(&u32, &usize)> = ids.iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(a.1));
    freq_vec.reverse();
    println!("Least frequent ids:\n");
    println!("{:10}|{:>10}", "id", "count");
    println!("{:-<10}|{:-<10}", "", "");
    println!("{:10}|{:10}", freq_vec[0].0, freq_vec[0].1);
    println!("{:10}|{:10}", freq_vec[1].0, freq_vec[1].1);
    println!("{:10}|{:10}", freq_vec[2].0, freq_vec[2].1);

    println!(
        "\n{:10}: {}",
        "Total",
        freq_vec[0].0 * freq_vec[1].0 * freq_vec[2].0
    );
}
