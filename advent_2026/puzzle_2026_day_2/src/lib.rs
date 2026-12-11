use strum::{EnumCount, EnumIter, IntoEnumIterator};

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumCount, EnumIter)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn symbol(self) -> char {
        match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = char;

    fn try_from(color: char) -> Result<Self, Self::Error> {
        Self::iter()
            .find(|waypoint| waypoint.symbol() == color)
            .ok_or(color)
    }
}

pub fn part_1(input: &str) -> usize {
    let mut result: usize = 0;
    let mut previous = Waypoint::Red;
    let waypoints = input.lines().flat_map(|line| {
        line.trim().chars().map(|color| {
            Waypoint::try_from(color).expect("each input character should be a `Waypoint` symbol")
        })
    });
    for current in waypoints {
        if previous.index() < current.index() {
            result += current.index() - previous.index();
        } else {
            result += Waypoint::COUNT - (previous.index() - current.index());
        }
        previous = current;
    }
    result
}

#[cfg(test)]
mod puzzle_2026_day_2_tests {
    use super::*;

    #[test]
    fn test_part_1_example_1() {
        assert_eq!(part_1(include_str!("../input_example_1.txt")), 16);
    }

    #[test]
    fn test_part_1_example_2() {
        assert_eq!(part_1(include_str!("../input_example_2.txt")), 11);
    }

    #[test]
    fn test_part_1_example_3() {
        assert_eq!(part_1(include_str!("../input_example_3.txt")), 30);
    }

    #[test]
    fn test_part_1_example_4() {
        assert_eq!(part_1(include_str!("../input_example_4.txt")), 35);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(include_str!("../input.txt")), 3958);
    }
}
