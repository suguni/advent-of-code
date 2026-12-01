use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use itertools::Itertools;

const QUIZ_INPUT: &str = include_str!("../../data/2026/input1.txt");

fn load(data: &str) -> HashMap<&str, u32> {
    data
        .lines()
        .fold(HashMap::new(), |mut acc, v| {
            *acc.entry(v).or_insert(1) += 1;
            acc
        })
}

fn solve<F>(data: &str, cmp: F) -> u32
    where F: FnMut(&(&str, u32), &(&str, u32)) -> Ordering
{
    load(data)
        .into_iter()
        .sorted_by(cmp)
        .take(3)
        .map(|(k, _)| k.parse::<u32>().unwrap())
        .fold(1, |acc, v| acc * v)
}

fn solve1(data: &str) -> u32 {
    solve(data, |(_, a), (_, b)| { Ord::cmp(b, a) })
}

fn quiz1() -> u32 {
    solve1(QUIZ_INPUT)
}

fn solve2(data: &str) -> u32 {
    solve(data, |(_, a), (_, b)| { Ord::cmp(a, b) })
}

fn quiz2() -> u32 {
    solve2(QUIZ_INPUT)
}


#[cfg(test)]
mod tests {
    const SAMPLE: &str = "57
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
76";

    use super::*;

    #[test]
    fn test1() {
        assert_eq!(solve1(SAMPLE), 186276);
    }

    #[test]
    fn run_quiz1() {
        assert_eq!(quiz1(), 147517440);
    }

    #[test]
    fn test2() {
        assert_eq!(solve2(SAMPLE), 193050);
    }

    #[test]
    fn run_quiz2() {
        assert_eq!(quiz2(), 333520242);
    }
}