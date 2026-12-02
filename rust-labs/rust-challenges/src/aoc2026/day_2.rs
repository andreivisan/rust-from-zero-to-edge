const INVALID: u8 = u8::MAX;

const COLOR_LUT: [u8; 256] = {
    let mut table = [INVALID; 256];
    table[b'r' as usize] = 0;
    table[b'o' as usize] = 1;
    table[b'y' as usize] = 2;
    table[b'g' as usize] = 3;
    table[b'b' as usize] = 4;
    table[b'v' as usize] = 5;
    table
};

pub fn calculate_distance(contents: &str) -> usize {
    let mut wraps = 0;
    let mut curr = 0;
    for byt in contents.trim().bytes() {
        let next = COLOR_LUT[byt as usize];
        assert_ne!(next, INVALID, "Unexpected byte: {:?}", byt as char);
        wraps += usize::from(next <= curr);
        curr = next;
    }
    wraps * 6 + usize::from(curr)
}

pub fn optimise_max_distance(contents: &str) -> usize {
    let mut wraps = 0;
    let n = contents.trim().len();
    if n == 0 { return 0; }

    if all_rs(contents) { wraps = n; }
    else { wraps = n - 1; }
    let last_index = min_non_zero(contents);
    wraps * 6 + last_index
}

fn all_rs(contents: &str) -> bool {
    for byt in contents.trim().bytes() {
        let next = COLOR_LUT[byt as usize];
        assert_ne!(next, INVALID, "Unexpected byte: {:?}", byt as char);
        if next != 0 { return false; }
    }
    true
}

fn min_non_zero(contents: &str) -> usize {
    let mut min = 6;
    for byt in contents.trim().bytes() {
        let next = COLOR_LUT[byt as usize];
        assert_ne!(next, INVALID, "Unexpected byte: {:?}", byt as char);
        if next == 1 { return 1; }
        if next > 0 && next < min { min = next; }
    }
    min as usize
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

    #[test]
    fn test_optimise_max_distance() {
        assert_eq!(33, optimise_max_distance("vrvbvg"));
        assert_eq!(55, optimise_max_distance("groovyyoyo"));
        assert_eq!(103, optimise_max_distance("roygbvroygbvroygbv"));
    }

    #[test]
    fn test_optimise_max_distance_print() {
        let file_path = Path::new(DIR_PATH).join("day2_input2.txt");
        let contents = fs::read_to_string(file_path).expect("Failed to open input file");
        println!("Optimised max distance: {}", optimise_max_distance(&contents));
    }
}
