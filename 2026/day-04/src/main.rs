use std::collections::HashMap;

fn main() {
    let input = include_str!("bin/input1.txt");

    let barcodes = parse_input(input);

    println!("part1 : {}", part1(&barcodes));
    println!("part2 : {}", part2(&barcodes));
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

fn parse_input(input: &str) -> Vec<Vec<Color>> {
    input
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|letter| match letter {
                    'r' => Color::Red,
                    'o' => Color::Orange,
                    'y' => Color::Yellow,
                    'g' => Color::Green,
                    'b' => Color::Blue,
                    'v' => Color::Violet,
                    '?' => Color::Wildcard,
                    _ => panic!("unknown character"),
                })
                .collect()
        })
        .collect()
}

fn part1(barcodes: &[Vec<Color>]) -> usize {
    barcodes.iter().map(|barcode| solve_barcode(barcode)).sum()
}

fn part2(barcodes: &[Vec<Color>]) -> usize {
    let long_barcode: Vec<Color> = barcodes.iter().flatten().copied().collect();

    solve_barcode(&long_barcode)
}

fn solve_barcode(barcode: &[Color]) -> usize {
    let mut colors = HashMap::<Color, usize>::new();

    for &color in barcode.iter().filter(|&&color| color != Color::Wildcard) {
        *colors.entry(color).or_default() += 1;
    }

    let mut sequence_candidate = barcode[..std::cmp::max(1, colors.len())].to_vec();

    while !valid(&sequence_candidate, barcode) {
        assert_ne!(sequence_candidate.len(), barcode.len());

        sequence_candidate.push(barcode[sequence_candidate.len()]);
    }

    sequence_candidate.len()
}

fn valid(sequence_candidate: &[Color], barcode: &[Color]) -> bool {
    let mut sequence = sequence_candidate.to_vec();

    let sequence_size = sequence.len();

    for (i, &color) in barcode.iter().enumerate() {
        if color == Color::Wildcard {
            continue;
        }

        // println!("{sequence:?}");
        let instruction = sequence.get_mut(i % sequence_size).unwrap();
        // println!("{color:?}, {instruction:?}");

        if *instruction == Color::Wildcard {
            *instruction = color;
            // println!("{sequence:?} after replacement");
        } else if *instruction != color {
            return false;
        }
    }

    // println!("{barcode:?}\n{sequence:?}\n\n");

    true
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_part1() {
        let barcodes = parse_input(include_str!("bin/example1.txt"));
        assert_eq!(part1(&barcodes), 16);
    }

    #[test]
    fn test_part2() {
        let barcodes = parse_input(include_str!("bin/example2.txt"));
        assert_eq!(part2(&barcodes), 16);
    }
}
