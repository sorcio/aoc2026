use aoc_runner_derive::{aoc, aoc_generator};
use aoc_utils::known_input_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    const FULL_LAP: u8 = Self::Violet.i() + 1;
    const fn i(self) -> u8 {
        self as u8
    }
    const fn idx(self) -> usize {
        self.i() as _
    }
    fn shift_left(self, amount: u8) -> Self {
        let amount = Color::FULL_LAP - (amount % Color::FULL_LAP);
        let target = ((Color::FULL_LAP + self.i()) + amount) % Color::FULL_LAP;
        unsafe { std::mem::transmute(target) }
    }
}

impl Color {
    const fn from_ascii(c: u8) -> Option<Self> {
        use Color::*;
        match c {
            b'r' => Some(Red),
            b'o' => Some(Orange),
            b'y' => Some(Yellow),
            b'g' => Some(Green),
            b'b' => Some(Blue),
            b'v' => Some(Violet),
            _ => None,
        }
    }
}

#[aoc_generator(day2)]
fn parse(input: &[u8]) -> Vec<Color> {
    input
        .iter()
        .map(|c| Color::from_ascii(*c).unwrap_or_else(|| panic!("invalid byte {c}")))
        .collect()
}

#[aoc(day2, part1)]
fn part1(input: &[Color]) -> u32 {
    let mut cursor = Color::Red;
    let mut steps = 0;
    for &target in input {
        let end = if target > cursor {
            target.i()
        } else {
            Color::FULL_LAP + target.i()
        };
        steps += u32::from(end - cursor.i());
        cursor = target;
    }
    steps
}

#[aoc(day2, part2)]
fn part2(input: &[Color]) -> u32 {
    let mut colors = [0; Color::FULL_LAP as usize];
    for &target in input {
        colors[target.idx()] += 1;
    }
    let mut cursor = Color::Red;
    let mut steps = 0;
    'a: for _ in 0..(input.len()) {
        // select most distant move among available ones
        for i in 0..Color::FULL_LAP {
            let target = cursor.shift_left(i);
            if colors[target.idx()] > 0 {
                let end = if target > cursor {
                    target.i()
                } else {
                    Color::FULL_LAP + target.i()
                };
                steps += u32::from(end - cursor.i());
                colors[target.idx()] -= 1;
                cursor = target;
                continue 'a;
            }
        }
        unreachable!()
    }

    steps
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn part1_input1() {
        assert_eq!(part1(&parse(b"obbvb")), 16);
    }
    #[test]
    fn part1_input2() {
        assert_eq!(part1(&parse(b"roygbv")), 11);
    }
    #[test]
    fn part1_input3() {
        assert_eq!(part1(&parse(b"vbgyor")), 30);
    }
    #[test]
    fn part1_input4() {
        assert_eq!(part1(&parse(b"vvvvvv")), 35);
    }

    #[test]
    fn part2_input1() {
        assert_eq!(part2(&parse(b"rybryb")), 32);
    }
    #[test]
    fn part2_input2() {
        assert_eq!(part2(&parse(b"vrvbvg")), 33);
    }
    #[test]
    fn part2_input3() {
        assert_eq!(part2(&parse(b"groovyyoyo")), 55);
    }
    #[test]
    fn part2_input4() {
        assert_eq!(part2(&parse(b"roygbvroygbvroygbv")), 103);
    }

    #[test]
    fn color_shift() {
        assert_eq!(Color::Red.shift_left(0), Color::Red);
        assert_eq!(Color::Red.shift_left(1), Color::Violet);
        assert_eq!(Color::Red.shift_left(6), Color::Red);
        assert_eq!(Color::Red.shift_left(8), Color::Blue);
    }
}

known_input_tests! {
    input: include_bytes!("../input/2026/day2.txt"),
    part1 => 3840,
    part2 => 6493,
}
