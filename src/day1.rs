use std::collections::HashMap;

pub fn solve_day1_1(input: &str) -> u64 {
    let counts = input
        .lines()
        .fold(HashMap::<&str, usize>::new(), |mut acc, line| {
            *acc.entry(line).or_default() += 1;
            acc
        });

    let mut words: Vec<(&str, usize)> = counts.into_iter().collect();
    words.sort_by_key(|e| e.1);
    words.reverse();

    words
        .into_iter()
        .take(3)
        .map(|(val, _)| val.trim())
        .map(|val| val.parse::<u64>().expect("failed to parse"))
        .product()
}

pub fn solve_day1_2(input: &str) -> u64 {
    let mut counts = input
        .lines()
        .filter(|line| !line.is_empty())
        .fold(HashMap::<&str, usize>::new(), |mut acc, line| {
            *acc.entry(line).or_default() += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<(&str, usize)>>();

    counts.sort_by_key(|e| e.1);

    counts
        .into_iter()
        .take(3)
        .map(|(val, _)| val.trim().parse::<u64>().expect("failed to parse"))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY1_INPUT: &str = r#"
        57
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
        76"#;

    #[test]
    fn day1_1() {
        let result = solve_day1_1(DAY1_INPUT);
        assert_eq!(result, 186276);
    }

    #[test]
    fn day1_2() {
        let result = solve_day1_2(DAY1_INPUT);
        assert_eq!(result, 193050)
    }
}
