use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read input file");

    println!("Part one: {}", part_one(&input));
    println!("Part two: {}", part_two(&input));
}

fn parse_input(input: &str) -> Vec<Vec<Instruction>> {
    input
        .lines()
        .map(|barcode| {
            barcode
                .chars()
                .map(|raw_instruction| {
                    char_to_instruction(&raw_instruction)
                        .expect("Invalid instruction in input file")
                })
                .collect()
        })
        .collect()
}

fn part_one(input: &str) -> u32 {
    let barcodes = parse_input(input);

    barcodes
        .iter()
        .fold(0, |sum, barcode| sum + calculate_printing_cost(barcode))
}

fn part_two(input: &str) -> u32 {
    let barcode = parse_input(input).concat();

    calculate_printing_cost(&barcode)
}

#[derive(Debug, PartialEq, Clone)]
enum Instruction {
    Wildcard,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const COLORS: [Instruction; 6] = [
    Instruction::Red,
    Instruction::Orange,
    Instruction::Yellow,
    Instruction::Green,
    Instruction::Blue,
    Instruction::Violet,
];

fn char_to_instruction(input: &char) -> Option<Instruction> {
    match input {
        '?' => Some(Instruction::Wildcard),
        'r' => Some(Instruction::Red),
        'o' => Some(Instruction::Orange),
        'y' => Some(Instruction::Yellow),
        'g' => Some(Instruction::Green),
        'b' => Some(Instruction::Blue),
        'v' => Some(Instruction::Violet),
        _ => None,
    }
}

fn calculate_printing_cost(barcode: &[Instruction]) -> u32 {
    for program_length in 1..barcode.len() {
        if program_works(&barcode[..program_length], barcode) {
            return program_length as u32;
        }
    }

    barcode.len() as u32
}

fn program_works(printer_program: &[Instruction], barcode: &[Instruction]) -> bool {
    for (idx, barcode_color) in barcode.iter().enumerate() {
        let current_program_index = idx % printer_program.len();
        let current_instruction = &printer_program[current_program_index];

        // A wildcard in the barcode is always satisfied, so just skip to the next iteration
        if *barcode_color == Instruction::Wildcard {
            continue;
        }

        // Meanwhile, wildcards in the program are more complicated to handle
        if *current_instruction == Instruction::Wildcard {
            // Bruteforce all possible colors. Only fail the match if none work.
            for replacement_color in COLORS {
                let program_with_replaced_wildcard = [
                    &printer_program[..current_program_index],
                    &[replacement_color],
                    &printer_program[current_program_index + 1..],
                ]
                .concat();

                if program_works(&program_with_replaced_wildcard, barcode) {
                    return true;
                }
            }

            return false;
        }

        if *barcode_color != *current_instruction {
            return false;
        }
    }

    true
}
