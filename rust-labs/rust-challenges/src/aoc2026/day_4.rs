pub fn min_print(contents: &str) -> usize {
    let mut sum = 0;
    for line in contents.lines() {
        let mut p = 1;
        let bytes = line.trim().as_bytes();
        if bytes.is_empty() {
            continue;
        }
        while p < bytes.len() && !is_valid_p(bytes, p) {
            p += 1
        }
        sum += p;
    }
    sum
}

pub fn min_print_one_line(contents: &str) -> usize {
    let barcode = concat_by_new_line(contents);
    let mut p = 1;
    let bytes = barcode.as_bytes();
    while p < bytes.len() && !is_valid_p(bytes, p) {
        p += 1
    }
    p
}

fn concat_by_new_line(contents: &str) -> String {
    let mut one_line = String::with_capacity(contents.len());
    for line in contents.lines() {
        one_line.push_str(line.trim());
    }
    one_line
}

fn is_valid_p(bytes: &[u8], p: usize) -> bool {
    for slot in 0..p {
        let mut expected: Option<u8> = None;
        for &byt in bytes[slot..].iter().step_by(p) {
            if byt == b'?' {
                continue;
            }
            if let Some(prev) = expected {
                if byt != prev {
                    return false;
                }
            } else {
                expected = Some(byt);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use crate::aoc2026::read_file_content;

    use super::*;

    #[test]
    fn test_min_print() {
        let contents = read_file_content("day4_test_input1.txt");
        assert_eq!(16, min_print(&contents));
    }

    #[test]
    fn test_print_min_print() {
        let contents = read_file_content("day4_input1.txt");
        println!("Min P = {}", min_print(&contents));
    }

    #[test]
    fn test_min_print_one_line() {
        assert_eq!(
            16,
            min_print_one_line(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            )
        );
    }

    #[test]
    fn test_print_min_print_one_line() {
        let contents = read_file_content("day4_input1.txt");
        println!("Min P one line = {}", min_print_one_line(&contents));
    }
}
