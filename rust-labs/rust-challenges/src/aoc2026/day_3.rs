pub fn count_squares(contents: &str) -> usize {
    let mut count = 0;
    let grid = parse_to_grid(contents);
    if grid.is_empty() {
        return 0;
    }

    let rows = grid.len();
    for r in 0..rows.saturating_sub(1) {
        let row = grid[r];
        let cols = row.len();
        for c in 0..cols.saturating_sub(1) {
            if row[c] != b'#' {
                continue;
            }
            let max_step = (rows - r - 1).min(cols - c - 1);
            for s in 1..=max_step {
                if row[c + s] == b'#'
                    && grid[r + s][c] == b'#'
                    && grid[r + s][c + s] == b'#'
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn parse_to_grid(contents: &str) -> Vec<&[u8]> {
    contents
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::as_bytes)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::aoc2026::read_file_content;

    use super::*;

    #[test]
    fn test_count_squares() {
        let contents = read_file_content("day3_test_input1.txt");
        assert_eq!(30, count_squares(&contents));
    }

    #[test]
    fn test_print_count_squares() {
        let contents = read_file_content("day3_input1.txt");
        println!("Total squares: {}", count_squares(&contents));
    }
}
