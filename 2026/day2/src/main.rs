use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read input file");

    println!("Part one: {}", part_one(&input));
    println!("Part two: {}", part_two(&input));
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .chars()
        .map(|raw_instruction| {
            char_to_instruction(&raw_instruction).expect("Invalid instruction in input file")
        })
        .collect()
}

fn part_one(input: &str) -> u32 {
    let program = parse_input(input);

    calculate_program_distance(&program)
}

fn part_two(input: &str) -> u32 {
    let mut program = parse_input(input);

    // To maximize the distance, we want to sort by reverse index order, while keeping the
    // instructions of the same category as the one in the starting state at the start.
    //
    // So, we want to sort by RVBGYO
    program.sort_unstable_by(|a, b| {
        if *a == *b {
            return std::cmp::Ordering::Equal;
        }

        // Put all the `Instruction::Red`s at the start
        if *a == Instruction::Red {
            return std::cmp::Ordering::Less;
        }
        if *b == Instruction::Red {
            return std::cmp::Ordering::Greater;
        }

        let index_a = instruction_to_idx(a);
        let index_b = instruction_to_idx(b);

        // Reverse index order
        index_b.cmp(&index_a)
    });

    calculate_program_distance(&program)
}

#[derive(Debug, PartialEq)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn char_to_instruction(input: &char) -> Option<Instruction> {
    match input {
        'r' => Some(Instruction::Red),
        'o' => Some(Instruction::Orange),
        'y' => Some(Instruction::Yellow),
        'g' => Some(Instruction::Green),
        'b' => Some(Instruction::Blue),
        'v' => Some(Instruction::Violet),
        _ => None,
    }
}

fn instruction_to_idx(input: &Instruction) -> u32 {
    match input {
        Instruction::Red => 0,
        Instruction::Orange => 1,
        Instruction::Yellow => 2,
        Instruction::Green => 3,
        Instruction::Blue => 4,
        Instruction::Violet => 5,
    }
}

fn calculate_instruction_distance(state: &Instruction, target: &Instruction) -> u32 {
    let mut distance = instruction_to_idx(target) as i32 - instruction_to_idx(state) as i32;

    if distance <= 0 {
        distance += 6;
    }

    distance as u32
}

fn calculate_program_distance(program: &Vec<Instruction>) -> u32 {
    let mut total_distance = 0;

    let mut current_position = &Instruction::Red;

    for instruction in program {
        total_distance += calculate_instruction_distance(current_position, instruction);

        current_position = instruction;
    }

    total_distance
}
