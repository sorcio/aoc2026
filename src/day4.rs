use aoc_runner_derive::aoc;
use aoc_utils::{AsciiUtils, example_tests, known_input_tests};

const UNKNOWN: u8 = b'?';

fn count_minimum(line: &[u8]) -> usize {
    for len in 1..=line.len() {
        let sequence = &line[..len];
        if sequence_match(sequence, &line[len..]) {
            return len;
        }
    }
    unreachable!()
}

fn sequence_match(sequence: &[u8], haystack: &[u8]) -> bool {
    for (i, c) in sequence.iter().copied().enumerate() {
        let mut assignment = c;
        for &x in haystack.iter().skip(i).step_by(sequence.len()) {
            match (assignment, x) {
                (_, UNKNOWN) => (),
                (UNKNOWN, x) => assignment = x,
                (x, y) if x == y => (),
                (_, _) => return false,
            }
        }
    }
    true
}

#[aoc(day4, part1)]
fn part1(input: &[u8]) -> usize {
    input.ascii_lines().map(count_minimum).sum()
}

#[aoc(day4, part2)]
fn part2(input: &[u8]) -> usize {
    let input: Vec<u8> = input.iter().copied().filter(|x| *x != b'\n').collect();
    count_minimum(&input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequence_match() {
        assert!(sequence_match(b"abc", b"abc"));
        assert!(sequence_match(b"a", b"aaaa"));
        assert!(sequence_match(b"ab", b"abab"));
        assert!(!sequence_match(b"a", b"abab"));
        assert!(sequence_match(b"a?", b"abab"));
        assert!(sequence_match(b"?r", b"?rv"));
    }

    #[test]
    fn test_count_minimum() {
        assert_eq!(count_minimum(b"rgbrgbrgbr"), 3);
        assert_eq!(count_minimum(b"?rv"), 2);
        assert_eq!(count_minimum(b"o??v???y"), 5);
        assert_eq!(count_minimum(b"??bg?v??"), 4);
        assert_eq!(count_minimum(b"??b?????"), 1);
        assert_eq!(count_minimum(b"???"), 1);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(
            count_minimum(
                b"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}

example_tests! {
    b"
    rgbrgbrgbr
    ?rv
    o??v???y
    ??bg?v??
    ??b?????
    ???
    ",

    parser: None,
    part1 => 16,
}

known_input_tests! {
    input: include_bytes!("../input/2026/day4.txt"),
    parser: None,
    part1 => 7931,
    parser: None,
    part2 => 1591,
}
