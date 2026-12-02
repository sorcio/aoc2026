use std::collections::HashMap;
use std::hash::Hash;

use aoc_runner_derive::{aoc, aoc_generator};
use aoc_utils::{example_tests, known_input_tests};

#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<u32> {
    input.lines().map(|s| s.parse().unwrap()).collect()
}

fn count_distinct<T: Copy + Eq + Hash>(entries: &[T]) -> HashMap<T, u32> {
    let mut counter = HashMap::new();
    for x in entries {
        counter
            .entry(*x)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    counter
}

#[aoc(day1, part1)]
fn part1(input: &[u32]) -> u32 {
    let counter = count_distinct(input);
    const K: usize = 3;
    let top_k = counter
        .into_iter()
        .fold(Vec::with_capacity(K), |mut acc, (k, v)| {
            let index = acc.partition_point(|(_, x)| *x >= v);
            if index < K {
                acc.truncate(K - 1);
                acc.insert(index, (k, v));
            }
            acc
        });
    debug_assert_eq!(top_k.len(), K);
    top_k.into_iter().fold(1, |prod, (k, _)| prod * k)
}

#[aoc(day1, part2)]
fn part2(input: &[u32]) -> u32 {
    let counter = count_distinct(input);
    const K: usize = 3;
    let bottom_k = counter
        .into_iter()
        .fold(Vec::with_capacity(K), |mut acc, (k, v)| {
            let index = acc.partition_point(|(_, x)| *x < v);
            if index < K {
                acc.truncate(K - 1);
                acc.insert(index, (k, v));
            }
            acc
        });
    debug_assert_eq!(bottom_k.len(), K);
    bottom_k.into_iter().fold(1, |prod, (k, _)| prod * k)
}

example_tests! {
    "
    57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76
    ",
    part1 => 186276,
    part2 => 193050,
}

known_input_tests! {
    input: include_str!("../input/2026/day1.txt"),
    part1 => 281965740,
    part2 => 143638748,
}
