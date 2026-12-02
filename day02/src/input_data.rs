use std::fs::File;
use std::io::Read;

pub fn read_input_from_file(file_path: &str) -> Result<Vec<u32>, std::io::Error> {
    let mut fp = File::open(file_path)?;
    let mut data = String::new();
    fp.read_to_string(&mut data)?;

    let mut result: Vec<u32> = vec![];
    data.split("\n").for_each(|s| result.push(s.parse::<u32>().unwrap()));

    Ok(result)
}