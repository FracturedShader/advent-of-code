use crate::common;
use std::io::{BufRead, Read};

fn instruction_works(instruction: &mut [u8], sequence: &str) -> bool {
    let n = instruction.len();

    for (i, b) in sequence.bytes().enumerate() {
        let ii = i % n;

        if instruction[ii] == b'?' {
            if b != b'?' {
                instruction[ii] = b;
            }
        } else if b != b'?' && b != instruction[ii] {
            return false;
        }
    }

    true
}

fn fewest_instructions(sequence: &str) -> usize {
    let seq_len = sequence.len();
    let mut candidate = Vec::with_capacity(seq_len);

    for n in 1..seq_len {
        candidate.push(b'?');
        candidate.copy_from_slice(&sequence.as_bytes()[..n]);

        if instruction_works(&mut candidate, sequence) {
            return n;
        }
    }

    seq_len
}

pub fn part_01() {
    let total_instructions: usize = common::puzzle_input("2026-04")
        .unwrap()
        .lines()
        .map_while(|l| l.ok().map(|s| fewest_instructions(&s)))
        .sum();

    println!("Total instructions: {total_instructions}");
}

pub fn part_02() {
    let bytes = common::puzzle_input("2026-04")
        .unwrap()
        .bytes()
        .map_while(Result::ok)
        .filter(|b| !char::from(*b).is_ascii_whitespace())
        .collect::<Vec<_>>();

    let full_barcode = String::try_from(bytes).unwrap();
    let total_instructions = fewest_instructions(&full_barcode);

    println!("Total instructions: {total_instructions}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn instruction_counts() {
        let counts = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#
            .lines()
            .by_ref()
            .map(fewest_instructions)
            .collect::<Vec<_>>();

        assert_eq!(counts, vec![3, 2, 5, 4, 1, 1]);
    }

    #[test]
    fn merged_instruction_count() {
        let combined = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>();

        assert_eq!(fewest_instructions(&combined), 16);
    }
}
