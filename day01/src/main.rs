use std::collections::HashMap;
use std::iter::Map;

pub mod input_data;

fn get_data(file_path: &str) -> Option<Vec<u32>> {
    match input_data::read_input_from_file(file_path) {
        Ok(data) => {
            Some(data)
        },
        Err(err) => {
            eprintln!("Error reading input file: {}", err);
            None
        }
    }
}

fn main() {
    let mut dusty_shed: HashMap<u32, u32> = HashMap::new();

    if let Some(data) = get_data("/Users/felixeisenmenger/RustroverProjects/advent_of_code_2026/day01/input.prod.txt") {
        data.iter().for_each(
            |val| {
                if dusty_shed.contains_key(val) {
                    dusty_shed.insert(*val, dusty_shed.get(val).unwrap() + 1);
                } else { dusty_shed.insert(*val, 0); }
            });
    }

    let mut result_part_1: u128 = 0;
    let mut result_part_2: u128 = 0;

    // Part 1
    {
        let mut entries = dusty_shed.iter().collect::<Vec<(&u32, &u32)>>();
        entries.sort_by(|a, b| b.1.cmp(a.1));
        entries.truncate(3);
        entries.sort_by_key(|&(key, _)| *key);

        result_part_1 = entries.iter().map(|(val)| u128::from(*val.0)).product();

        println!("Part 1 Result: {}", result_part_1);
    }

    {
        let mut entries = dusty_shed.iter().collect::<Vec<(&u32, &u32)>>();
        entries.sort_by(|a, b| a.1.cmp(b.1));
        entries.truncate(3);
        entries.sort_by_key(|&(key, _)| *key);

        result_part_2 = entries.iter().map(|(val)| u128::from(*val.0)).product();
        println!("Part 2 Result: {}", result_part_2);
    }
}
