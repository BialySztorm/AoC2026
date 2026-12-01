use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let numbers: Vec<i64> = input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect();

    let mut counts: HashMap<i64, i64> = HashMap::new();
    for number in &numbers {
        *counts.entry(*number).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i64, i64)> = counts.iter().map(|(&value, &count)| (value, count)).collect();
    pairs.sort_by_key(|&(_value, count)| std::cmp::Reverse(count));

    let score: i64 = pairs.iter().take(3).map(|&(value, _count)| value).product();

    return score.to_string();
}

pub fn part2(input: &str) -> String {
    let numbers: Vec<i64> = input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect();

    let mut counts: HashMap<i64, i64> = HashMap::new();
    for number in &numbers {
        *counts.entry(*number).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i64, i64)> = counts.iter().map(|(&value, &count)| (value, count)).collect();
    pairs.sort_by_key(|&(_value, count)| count);

    let score: i64 = pairs.iter().take(3).map(|&(value, _count)| value).product();

    return score.to_string();
}
