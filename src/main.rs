use std::env;
use std::fs;

const REG: [[&str; 8]; 2] = [
    ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"],
    ["ah", "cx", "dx", "bx", "sp", "bp", "si", "di"],
];

const ADDR_CALC: [&str; 8] = ["bx+si", "bx+di", "bp+si", "bp+di", "si", "di", "bp", "bx"];

fn process_instructions(instructions: &[u8], decoded_instructions: &mut Vec<String>) {
    let mut byte_counter = 0;

    while byte_counter < instructions.len() {
        let current_byte = instructions[byte_counter];

        //MOVs
        //
        //Register/memory to/from register
        if (current_byte & 0b11111100) >> 2 == 0b100010 {
            let instruction_source = (current_byte & 0b0000010) >> 1;
            let data_width = current_byte & 0b0000001;

            byte_counter += 1;
            let reg_byte = instructions[byte_counter];
            let reg = (reg_byte & 0b00111000) >> 3;
            let rm_r = reg_byte & 0b00000111;
            let mod_r = (reg_byte & 0b11000000) >> 6;
            match mod_r {
                //check RM for addr calculation BX+SI or BX + DI, etc...
                0b0000 => {
                    let register = &REG[data_width as usize][reg as usize];

                    // RM=110 -> Direct address literal edge case...
                    if rm_r == 0b110 {
                        //16 bit displacement in this case
                        //ignore effective_addr_calculation since we take directly the address
                        byte_counter += 1;
                        let disp_lo: u8 = instructions[byte_counter];
                        byte_counter += 1;
                        let disp_hi: u8 = instructions[byte_counter];
                        let direct_addres: u16 = ((disp_hi as u16) << 8) | (disp_lo as u16);
                        if instruction_source == 1 {
                            decoded_instructions.push(
                                String::from("mov ") + register + ", " + &direct_addres.to_string(),
                            );
                        } else {
                            decoded_instructions.push(
                                String::from("mov ")
                                    + &direct_addres.to_string()
                                    + ", "
                                    + &register.to_string(),
                            );
                        }
                    } else {
                        let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];
                        if instruction_source == 1 {
                            decoded_instructions.push(
                                String::from("mov ")
                                    + &register.to_string()
                                    + ", "
                                    + "["
                                    + effective_addr_calculation
                                    + "]",
                            );
                        } else {
                            decoded_instructions.push(
                                String::from("mov ")
                                    + "["
                                    + effective_addr_calculation
                                    + "]"
                                    + ", "
                                    + &register.to_string(),
                            );
                        }
                    }
                }
                0b0001 => {
                    //Same as in 00 but we have a byte displacement to add to register in
                    //for example SI+0x02
                    byte_counter += 1;
                    let register = &REG[data_width as usize][reg as usize];
                    let disp_lo: u8 = instructions[byte_counter];
                    let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];

                    let displacement_string = match disp_lo {
                        0 => String::new(),
                        _ => "+".to_owned() + &disp_lo.to_string(),
                    };

                    let effective_address =
                        effective_addr_calculation.to_owned() + &displacement_string;

                    if instruction_source == 1 {
                        decoded_instructions.push(
                            String::from("mov ")
                                + &register.to_string()
                                + ", "
                                + "["
                                + &effective_address
                                + "]",
                        );
                    } else {
                        decoded_instructions.push(
                            String::from("mov ")
                                + "["
                                + &effective_address
                                + "]"
                                + ", "
                                + &register.to_string(),
                        );
                    }
                }
                0b0010 => {
                    byte_counter += 1;
                    let register = &REG[data_width as usize][reg as usize];
                    let disp_lo: u8 = instructions[byte_counter];
                    byte_counter += 1;
                    let disp_hi: u8 = instructions[byte_counter];
                    let displacement_16bit = (disp_hi as u16) << 8 | disp_lo as u16;
                    let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];
                    let effective_address = effective_addr_calculation.to_owned()
                        + "+"
                        + &displacement_16bit.to_string();
                    if instruction_source == 1 {
                        decoded_instructions.push(
                            String::from("mov ")
                                + &register.to_string()
                                + ", "
                                + "["
                                + &effective_address
                                + "]",
                        );
                    } else {
                        decoded_instructions.push(
                            String::from("mov ")
                                + "["
                                + &effective_address
                                + "]"
                                + ", "
                                + &register.to_string(),
                        );
                    }
                }
                0b0011 => {
                    //Register mode (no displacement)

                    let (dest_idx, src_idx) = if instruction_source == 1 {
                        (reg, rm_r)
                    } else {
                        (rm_r, reg)
                    };
                    let dest_reg = &REG[data_width as usize][dest_idx as usize];
                    let src_reg = &REG[data_width as usize][src_idx as usize];
                    decoded_instructions
                        .push(String::from("mov ") + &format!("{}, {}", dest_reg, src_reg));
                }
                _ => {
                    panic!("Non allowed value {}", mod_r);
                }
            }
        }
        //Immediate to register/memory
        else if (current_byte & 0b11111110) >> 1 == 0b1100011 {
        }
        //Immediate to register
        else if (current_byte & 0b11110000) >> 4 == 0b1011 {
            let data_width = (current_byte & 0b00001000) >> 3;
            let reg = current_byte & 0b00000111;
            let register = &REG[data_width as usize][reg as usize];
            if data_width == 1 {
                byte_counter += 1;
                let data1: u8 = instructions[byte_counter];
                byte_counter += 1;
                let data2: u8 = instructions[byte_counter];
                println!("{:02X} {:02X}", data2, data1);
                let data: u16 = (data2 as u16) << 8 | data1 as u16;
                decoded_instructions
                    .push(String::from("mov ") + &register.to_string() + ", " + &data.to_string());
            } else {
                byte_counter += 1;
                let data: u8 = instructions[byte_counter];
                decoded_instructions
                    .push(String::from("mov ") + &register.to_string() + ", " + &data.to_string());
            }
        }
        //Memory to accumulator
        else if (current_byte & 0b11111110) >> 1 == 0b1010000 {
        }
        //accumulator to memory
        else if (current_byte & 0b11111110) >> 1 == 0b1010001 {
        }
        //register/memory to segment register
        else if (current_byte & 0xFF) == 0b10001110 {
        }
        //segment register to register/memory
        else if (current_byte & 0xFF) == 0b10001100 {
        }

        byte_counter += 1;
    }
}

fn main() {
    let mut decoded_instructions: Vec<String> = Vec::new();
    let args: Vec<String> = env::args().collect();
    println!("Number of arguments: {}", args.len());
    println!("Arguments: {:?}", args);

    let data: Vec<u8> = fs::read(&args[1]).expect("Filed not found");

    process_instructions(&data, &mut decoded_instructions);

    for instruction in decoded_instructions {
        println!("{}", instruction);
    }
}
