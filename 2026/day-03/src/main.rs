use std::collections::HashSet;

#[derive(PartialEq, Eq, Hash, Debug, Clone, Copy)]
struct Vec2 {
    x: i64,
    y: i64,
}

impl Vec2 {
    const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

fn main() {
    let input1 = include_str!("bin/input1.txt");

    let map = parse_input(input1);

    println!("part1: {}", part1(&map));
    println!("part2: {}", part2(&map));
}

fn parse_input(input: &str) -> HashSet<Vec2> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(x, _)| Vec2::new(x as i64, y as i64))
        })
        .collect()
}

fn part1(tree_map: &HashSet<Vec2>) -> i64 {
    let mut counter = 0;

    let max_x = tree_map.iter().max_by_key(|tree| tree.x).unwrap().x;

    for &tree in tree_map {
        for x in tree.x + 1..=max_x {
            let width = x - tree.x;

            if tree_map.contains(&Vec2::new(tree.x + width, tree.y))
                && tree_map.contains(&Vec2::new(tree.x + width, tree.y + width))
                && tree_map.contains(&Vec2::new(tree.x, tree.y + width))
            {
                counter += 1;
            }
        }
    }

    counter
}

fn part2(tree_map: &HashSet<Vec2>) -> i64 {
    let mut counter = 0;

    // let max_x = tree_map.iter().max_by_key(|tree| tree.x).unwrap().x;

    for &tree in tree_map {
        for &second_tree in tree_map.iter().filter(|t| t.x > tree.x && t.y >= tree.y) {
            // for x in tree.x + 1..=max_x {
            //     for y in tree.y..=max_x {

            let x = second_tree.x;
            let y = second_tree.y;
            let width = x - tree.x;
            let height = y - tree.y;

            let third_tree = Vec2::new(tree.x + width - height, tree.y + width + height);

            let fourth_tree = Vec2::new(tree.x - height, tree.y + width);

            // tree_map.contains(&second_tree) &&
            if tree_map.contains(&third_tree) && tree_map.contains(&fourth_tree) {
                counter += 1;
            }
        }
        // }
    }

    counter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = parse_input(include_str!("bin/example1.txt"));
        let output = part1(&input);
        assert_eq!(output, 1);
    }

    #[test]
    fn test_part1_2() {
        let input = parse_input(include_str!("bin/example5.txt"));
        let output = part1(&input);
        assert_eq!(output, 5);
    }

    #[test]
    fn test_part1_3() {
        let input = parse_input(include_str!("bin/example30.txt"));
        let output = part1(&input);
        assert_eq!(output, 30);
    }

    #[test]
    fn test_part1_4() {
        let input = parse_input(include_str!("bin/example2.txt"));
        let output = part1(&input);
        assert_eq!(output, 2);
    }

    #[test]
    fn test_part2_1_0() {
        let input = parse_input(include_str!("bin/example1.txt"));
        let output = part2(&input);
        assert_eq!(output, 1);
    }

    #[test]
    fn test_part2_1_1() {
        let input = parse_input(include_str!("bin/example_part2_1_1.txt"));
        let output = part2(&input);
        assert_eq!(output, 1);
    }

    #[test]
    fn test_part2_1_2() {
        let input = parse_input(include_str!("bin/example_part2_1_2.txt"));
        let output = part2(&input);
        assert_eq!(output, 1);
    }

    #[test]
    fn test_part2_1_3() {
        let input = parse_input(include_str!("bin/example_part2_1_3.txt"));
        let output = part2(&input);
        assert_eq!(output, 1);
    }

    #[test]
    fn test_part2_5() {
        let input = parse_input(include_str!("bin/example_part2_5.txt"));
        let output = part2(&input);
        assert_eq!(output, 5);
    }

    #[test]
    fn test_part2_6_1() {
        let input = parse_input(include_str!("bin/example_part2_6_1.txt"));
        let output = part2(&input);
        assert_eq!(output, 6);
    }

    #[test]
    fn test_part2_6_2() {
        let input = parse_input(include_str!("bin/example_part2_6_2.txt"));
        let output = part2(&input);
        assert_eq!(output, 6);
    }

    #[test]
    fn test_part2_196() {
        let input = parse_input(include_str!("bin/example_part2_196.txt"));
        let output = part2(&input);
        assert_eq!(output, 196);
    }
}
