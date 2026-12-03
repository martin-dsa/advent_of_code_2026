use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u128> {
    let numbers = input.lines().map(|x| x.parse::<usize>().unwrap());

    let mut hashmap: HashMap<usize, usize> = HashMap::new();
    for n in numbers {
        *hashmap.entry(n).or_default() += 1
    }

    let mut v: Vec<_> = hashmap.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1));
    let res = v.iter().take(3).map(|x| *x.0 as u128).product::<u128>();
    Some(res)
}

pub fn part_two(input: &str) -> Option<u128> {
    let numbers = input.lines().map(|x| x.parse::<usize>().unwrap());

    let mut hashmap: HashMap<usize, usize> = HashMap::new();
    for n in numbers {
        *hashmap.entry(n).or_default() += 1
    }

    let mut v: Vec<_> = hashmap.iter().collect();
    v.sort_by(|a, b| a.1.cmp(b.1));
    let res = v.iter().take(3).map(|x| *x.0 as u128).product::<u128>();
    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
