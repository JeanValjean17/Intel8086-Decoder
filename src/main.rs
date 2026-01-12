use std::env;
use std::fs;

#[repr(u8)]
enum Instruction {
    MOV = 0b00100010,
}

impl Instruction {
    fn from_u8(value: u8) -> Option<Self> {
        match value {
            0b00100010 => Some(Instruction::MOV),
            _ => None,
        }
    }
}

const REG: [[&str; 8]; 2] = [
    ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"],
    ["ah", "cx", "dx", "bx", "sp", "bp", "si", "di"],
];

fn process_instructions(instructions: &[u8]) {
    let mut byte_counter = 0;

    while byte_counter < instructions.len() {
        let current_byte = instructions[byte_counter];
        let current_instruction = (current_byte & 0b11111100) >> 2;

        match Instruction::from_u8(current_instruction) {
            Some(Instruction::MOV) => {
                let instruction_source = (current_byte & 0b0000010) >> 1;
                let data_width = current_byte & 0b0000001;

                byte_counter += 1;
                let reg_byte = instructions[byte_counter];

                //Assume mor_r = 0b0011 = 3d, for now.
                let mod_r = (reg_byte & 0b11000000) >> 6;

                let reg = (reg_byte & 0b00111000) >> 3;
                let rm_r = reg_byte & 0b00000111;

                let (dest_idx, src_idx) = if instruction_source == 1 {
                    (reg, rm_r)
                } else {
                    (rm_r, reg)
                };
                let dest_reg = &REG[data_width as usize][dest_idx as usize];
                let src_reg = &REG[data_width as usize][src_idx as usize];
                println!("mov {}, {}", dest_reg, src_reg);
            }
            _ => println!("?????"),
        }
        byte_counter += 1;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("Number of arguments: {}", args.len());
    println!("Arguments: {:?}", args);

    let data: Vec<u8> = fs::read(&args[1]).expect("Filed not found");

    process_instructions(&data);
}
