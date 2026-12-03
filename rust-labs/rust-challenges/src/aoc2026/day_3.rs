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
                if row[c + s] == b'#' && grid[r + s][c] == b'#' && grid[r + s][c + s] == b'#' {
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn count_rotated_squares(contents: &str) -> usize {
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
            let max_dr = c.min(rows - r - 1);
            for dr in 0..=max_dr {
                let max_dc = (cols - c - 1).min(rows - 1 - r - dr);
                for dc in 1..=max_dc {
                    if grid[r + dr][c + dc] == b'#'
                        && grid[r + dc][c - dr] == b'#'
                        && grid[r + dr + dc][c + dc - dr] == b'#'
                    {
                        count += 1;
                    }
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

    #[test]
    fn test_count_rotated_squares() {
        let contents = read_file_content("day3_test_input2.txt");
        assert_eq!(1, count_rotated_squares(&contents));

        let contents = read_file_content("day3_test_input3.txt");
        assert_eq!(5, count_rotated_squares(&contents));

        let contents = read_file_content("day3_test_input4.txt");
        assert_eq!(6, count_rotated_squares(&contents));

        let contents = read_file_content("day3_test_input5.txt");
        assert_eq!(196, count_rotated_squares(&contents));
    }

    #[test]
    fn test_print_count_rotated_squares() {
        let contents = read_file_content("day3_input1.txt");
        println!(
            "Total rotated squares: {}",
            count_rotated_squares(&contents)
        );
    }
}
