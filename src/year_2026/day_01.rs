use std::{borrow::Borrow, cmp::Reverse, collections::HashMap, io::BufRead};

use crate::common;

fn select_n_common<I, V, M, K>(iter: I, num: usize, mut map_count: M) -> Vec<u32>
where
    I: IntoIterator<Item = V>,
    V: Borrow<u32>,
    M: FnMut(usize) -> K,
    K: Eq + Ord,
{
    let mut id_counts = HashMap::<u32, usize>::default();

    for v in iter.into_iter() {
        *id_counts.entry(*v.borrow()).or_insert(0) += 1;
    }

    id_counts
        .drain()
        .fold(Vec::<(K, u32)>::with_capacity(4), |mut acc, (id, count)| {
            let mapped = map_count(count);

            if acc.len() < num || mapped < acc.last().unwrap().0 {
                acc.push((mapped, id));
                acc.sort_unstable();

                if acc.len() > num {
                    acc.pop();
                }
            }

            acc
        })
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn three_least_common<I: IntoIterator<Item = V>, V: Borrow<u32>>(iter: I) -> Vec<u32> {
    select_n_common(iter, 3, std::convert::identity)
}

fn three_most_common<I: IntoIterator<Item = V>, V: Borrow<u32>>(iter: I) -> Vec<u32> {
    select_n_common(iter, 3, Reverse)
}

pub fn part_01() {
    let most_common = three_most_common(
        common::puzzle_input("2026-01")
            .unwrap()
            .lines()
            .flat_map(|r| r.map(|l| u32::from_str_radix(&l, 10)))
            .filter_map(Result::ok),
    );

    let product: u32 = most_common.iter().product();

    println!("Product of top IDs: {product}");
}

pub fn part_02() {
    let least_common = three_least_common(
        common::puzzle_input("2026-01")
            .unwrap()
            .lines()
            .flat_map(|r| r.map(|l| u32::from_str_radix(&l, 10)))
            .filter_map(Result::ok),
    );

    let product: u32 = least_common.iter().product();

    println!("Product of bottom IDs: {product}");
}

#[cfg(test)]
mod test {
    use super::*;

    fn test_ids() -> Vec<u32> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }

    #[test]
    fn most_common() {
        assert_eq!(three_most_common(test_ids()), vec![57, 43, 76]);
    }

    #[test]
    fn least_common() {
        assert_eq!(three_least_common(test_ids()), vec![55, 45, 78]);
    }
}
