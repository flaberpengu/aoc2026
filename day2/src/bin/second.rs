use std::collections::HashMap;
use std::fs;

const FILE_PATH: &str = &"input.txt";

const LETTERS_SORTED_ORDER: &str = &"oygbvr";

fn main() {
    let contents = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let input = contents.lines().collect::<Vec<_>>()[0];

    let indices: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let ordered_string = reorder_string(input);
    let mut total_dist: u32 = 0;
    let mut last_char = 'r';
    for c in ordered_string.chars() {
        total_dist += dist_between(last_char, c, &indices);
        last_char = c;
    }
    println!("Total: {total_dist}");
}

fn reorder_string(original_string: &str) -> String {
    let mut char_totals: HashMap<char, usize> = HashMap::new();

    for c in original_string.chars() {
        let mut tmp_total = 0;
        if char_totals.contains_key(&c) {
            tmp_total = char_totals[&c];
        }
        char_totals.insert(c, tmp_total + 1);
    }

    let mut ordered_string: String = "".to_string();
    for letter in LETTERS_SORTED_ORDER.chars().rev() {
        if char_totals.contains_key(&letter) {
            ordered_string = format!(
                "{ordered_string}{}",
                format!("{letter}").repeat(char_totals[&letter])
            );
        }
    }

    return ordered_string;
}

fn dist_between(src: char, dest: char, indices: &HashMap<char, u32>) -> u32 {
    let num_chars: u32 = indices.len() as u32;
    if src == dest {
        return num_chars;
    } else {
        return sub_mod(
            *indices.get(&dest).expect("Char not in hashmap"),
            *indices.get(&src).expect("Char not in hashmap"),
            num_chars,
        );
    }
}

fn sub_mod(lhs: u32, rhs: u32, num_chars: u32) -> u32 {
    if lhs > rhs {
        return lhs - rhs;
    } else {
        return (lhs + num_chars) - rhs;
    }
}
