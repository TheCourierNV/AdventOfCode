use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read input file");

    println!("Part one: {}", part_one(&input));
    println!("Part two: {}", part_two(&input));
}

fn parse_input(input: &str) -> Vec<u32> {
    input
        .lines()
        .map(|raw_id| raw_id.parse().expect("Invalid ID in input file"))
        .collect()
}

fn collect_frequencies(ids: &Vec<u32>) -> Vec<(usize, u32)> {
    // I assume that all IDs are <= 999
    let mut frequencies = vec![0; 1000];

    for id in ids {
        frequencies[*id as usize] += 1;
    }

    frequencies.into_iter().enumerate().collect()
}

fn part_one(input: &str) -> u32 {
    let ids = parse_input(input);

    let mut frequencies = collect_frequencies(&ids);

    frequencies.sort_by_key(|frequency| frequency.1);

    // To put the list in descending order (ie sort by *most* frequent)
    frequencies.reverse();

    (frequencies[0].0 * frequencies[1].0 * frequencies[2].0) as u32
}

fn part_two(input: &str) -> u32 {
    let ids = parse_input(input);

    let mut frequencies = collect_frequencies(&ids);

    frequencies.sort_by_key(|frequency| frequency.1);

    let frequencies: Vec<_> = frequencies
        .into_iter()
        // Ignore IDs that never appear in the input
        .filter(|frequency| frequency.1 != 0)
        .collect();

    (frequencies[0].0 * frequencies[1].0 * frequencies[2].0) as u32
}
