use nalgebra::Vector2;

use crate::common::{self, Grid2};

/// Can only return 1 or 0 based on whether the point is the corner of an axis-aligned square or
/// not. Assumes `axis_length` is safe to add in every dimension from `point` and still be in
/// bounds.
fn num_aligned_forward_squares(point: Vector2<i32>, axis_length: i32, grid: &Grid2<u8>) -> usize {
    [
        Vector2::new(axis_length, 0),
        Vector2::new(axis_length, axis_length),
        Vector2::new(0, axis_length),
    ]
    .iter()
    .all(|o2d| *grid.get(point + o2d) == b'#')
    .into()
}

/// Counts the number of squares of any orientation from `point` with a projected x-axis length of
/// `axis_length`.
fn num_forward_squares(point: Vector2<i32>, axis_length: i32, grid: &Grid2<u8>) -> usize {
    let max_backwards = point.x - grid.extent_min().x + 1;
    let max_down = grid.extent_max().y - axis_length - point.y;

    (0..max_down.min(max_backwards))
        .map(|y| -> usize {
            [
                Vector2::new(axis_length, y),
                Vector2::new(axis_length - y, axis_length + y),
                Vector2::new(-y, axis_length),
            ]
            .iter()
            .all(|o2d| *grid.get(point + o2d) == b'#')
            .into()
        })
        .sum()
}

/// Loops over every cell in `grid`, calculates the number of cells still "forward" along each
/// axis, and passes each of these suitable axis lengths to the `counter` function.
fn count_squares<F>(grid: &Grid2<u8>, mut counter: F) -> usize
where
    F: FnMut(Vector2<i32>, i32, &Grid2<u8>) -> usize,
{
    let extent_max = grid.extent_max();

    grid.enumerate()
        .map(|(pt, v)| {
            if *v == b'#' {
                let max_length = (extent_max - pt).min();

                (1..max_length).map(|o| counter(pt, o, grid)).sum()
            } else {
                0
            }
        })
        .sum()
}

pub fn part_01() {
    let grid = Grid2::<u8>::try_from_reader(common::puzzle_input("2026-03").unwrap()).unwrap();

    let num_squares = count_squares(&grid, num_aligned_forward_squares);

    println!("Number of squares: {num_squares}");
}

pub fn part_02() {
    let grid = Grid2::<u8>::try_from_reader(common::puzzle_input("2026-03").unwrap()).unwrap();

    let num_squares = count_squares(&grid, num_forward_squares);

    println!("Number of squares: {num_squares}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn num_aligned_squares() {
        let counts = [
            r#"#...#
.....
.....
.....
#...#"#,
            r#".#..#
.....
.....
.#..#
....."#,
            r#".....
.....
.##..
.##..
....."#,
            r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
            r#"#..#
.##.
.##.
#..#"#,
            r#"#...#
.....
..#.#
.....
#.#.#"#,
            r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
            r#".##..
.##.#
.....
#.##.
..##."#,
            r#"#.#.#
.....
#.#.#
.....
#.#.#"#,
            r#"#####
#####
#####
#####
#####"#,
        ]
        .into_iter()
        .map(|s| {
            let grid = Grid2::<u8>::try_from_bytes(s.bytes()).unwrap();

            count_squares(&grid, num_aligned_forward_squares)
        })
        .collect::<Vec<_>>();

        assert_eq!(counts, vec![1, 1, 1, 1, 2, 2, 2, 2, 5, 30]);
    }

    #[test]
    fn num_squares() {
        let counts = [
            r#"#...#
.....
.....
.....
#...#"#,
            r#".#...
....#
.....
#....
...#."#,
            r#"..#..
.....
#...#
.....
..#.."#,
            r#"....#..
.......
#......
.......
......#
.......
..#...."#,
            r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
            r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
            r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
            r#"#######
#######
#######
#######
#######
#######
#######"#,
        ]
        .into_iter()
        .map(|s| {
            let grid = Grid2::<u8>::try_from_bytes(s.bytes()).unwrap();

            count_squares(&grid, num_forward_squares)
        })
        .collect::<Vec<_>>();

        assert_eq!(counts, vec![1, 1, 1, 1, 6, 6, 5, 196]);
    }
}
