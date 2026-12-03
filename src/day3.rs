use aoc_runner_derive::{aoc, aoc_generator};

mod types {
    use std::ops::Sub;

    type CoordInt = u16;
    #[repr(align(4))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) struct Pos {
        x: CoordInt,
        y: CoordInt,
    }
    impl Pos {
        pub(super) const fn new(x: CoordInt, y: CoordInt) -> Self {
            Pos { x, y }
        }
        pub(super) const fn x(self) -> CoordInt {
            self.x
        }
        pub(super) const fn y(self) -> CoordInt {
            self.y
        }
        pub(super) const fn xy(self) -> (CoordInt, CoordInt) {
            (self.x(), self.y())
        }
        const fn checked_sub(self, rhs: Pos) -> Option<Distance> {
            if let Some(dx) = self.x.checked_sub(rhs.x)
                && let Some(dy) = self.y.checked_sub(rhs.y)
            {
                Some(Distance { dx, dy })
            } else {
                None
            }
        }
        pub(super) const fn flop(self, rhs: Distance) -> Option<Pos> {
            // applies distance flipped; TODO: better name
            if let Some(x) = self.x.checked_sub(rhs.dy) {
                let y = self.y + rhs.dx;
                Some(Pos { x, y })
            } else {
                None
            }
        }
    }
    impl Sub<Pos> for Pos {
        type Output = Distance;

        fn sub(self, rhs: Pos) -> Self::Output {
            self.checked_sub(rhs).unwrap()
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) struct Distance {
        dx: CoordInt,
        dy: CoordInt,
    }
    // impl Distance {
    //     pub(super) fn dx(self) -> CoordInt {
    //         self.dx
    //     }
    //     pub(super) fn dy(self) -> CoordInt {
    //         self.dy
    //     }
    // }
}
use aoc_utils::{AsciiUtils, FromGridLike, grid_cell_enum, known_input_tests};
use types::Pos;

#[aoc_generator(day3, part1)]
fn parse_sparse(input: &[u8]) -> Vec<Pos> {
    let mut trees = Vec::new();
    for (y, line) in input.ascii_lines().enumerate() {
        for (x, b) in line.iter().enumerate() {
            match b {
                b'#' => trees.push(Pos::new(x.try_into().unwrap(), y.try_into().unwrap())),
                b'.' => (),
                _ => panic!("unexpected byte at ({x}, {y}): {b}"),
            }
        }
    }
    trees
}

#[aoc(day3, part1)]
fn part1(input: &[Pos]) -> usize {
    let mut count = 0;
    for (i, pos1) in input.iter().enumerate() {
        let (x1, y1) = pos1.xy();
        let mut candidate_x = Vec::new();
        let mut candidate_y = Vec::new();
        for pos2 in &input[i + 1..] {
            let (x2, y2) = pos2.xy();
            if y2 == y1 {
                debug_assert!(x2 > x1, "x2 > y2, pos1={x1},{y1}, pos2={x2},{y2}");
                candidate_x.push(x2);
            } else if x2 == x1 {
                debug_assert!(y2 > y1, "y2 > y1, pos1={x1},{y1}, pos2={x2},{y2}");
                candidate_y.push(y2);
            } else if x2 > x1
                && y2 > y1
                && x2 - x1 == y2 - y1
                && !candidate_x.is_empty()
                && !candidate_y.is_empty()
            {
                if candidate_x.contains(&x2) && candidate_y.contains(&y2) {
                    dbg!(&candidate_x, &candidate_y);
                    println!("square found: pos1={x1},{y1}, pos2={x2},{y2}");
                    count += 1;
                }
            }
        }
    }
    println!("\n-------------------\n");
    count
}

// ---- Part Two ----
// Well, I avoided materializing the grid in part 1 for some reason but now
// I gotta pay the price because it's way more convenient for part 2.

grid_cell_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Cell {
        Empty => b'.',
        Tree => b'#',
    }
}

struct Grid {
    cells: Vec<Cell>,
    width: u16,
    height: u16,
}

impl Grid {
    fn get(&self, pos: Pos) -> Option<Cell> {
        if pos.x() < self.width && pos.y() < self.height {
            let index = usize::from(pos.y())
                .checked_mul(usize::from(self.width))?
                .checked_add(usize::from(pos.x()))?;
            Some(self.cells[index])
        } else {
            None
        }
    }

    fn positions(&self) -> impl Iterator<Item = Pos> {
        (0..self.height).flat_map(move |y| (0..self.width).map(move |x| Pos::new(x, y)))
    }
    fn positions_from(&self, start_at: Pos) -> impl Iterator<Item = Pos> {
        assert!(start_at.x() < self.width && start_at.y() < self.height);
        (start_at.y()..self.height)
            .flat_map(move |y| (start_at.x() + 1..self.width).map(move |x| Pos::new(x, y)))
    }
    fn trees(&self, iter: impl Iterator<Item = Pos>) -> impl Iterator<Item = Pos> {
        iter.filter(|&pos| self.get(pos).unwrap() == Cell::Tree)
    }
}

impl FromGridLike for Grid {
    type Cell = Cell;

    fn from_cells(cells: Vec<Self::Cell>, width: usize, height: usize) -> Self {
        Grid {
            cells,
            width: width.try_into().unwrap(),
            height: height.try_into().unwrap(),
        }
    }
}

#[aoc_generator(day3, part2)]
fn parse_grid(input: &[u8]) -> Grid {
    input.grid_like().unwrap().into_grid()
}

#[aoc(day3, part2)]
fn part2(input: &Grid) -> usize {
    let mut count = 0;
    for tree1 in input.trees(input.positions()) {
        for tree2 in input.trees(input.positions_from(tree1)) {
            let distance = tree2 - tree1;
            if let Some(candidate1) = tree1.flop(distance)
                && let Some(candidate2) = tree2.flop(distance)
                && let Some(cell1) = input.get(candidate1)
                && let Some(cell2) = input.get(candidate2)
                && cell1 == Cell::Tree
                && cell2 == Cell::Tree
            {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rustfmt::skip]
    const EXAMPLE_ONE_SQUARE: [&[u8]; 4] = [
        concat!(
            "#...#\n",
            ".....\n",
            ".....\n",
            ".....\n",
            "#...#\n",
        ).as_bytes(),
        concat!(
            ".#..#\n",
            ".....\n",
            ".....\n",
            ".#..#\n",
            ".....\n",
        ).as_bytes(),
        concat!(
            ".....\n",
            ".....\n",
            ".##..\n",
            ".##..\n",
            ".....\n",
        ).as_bytes(),
        concat!(
            "#.###\n",
            ".##.#\n",
            "##.##\n",
            ".#.#.\n",
            ".##.#\n",
        ).as_bytes(),
    ];

    #[rustfmt::skip]
    const EXAMPLE_TWO_SQUARE: [&[u8]; 4] = [
        concat!(
            "#..#\n",
            ".##.\n",
            ".##.\n",
            "#..#\n",
        ).as_bytes(),
        concat!(
            "#...#\n",
            ".....\n",
            "..#.#\n",
            ".....\n",
            "#.#.#\n",
        ).as_bytes(),
        concat!(
            "#...#..\n",
            ".......\n",
            "..#...#\n",
            ".......\n",
            "#...#..\n",
            ".......\n",
            "..#...#\n",
        ).as_bytes(),
        concat!(
            ".##..\n",
            ".##.#\n",
            ".....\n",
            "#.##.\n",
            "..##.\n",
        ).as_bytes(),
    ];

    #[rustfmt::skip]
    const EXAMPLE_FIVE_SQUARE: &[u8] = concat!(
        "#.#.#\n",
        ".....\n",
        "#.#.#\n",
        ".....\n",
        "#.#.#\n",
    ).as_bytes();

    #[rustfmt::skip]
    const EXAMPLE_THIRTY_SQUARE: &[u8] = concat!(
        "#####\n",
        "#####\n",
        "#####\n",
        "#####\n",
        "#####\n",
    ).as_bytes();

    #[test]
    fn part1_example() {
        for example in EXAMPLE_ONE_SQUARE {
            println!("{}", str::from_utf8(example).unwrap());
            assert_eq!(part1(&parse_sparse(example)), 1);
        }
        for example in EXAMPLE_TWO_SQUARE {
            println!("{}", str::from_utf8(example).unwrap());
            assert_eq!(part1(&parse_sparse(example)), 2);
        }
        assert_eq!(part1(&parse_sparse(EXAMPLE_FIVE_SQUARE)), 5);
        assert_eq!(part1(&parse_sparse(EXAMPLE_THIRTY_SQUARE)), 30);
    }

    #[test]
    fn part2_example() {
        todo!()
    }
}

known_input_tests! {
    input: include_bytes!("../input/2026/day3.txt"),
    parser: super::parse_sparse,
    part1 => 316,

    parser: super::parse_grid,
    part2 => 1273,
}
