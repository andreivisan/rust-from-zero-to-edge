use std::{
    collections::HashMap,
    fs,
    path::Path,
};

use crate::aoc2026::DIR_PATH;

fn sorted_id_counts(file_path: &str) -> Vec<(u64, usize)> {
    let contents = fs::read_to_string(Path::new(DIR_PATH).join(file_path)).expect("Failed to read input file");
    let mut counts = HashMap::new();
    for line in contents.split_whitespace() {
        let id: u64 = line.parse().expect("valid u64");
        *counts.entry(id).or_default() += 1;
    }
    let mut entries: Vec<(u64, usize)> = counts.into_iter().collect();
    entries.sort_unstable_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))
    });
    entries
}

pub fn three_most_common_ids(file_path: &str) -> u64 {
    let entries = sorted_id_counts(file_path);
    let prod = entries
        .into_iter()
        .take(3)
        .map(|(k, _)| k)
        .product::<u64>();
    prod
}  

pub fn three_least_common_ids(file_path: &str) -> u64 {
    let entries = sorted_id_counts(file_path);
    let prod = entries
        .into_iter()
        .rev()
        .take(3)
        .map(|(k, _)| k)
        .product::<u64>();
    prod
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_three_most_common_ids() {
        assert_eq!(three_most_common_ids("day1_test_input1.txt"), 186276);
        println!("Most common ids prod: {}", three_most_common_ids("day1_input1.txt"));
    }

    #[test]
    fn test_three_least_common_ids() {
        assert_eq!(three_least_common_ids("day1_test_input1.txt"), 193050);
        println!("Most common ids prod: {}", three_least_common_ids("day1_input1.txt"));
    }
}
