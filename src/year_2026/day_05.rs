use crate::common;
use std::{collections::HashSet, fmt::Display, num::ParseIntError, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    ToOctal,
    Backspace,
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;

        match self {
            Button::Append(v) => write!(f, "{v}"),
            Button::Multiply(v) => write!(f, "*{v}"),
            Button::Divide(v) => write!(f, "/{v}"),
            Button::Replace(v0, v1) => write!(f, "{v0}->{v1}"),
            Button::ToOctal => write!(f, "oct"),
            Button::Backspace => write!(f, "bksp"),
        }?;

        write!(f, "]")
    }
}

impl Button {
    fn apply(&self, mut target: usize) -> usize {
        match self {
            Button::Append(v) => target * 10 + v,
            Button::Multiply(v) => target * v,
            Button::Divide(v) => target / v,
            &Button::Replace(v0, v1) => {
                let mut mult = 1;
                let mut res = 0;

                // Use `loop` to allow `v0 == 0`
                loop {
                    let vt = target % 10;

                    res += if vt == v0 { v1 } else { vt } * mult;

                    mult *= 10;
                    target /= 10;

                    if target == 0 {
                        break;
                    }
                }

                res
            }
            Button::ToOctal => {
                let mut mult = 1;
                let mut res = 0;

                while target != 0 {
                    let vt = target & 0x07;

                    res += vt * mult;

                    mult *= 10;
                    target >>= 3;
                }

                res
            }
            Button::Backspace => target / 10,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum ButtonParseErr {
    IncorrectFormat,
    EmptyBrackets,
    UnrecognizedInput,
    ParseIntError(ParseIntError),
}

impl From<ParseIntError> for ButtonParseErr {
    fn from(value: ParseIntError) -> Self {
        ButtonParseErr::ParseIntError(value)
    }
}

impl FromStr for Button {
    type Err = ButtonParseErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or(ButtonParseErr::IncorrectFormat)?;

        if s.is_empty() {
            return Err(ButtonParseErr::EmptyBrackets);
        }

        match s.as_bytes()[0] {
            b'*' => Ok(Button::Multiply(s[1..].parse()?)),
            b'/' => Ok(Button::Divide(s[1..].parse()?)),
            b'0'..=b'9' => {
                if let Some(arrow_idx) = s.find("->") {
                    Ok(Button::Replace(
                        s[..arrow_idx].parse()?,
                        s[(arrow_idx + 2)..].parse()?,
                    ))
                } else {
                    Ok(Button::Append(s.parse::<usize>()?))
                }
            }
            b'b' => {
                if s == "bksp" {
                    Ok(Button::Backspace)
                } else {
                    Err(ButtonParseErr::UnrecognizedInput)
                }
            }
            b'o' => {
                if s == "oct" {
                    Ok(Button::ToOctal)
                } else {
                    Err(ButtonParseErr::UnrecognizedInput)
                }
            }
            _ => Err(ButtonParseErr::UnrecognizedInput),
        }
    }
}

#[derive(Debug)]
struct PowerSetWithRepetition<'source, T, const N: usize> {
    source: &'source [T],
    indices: [usize; N],
}

impl<'source, T, const N: usize> PowerSetWithRepetition<'source, T, N> {
    fn new(source: &'source [T]) -> Self {
        Self {
            source,
            indices: [0; N],
        }
    }
}

impl<'source, T, const N: usize> Iterator for PowerSetWithRepetition<'source, T, N> {
    type Item = [Option<&'source T>; N];

    fn next(&mut self) -> Option<Self::Item> {
        let source_len = self.source.len();

        if N == 0 || self.indices[N - 1] == (source_len + 1) {
            None
        } else {
            let mut perm = [None; N];

            for i in 0..N {
                let idx = self.indices[i];

                if idx != 0 {
                    perm[i].replace(&self.source[idx - 1]);
                }
            }

            // Carry increment overflow to next entry, unless last entry
            for (i, idx) in self.indices.iter_mut().enumerate() {
                *idx += 1;

                if i == (N - 1) || *idx <= source_len {
                    break;
                }

                // Don't need `None` up front anymore
                *idx = 1;
            }

            Some(perm)
        }
    }
}

fn reachable_numbers_three_buttons(buttons: &[Button]) -> HashSet<usize> {
    let mut reachable = HashSet::default();

    for p in PowerSetWithRepetition::<_, 3>::new(buttons) {
        let mut v = 0;

        for button in p.into_iter().flatten() {
            v = button.apply(v);
        }

        reachable.insert(v);
    }

    reachable
}

fn reachable_numbers_under_10000(buttons: &[Button]) -> HashSet<usize> {
    let mut seen = HashSet::default();
    let mut stack = Vec::with_capacity(1024);

    stack.push(0);

    while let Some(v) = stack.pop() {
        for b in buttons {
            let nv = b.apply(v);

            if nv < 10000 && !seen.contains(&nv) {
                seen.insert(nv);
                stack.push(nv);
            }
        }
    }

    seen
}

pub fn part_01() {
    let mut input = String::default();

    let _amount_read = common::puzzle_input("2026-05")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();

    let buttons = input
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    let sum_reachable: usize = reachable_numbers_three_buttons(&buttons).drain().sum();

    println!("Sum of reachable numbers: {sum_reachable}");
}

pub fn part_02() {
    let mut input = String::default();

    let _amount_read = common::puzzle_input("2026-05")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();

    let buttons = input
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    let sum_reachable: usize = reachable_numbers_under_10000(&buttons).drain().sum();

    println!("Sum of reachable numbers: {sum_reachable}");
}

#[cfg(test)]
mod test {
    use super::*;

    fn test_buttons() -> Vec<Button> {
        "[9] [*9] [/2] [1->9] [oct] [bksp]"
            .split_whitespace()
            .map(|s| s.parse::<Button>().unwrap())
            .collect::<Vec<_>>()
    }

    #[test]
    fn backspace() {
        assert_eq!(Button::Backspace.apply(26), 2);
        assert_eq!(Button::Backspace.apply(2), 0);
        assert_eq!(Button::Backspace.apply(0), 0);
    }

    #[test]
    fn octal() {
        assert_eq!(Button::ToOctal.apply(123), 173);
        assert_eq!(Button::ToOctal.apply(173), 255);
    }

    #[test]
    fn all_numbers_three_buttons() {
        let buttons = test_buttons();
        let mut reachable = reachable_numbers_three_buttons(&buttons)
            .drain()
            .collect::<Vec<_>>();

        reachable.sort_unstable();

        assert_eq!(
            reachable,
            vec![
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ]
        );
    }

    #[test]
    fn sum_all_numbers_below_10000() {
        let buttons = test_buttons();

        assert_eq!(
            reachable_numbers_under_10000(&buttons)
                .drain()
                .sum::<usize>(),
            35332647
        );
    }
}
