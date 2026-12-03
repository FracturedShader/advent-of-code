use std::{collections::HashMap, error::Error, fmt::Display, io::BufRead};

use crate::common;

#[derive(Debug, Clone, Copy)]
struct ColorError(char);

impl Display for ColorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "'{}' is not a valid color. Expected one of [roygbv]",
            self.0
        )
    }
}

impl Error for ColorError {}

fn parse_color(c: char) -> Result<usize, ColorError> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(ColorError(c)),
    }
}

fn forward_dist(from_color: usize, to_color: usize) -> usize {
    if from_color < to_color {
        to_color - from_color
    } else {
        6 - (from_color - to_color)
    }
}

fn total_distance(program: &str) -> usize {
    program
        .chars()
        .map(|c| parse_color(c).unwrap())
        .fold((0, 0), |(sum, p), c| (sum + forward_dist(p, c), c))
        .0
}

fn max_distance(program: &str) -> usize {
    let mut counts = [0; 6];

    for color in program.chars().map(|c| parse_color(c).unwrap()) {
        counts[color] += 1;
    }

    let mut from = 0;
    let mut total_dist = 0;

    for color in (0..6).map(|v| (6 - v) % 6) {
        if counts[color] != 0 {
            total_dist += forward_dist(from, color);
            total_dist += forward_dist(color, color) * (counts[color] - 1);
            from = color;
        }
    }

    total_dist
}

pub fn part_01() {
    let total_dist = total_distance(
        &common::puzzle_input("2026-02")
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .unwrap(),
    );

    println!("Total distance: {total_dist}");
}

pub fn part_02() {
    let max_dist = max_distance(
        &common::puzzle_input("2026-02")
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .unwrap(),
    );

    println!("Max distance: {max_dist}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn forward_distances() {
        assert_eq!(
            vec!["obbvb", "roygbv", "vbgyor", "vvvvvv",]
                .iter()
                .map(|s| total_distance(s))
                .collect::<Vec<_>>(),
            vec![16, 11, 30, 35]
        )
    }

    #[test]
    fn max_distances() {
        assert_eq!(
            vec!["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"]
                .iter()
                .map(|s| max_distance(s))
                .collect::<Vec<_>>(),
            vec![32, 33, 55, 103]
        )
    }
}
