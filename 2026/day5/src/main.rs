use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read input file");

    println!("Part one: {}", part_one(&input));
    println!("Part two: {}", part_two(&input));
}

fn parse_input(input: &str) -> Vec<Command> {
    input
        .split_whitespace()
        // Remove unused "[]" delimiters
        .map(|raw_command| raw_command.trim_matches(['[', ']']))
        .map(|command| {
            if let Some((source_digit, destination_digit)) = command.split_once("->") {
                Command::SubstituteDigit(
                    source_digit
                        .parse()
                        .expect("Invalid source digit in substitution command"),
                    destination_digit
                        .parse()
                        .expect("Invalid destination digit in substitution command"),
                )
            } else if command.contains('*') {
                Command::Multiply(
                    command[1..]
                        .parse()
                        .expect("Invalid digit in multiplication command"),
                )
            } else if command.contains('/') {
                Command::Divide(
                    command[1..]
                        .parse()
                        .expect("Invalid digit in division command"),
                )
            } else if command.contains("bksp") {
                Command::Backspace
            } else if command.contains("oct") {
                Command::Octal
            } else {
                Command::AppendDigit(command.parse().expect("Invalid digit in append command"))
            }
        })
        .collect()
}

fn part_one(input: &str) -> u64 {
    let commands = parse_input(input);

    get_reachable_numbers(3, &commands).iter().sum()
}

fn part_two(input: &str) -> u64 {
    let commands = parse_input(input);

    get_reachable_numbers_part_2(&commands).iter().sum()
}

#[derive(Debug)]
enum Command {
    AppendDigit(u8),
    Multiply(u8),
    Divide(u8),
    SubstituteDigit(u8, u8),
    Octal,
    Backspace,
}

fn get_reachable_numbers(depth: usize, commands: &[Command]) -> HashSet<u64> {
    get_reachable_numbers_recursive(depth, &mut HashMap::new(), 0, commands)
}

fn get_reachable_numbers_recursive(
    depth: usize,
    cache: &mut HashMap<(usize, u64), HashSet<u64>>,
    state: u64,
    commands: &[Command],
) -> HashSet<u64> {
    let mut reachable_numbers: HashSet<u64> = HashSet::new();

    if let Some(cached_result) = cache.get(&(depth, state)) {
        return cached_result.clone();
    }

    // Base case
    if depth == 0 {
        reachable_numbers.insert(state);

        cache.insert((depth, state), reachable_numbers.clone());
        return reachable_numbers;
    }

    for command in commands {
        reachable_numbers.extend(&get_reachable_numbers_recursive(
            depth - 1,
            cache,
            apply_command(state, command),
            commands,
        ));
    }

    cache.insert((depth, state), reachable_numbers.clone());
    reachable_numbers
}

fn apply_command(state: u64, command: &Command) -> u64 {
    match command {
        Command::AppendDigit(digit) => state * 10 + *digit as u64,
        Command::Backspace => state / 10,
        Command::Multiply(digit) => state * *digit as u64,
        Command::Divide(digit) => state / *digit as u64,
        Command::SubstituteDigit(source_digit, destination_digit) => {
            let state = state.to_string();

            state
                .replace(&source_digit.to_string(), &destination_digit.to_string())
                .parse()
                .expect("Digit substitution went wrong somehow")
        }
        Command::Octal => {
            // This is a hack, but also the easiest way to convert into octal
            let output = format!("{state:o}");

            output
                .parse()
                .expect("Conversion into octal went wrong somehow")
        }
    }
}

fn get_reachable_numbers_part_2(commands: &[Command]) -> HashSet<u64> {
    let mut reached_numbers = HashSet::new();

    get_reachable_numbers_recursive_part_2(&mut reached_numbers, 0, commands);

    reached_numbers
}

fn get_reachable_numbers_recursive_part_2(
    reached_numbers: &mut HashSet<u64>,
    state: u64,
    commands: &[Command],
) {
    if reached_numbers.contains(&state) {
        return;
    }

    reached_numbers.insert(state);

    for command in commands {
        let new_state = apply_command(state, command);

        if new_state < 10000 {
            get_reachable_numbers_recursive_part_2(reached_numbers, new_state, commands);
        }
    }
}
