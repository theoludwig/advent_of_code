use std::collections::HashMap;

pub enum SortDirection {
    Asc,
    Desc,
}

/// # Panics
///
/// Panics if a line of `input` isn't a `u64`.
pub fn part_solution(input: &str, mode: &SortDirection) -> u64 {
    let numbers: Vec<u64> = input
        .lines()
        .map(|line| {
            line.trim()
                .parse::<u64>()
                .expect("each input line should be a `u64`")
        })
        .collect();
    let mut counts: HashMap<u64, u64> = HashMap::with_capacity(numbers.len());
    for number in numbers {
        let count = counts.entry(number).or_insert(0);
        *count += 1;
    }

    let mut id_counts: Vec<(u64, u64)> = counts.iter().map(|(&id, &count)| (id, count)).collect();
    id_counts.sort_by(|a, b| {
        let a_count = a.1;
        let b_count = b.1;
        match mode {
            SortDirection::Asc => a_count.cmp(&b_count),
            SortDirection::Desc => b_count.cmp(&a_count),
        }
    });
    id_counts.truncate(3);
    let mut result = 1;
    for (id, _count) in id_counts {
        result *= id;
    }
    result

    // let counts: HashMap<u64, u64> = input
    //     .lines()
    //     .map(|line| {
    //         line.trim()
    //             .parse::<u64>()
    //             .expect("each input line should be a `u64`")
    //     })
    //     .fold(HashMap::new(), |mut counts, number| {
    //         *counts.entry(number).or_insert(0) += 1;
    //         counts
    //     });

    // let mut id_counts: Vec<(u64, u64)> = counts.into_iter().collect();
    // id_counts.select_nth_unstable_by(2, |(_, a_count), (_, b_count)| match mode {
    //     SortDirection::Asc => a_count.cmp(b_count),
    //     SortDirection::Desc => b_count.cmp(a_count),
    // });
    // id_counts.iter().take(3).map(|(id, _)| id).product()
}

pub fn part_1(input: &str) -> u64 {
    part_solution(input, &SortDirection::Desc)
}

pub fn part_2(input: &str) -> u64 {
    part_solution(input, &SortDirection::Asc)
}

#[cfg(test)]
mod puzzle_2026_day_1_tests {
    use super::*;

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(include_str!("../input_example_1.txt")), 186_276);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(include_str!("../input_example_1.txt")), 193_050);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(include_str!("../input.txt")), 33_712_536);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(include_str!("../input.txt")), 39_373_224);
    }
}
