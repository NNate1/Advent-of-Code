use std::collections::HashMap; 
fn main() {
    let input1 = include_str!("bin/input1.txt");

    let ids = parse_input(input1);

    let (part1, part2) = solve(&ids);

    println!("part1: {}", part1);
    println!("part2: {}", part2);

}

fn parse_input(input: &str) -> Vec<i64> {
    input.trim().lines().map(|id| id.parse().unwrap()).collect()
}

fn solve(ids : &Vec<i64>) -> (i64,i64) {
    let mut frequency = HashMap::<i64,i64>::new();

    for &id in ids {
        frequency.entry(id).and_modify( |count| *count += 1).or_default();

        // *frequency.entry(id).or_default() += 1;
    }

    let mut sorted_ids = frequency.iter().collect::<Vec<_>>();

    sorted_ids.sort_by_key(|(_, count)| *count);


    let part1 = sorted_ids.iter().rev().take(3).map(|(id, _)| **id)
        .reduce(|a, b | a*b).unwrap();

    let part2 = sorted_ids.iter().take(3).map(|(id, _)| **id)
        .reduce(|a, b | a*b).unwrap();

        (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[ignore]
    #[test]
    fn test_part1() {
        let input = parse_input(include_str!("bin/example1.txt"));
        let (output, _) = solve(&input);
        assert_eq!(output, 186276);
    }


    #[test]
    fn test_part2() {
        let input = parse_input(include_str!("bin/example1.txt"));
        let (_, output) = solve(&input);
        assert_eq!(output, 193050);
    }
}
