use std::collections::{HashMap, HashSet};

use aoc_runner_derive::{aoc, aoc_generator};

mod types {
    use std::fmt::Display;

    #[derive(Debug, Default, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct Digit(u8);
    impl Digit {
        pub(super) const fn from_ascii(c: u8) -> Self {
            if c >= b'0' && c <= b'9' {
                Self(c - b'0')
            } else {
                panic!()
            }
        }
        #[cfg(test)]
        pub(super) fn from_number(n: u8) -> Self {
            if n < 10 {
                Self(n)
            } else {
                panic!("invalid digit: {n}")
            }
        }
        pub(super) const fn number(self) -> u8 {
            self.0
        }
    }
    impl Display for Digit {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.0.fmt(f)
        }
    }

    #[derive(Debug, Clone)]
    #[repr(transparent)]
    pub(super) struct DigitString<const MAX_DIGITS: usize = 8> {
        n: u32,
    }

    impl<const MAX_DIGITS: usize> Default for DigitString<MAX_DIGITS> {
        fn default() -> Self {
            Self::new(0)
        }
    }

    impl<const MAX_DIGITS: usize> DigitString<MAX_DIGITS> {
        fn new(n: u32) -> Self {
            const { assert!(MAX_DIGITS < 9) }
            debug_assert!(n < 10u32.pow(MAX_DIGITS as _));
            Self { n }
        }

        pub(super) fn append_digit(&mut self, digit: Digit) {
            if self.n == 0 {
                self.n = digit.number().into();
            } else if self.n < 10u32.pow(MAX_DIGITS as u32 - 1) {
                self.n = self.n * 10 + u32::from(digit.number());
            }
        }

        pub(super) fn multiply_by(&mut self, n: u32) {
            let new_n = self.n * n;
            if self.n > 0 && (new_n.ilog10() as usize) < MAX_DIGITS {
                self.n = new_n;
            }
        }

        pub(super) fn divide_by(&mut self, n: u32) {
            self.n /= n;
        }

        pub(super) fn replace(&mut self, a: Digit, b: Digit) {
            let a: u32 = a.number().into();
            let b: u32 = b.number().into();
            if a == 0 && self.n == 0 {
                self.n = b;
            } else {
                let mut m = self.n;
                let mut new_n = 0;
                let mut exp = 1;
                while m > 0 {
                    let d = m % 10;
                    m /= 10;
                    new_n += exp * if d == a { b } else { d };
                    exp *= 10;
                }
                self.n = new_n;
            }
        }

        pub(super) fn octal(&mut self) {
            if self.n == 0 {
                return;
            }
            let bits = (u32::BITS - self.n.leading_zeros()) as usize;
            let len = (bits + 2) / 3;
            if len > MAX_DIGITS {
                return;
            }
            let mut m = self.n;
            let mut i = len;
            let mut new_n = 0;
            let mut exp = 1;
            while i > 0 {
                new_n += (m & 7) * exp;
                exp *= 10;
                i -= 1;
                m >>= 3;
            }
            self.n = new_n;
        }

        pub(super) fn backspace(&mut self) {
            self.n /= 10;
        }

        pub(super) fn value(&self) -> u32 {
            self.n
        }
    }

    #[derive(Debug, Clone, Hash, PartialEq, Eq)]
    pub(super) enum FancyButton {
        Append(Digit),
        Multiply(u8),
        Divide(u8),
        Replace(Digit, Digit),
        Octal,
        Backspace,
    }

    pub(super) fn apply_button<const N: usize>(button: &FancyButton, s: &mut DigitString<N>) {
        match button {
            FancyButton::Append(digit) => s.append_digit(*digit),
            FancyButton::Multiply(n) => s.multiply_by(*n as _),
            FancyButton::Divide(n) => s.divide_by(*n as _),
            FancyButton::Replace(a, b) => s.replace(*a, *b),
            FancyButton::Octal => s.octal(),
            FancyButton::Backspace => s.backspace(),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_append() {
            let mut s = DigitString::<4>::default();
            s.append_digit(Digit(9));
            assert_eq!(s.value(), 9);
            s.append_digit(Digit(8));
            assert_eq!(s.value(), 98);
        }

        #[test]
        fn test_divide() {
            let mut s = DigitString::<4>::default();
            s.append_digit(Digit(9));
            assert_eq!(s.value(), 9);
            s.divide_by(2);
            assert_eq!(s.value(), 4);
        }

        #[test]
        fn test_backspace() {
            let mut s = DigitString::<4>::default();
            s.append_digit(Digit(1));
            assert_eq!(s.value(), 1);
            s.append_digit(Digit(2));
            assert_eq!(s.value(), 12);
            s.backspace();
            assert_eq!(s.value(), 1);
        }

        #[test]
        fn test_octal() {
            let mut s = DigitString::<4>::new(0o1234);
            assert_eq!(s.value(), 0o1234);
            s.octal();
            assert_eq!(s.value(), 1234);
        }

        #[test]
        fn test_replace() {
            let mut s = DigitString::<4>::new(1234);
            assert_eq!(s.value(), 1234);
            s.replace(Digit(1), Digit(5));
            assert_eq!(s.value(), 5234);
        }

        #[test]
        fn test_replace_zero() {
            let mut s = DigitString::<4>::default();
            assert_eq!(s.value(), 0);
            s.replace(Digit(0), Digit(5));
            assert_eq!(s.value(), 5);
        }
    }
}

use aoc_utils::{example_tests, known_input_tests};
use types::*;

#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<FancyButton> {
    input
        .split_ascii_whitespace()
        .map(|s| {
            let bs = &s[1..s.len() - 1].as_bytes();
            if bs[0].is_ascii_digit() {
                if bs.len() == 1 {
                    FancyButton::Append(Digit::from_ascii(bs[0]))
                } else if bs.len() == 4 {
                    // "a->b"
                    debug_assert_eq!(&bs[1..=2], b"->");
                    FancyButton::Replace(Digit::from_ascii(bs[0]), Digit::from_ascii(bs[3]))
                } else {
                    panic!()
                }
            } else if bs[0] == b'*' {
                debug_assert!(bs.len() == 2);
                FancyButton::Multiply(Digit::from_ascii(bs[1]).number().into())
            } else if bs[0] == b'/' {
                debug_assert!(bs.len() == 2);
                FancyButton::Divide(Digit::from_ascii(bs[1]).number().into())
            } else if bs == b"oct" {
                FancyButton::Octal
            } else if bs == b"bksp" {
                FancyButton::Backspace
            } else {
                panic!("unrecognized button: {s:?}")
            }
        })
        .collect()
}

fn multiple_buttons<const N: usize>(buttons: [&FancyButton; N]) -> u32 {
    let mut display = DigitString::<4>::default();
    for button in buttons {
        apply_button(button, &mut display);
    }
    display.value()
}

#[aoc(day5, part1)]
fn part1(input: &[FancyButton]) -> u32 {
    let mut outcomes = HashSet::new();
    for b1 in input {
        if outcomes.insert(multiple_buttons([b1])) {
            // println!("{b1:?}");
        }
        for b2 in input {
            if outcomes.insert(multiple_buttons([b1, b2])) {
                // println!("{b1:?} {b2:?}");
            }
            for b3 in input {
                if outcomes.insert(multiple_buttons([b1, b2, b3])) {
                    // println!("{b1:?} {b2:?} {b3:?}");
                }
            }
        }
    }
    outcomes.iter().sum()
}

#[aoc(day5, part2, slow)]
fn part2(input: &[FancyButton]) -> u32 {
    let mut outcomes = HashMap::new();

    // seed outcomes with len 1 (one button click)
    for button in input {
        let mut display = DigitString::<4>::default();
        apply_button(button, &mut display);
        let value = display.value();
        outcomes.entry(value).or_insert(display);
    }

    loop {
        let distinct_outcomes = outcomes.len();

        let mut new_entries = Vec::new();
        for entry_value in outcomes.values() {
            for button in input {
                let mut display = entry_value.clone();
                apply_button(button, &mut display);
                let value = display.value();
                if !outcomes.contains_key(&value) {
                    new_entries.push(display);
                }
            }
        }
        for entry in new_entries {
            outcomes.insert(entry.value(), entry);
        }
        if outcomes.len() == distinct_outcomes {
            break;
        }
    }
    outcomes.keys().sum()
}

#[aoc(day5, part2, dfs)]
fn part2_dfs(input: &[FancyButton]) -> u32 {
    let mut stack = Vec::new();
    // let mut seen = HashSet::new();
    let mut seen = [false; 10000];

    // seed starters with len 1 (one button click)
    for button in input {
        let mut display = DigitString::<4>::default();
        apply_button(button, &mut display);
        let value = display.value();
        if !seen[value as usize] {
            seen[value as usize] = true;
            stack.push(display);
        }
    }

    while let Some(display) = stack.pop() {
        for button in input {
            let mut display = display.clone();
            apply_button(button, &mut display);
            let value = display.value();
            if !seen[value as usize] {
                seen[value as usize] = true;
                stack.push(display);
            }
        }
    }

    seen.iter()
        .enumerate()
        .filter(|(_, v)| **v)
        .map(|(i, _)| i as u32)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_multi_buttons() {
        // [9] [*9] [/2] [1->9] [oct] [bksp]
        let append9 = &FancyButton::Append(Digit::from_number(9));
        let mul9 = &FancyButton::Multiply(9);
        let div2 = &FancyButton::Divide(2);
        let repl19 = &FancyButton::Replace(Digit::from_number(1), Digit::from_number(9));
        let oct = &FancyButton::Octal;
        let bksp = &FancyButton::Backspace;
        // examples from day 1 part 1 text
        assert_eq!(1, multiple_buttons([append9, oct, bksp]));
        assert_eq!(2, multiple_buttons([append9, div2, div2]));
        assert_eq!(4, multiple_buttons([append9, div2]));
        assert_eq!(5, multiple_buttons([append9, oct, div2]));
        assert_eq!(8, multiple_buttons([append9, mul9, bksp]));
        assert_eq!(9, multiple_buttons([append9]));
        assert_eq!(11, multiple_buttons([append9, oct]));
        assert_eq!(13, multiple_buttons([append9, oct, oct]));
        assert_eq!(36, multiple_buttons([append9, div2, mul9]));
        assert_eq!(40, multiple_buttons([append9, mul9, div2]));
        assert_eq!(49, multiple_buttons([append9, append9, div2]));
        assert_eq!(81, multiple_buttons([append9, mul9]));
        assert_eq!(89, multiple_buttons([append9, mul9, repl19]));
        assert_eq!(99, multiple_buttons([append9, append9]));
        assert_eq!(119, multiple_buttons([append9, oct, append9]));
        assert_eq!(121, multiple_buttons([append9, mul9, oct]));
        assert_eq!(143, multiple_buttons([append9, append9, oct]));
        assert_eq!(729, multiple_buttons([append9, mul9, mul9]));
        assert_eq!(819, multiple_buttons([append9, mul9, append9]));
        assert_eq!(891, multiple_buttons([append9, append9, mul9]));
        assert_eq!(999, multiple_buttons([append9, append9, append9]));
    }
}

example_tests! {
    "[9] [*9] [/2] [1->9] [oct] [bksp]",
    part1 => 4268,
    part2 => 35332647,
    part2_dfs => 35332647,
}

known_input_tests! {
    input: include_str!("../input/2026/day5.txt"),
    part1 => 21505,
    part2 => 39105514,
    part2_dfs => 39105514,
}
