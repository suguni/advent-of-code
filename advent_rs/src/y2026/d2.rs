use itertools::Itertools;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

const QUIZ_INPUT: &str = include_str!("../../data/2026/input2.txt");

fn index(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid input"),
    }
}

fn dist(current: char, next: char) -> i32 {
    if current == next { 6 } else { (index(next) - index(current) + 6) % 6 }
}

fn solve1(data: &str) -> i32 {
    let (_, acc) = data.chars().fold(('r', 0), |(current, acc), next| {
        (next, acc + dist(current, next))
    });
    acc
}

fn index2(c: char) -> i32 {
    match c {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid input"),
    }
}

fn solve2(data: &str) -> i32 {
    let counts = data.chars().counts();

    // 중복된 문자간에는 간격이 동일
    let dist1 = counts.values().fold(0, |acc, count| acc + (count - 1) * 6) as i32;

    // data 에 존재하는 문자를 가장 긴 거리가 되도록 정렬하고 이것으로 solve1
    let data = counts.keys()
        .sorted_by(|&a, &b| index2(*b).cmp(&index2(*a)))
        .collect::<String>();

    dist1 + solve1(&data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(solve1("obbvb"), 16);
        assert_eq!(solve1("roygbv"), 11);
        assert_eq!(solve1("vbgyor"), 30);
        assert_eq!(solve1("vvvvvv"), 35);
    }

    #[test]
    fn run_quiz1() {
        assert_eq!(solve1(QUIZ_INPUT), 3225);
    }

    #[test]
    fn test2() {
        assert_eq!(solve2("rybryb"), 32);
        assert_eq!(solve2("vrvbvg"), 33);
        assert_eq!(solve2("groovyyoyo"), 55);
        assert_eq!(solve2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn run_quiz2() {
        assert_eq!(solve2(QUIZ_INPUT), 5455);
    }
}
