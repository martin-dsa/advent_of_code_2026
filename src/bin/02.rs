use std::{cmp::Ordering, println};

advent_of_code::solution!(2);

const S: &str = "roygbvroygbv";
const S2: &str = "rvbgyo";

fn get_distance(a: char, b: char) -> usize {
    let d = (S.rfind(b).unwrap() - S.find(a).unwrap()) % 6;
    if d == 0 { 6 } else { d }
}

fn sort_instructions(a: char, b: char) -> Ordering {
    S2.find(a).cmp(&S2.find(b))
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut res = 0;
    let input = format!("r{}", input.trim());
    for w in input.as_bytes().windows(2) {
        let d = get_distance(w[0] as char, w[1] as char);
        res += d;
    }
    Some(res as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut res = 0;
    let input = format!("r{}", input.trim());

    let mut chars = input.chars().collect::<Vec<char>>();
    chars.sort_by(|a, b| sort_instructions(*a, *b));
    let s = chars.into_iter().collect::<String>();
    for w in s.as_bytes().windows(2) {
        let d = get_distance(w[0] as char, w[1] as char);
        res += d;
    }
    Some(res as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }
}
