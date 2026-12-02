fn color_to_index(ch: char) -> usize {
    match ch {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected char: {ch:?}"),
    }
}

pub fn calculate_distance(contents: &str) -> usize {
    let mut d: usize = 0;
    let mut curr: usize = 0;
    for ch in contents.trim().chars() {
        let fetched = color_to_index(ch);
        if fetched > curr { d += fetched - curr; }
        else { d += (6 + fetched) - curr; }
        curr = fetched;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};
    use crate::aoc2026::DIR_PATH;

    #[test]
    fn test_calculate_distance() {
        assert_eq!(11, calculate_distance("roygbv"));
        assert_eq!(30, calculate_distance("vbgyor"));
        assert_eq!(35, calculate_distance("vvvvvv"));
    }

    #[test]
    fn test_calculate_distance_print() {
        let file_path = Path::new(DIR_PATH).join("day2_input2.txt");
        let contents = fs::read_to_string(file_path).expect("Failed to open input file");
        println!("Total distance: {}", calculate_distance(&contents));
    }
}
