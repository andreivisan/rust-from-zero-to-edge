use std::{fs, path::Path};

pub mod day_1;
pub mod day_2;
pub mod day_3;
pub mod day_4;

pub const DIR_PATH: &str = "src/aoc2026/";

pub fn read_file_content(filename: &str) -> String {
    let path = Path::new(DIR_PATH).join(filename);
    fs::read_to_string(path).expect("Unable to read file contents")
}
