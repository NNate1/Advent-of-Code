use std::collections::HashMap;

use itertools::Itertools;

fn main() {
    let input1 = include_str!("bin/input1.txt");

    let program = parse_input(input1);

    println!("part1: {}", part1(&program));
    println!("part2: {}", part2(&program));
}

fn parse_input(input: &str) -> Vec<Waypoint> {
    input
        .trim()
        .chars()
        .map(|letter| match letter {
            'r' => Waypoint::RED,
            'o' => Waypoint::ORANGE,
            'y' => Waypoint::YELLOW,
            'g' => Waypoint::GREEN,
            'b' => Waypoint::BLUE,
            'v' => Waypoint::VIOLET,
            _ => panic!("unknown character"),
        })
        .collect()
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Waypoint {
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
    RED,
}

const WAYPOINT_COUNT: usize = 6;

impl Waypoint {
    fn distance(self, other: Waypoint) -> usize {
        WAYPOINT_COUNT + other as usize
            - self as usize
            - if other > self { WAYPOINT_COUNT } else { 0 }
    }
}

fn part1(program: &[Waypoint]) -> usize {
    let mut current = Waypoint::RED;
    let mut distance = 0;

    for &waypoint in program {
        distance += current.distance(waypoint);
        current = waypoint;
    }

    distance
}

fn part2(program: &[Waypoint]) -> usize {
    let mut frequencies = HashMap::<Waypoint, usize>::new();

    frequencies.insert(Waypoint::RED, 1);
    for &waypoint in program {
        *frequencies.entry(waypoint).or_default() += 1;
    }

    let repeat_distances = frequencies
        .values()
        .map(|&v| (v - 1) * WAYPOINT_COUNT)
        .sum::<usize>();

    let sorted_waypoints_distance = frequencies
        .keys()
        .sorted()
        .rev()
        .tuple_windows()
        .map(|(a, b)| a.distance(*b))
        .sum::<usize>();

    repeat_distances + sorted_waypoints_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[ignore]
    #[test]
    fn test_part1_1() {
        let input = parse_input("roygbv");
        let output = part1(&input);
        assert_eq!(output, 11);
    }

    #[test]
    fn test_part1_2() {
        let input = parse_input("vbgyor");
        let output = part1(&input);
        assert_eq!(output, 30);
    }

    #[test]
    fn test_part1_3() {
        let input = parse_input("vvvvvv");
        let output = part1(&input);
        assert_eq!(output, 35);
    }

    #[test]
    fn test_part2_1() {
        let input = parse_input("rybryb");
        let output = part2(&input);
        assert_eq!(output, 32);
    }

    #[test]
    fn test_part2_2() {
        let input = parse_input("rvvvbg");
        let output = part2(&input);
        assert_eq!(output, 33);
    }
    #[test]
    fn test_part2_3() {
        let input = parse_input("groovyyoyo");
        let output = part2(&input);
        assert_eq!(output, 55);
    }
    #[test]
    fn test_part2_4() {
        let input = parse_input("roygbvroygbvroygbv");
        let output = part2(&input);
        assert_eq!(output, 103);
    }
}
