use std::env;
use std::fs;

mod instructions;

const REG: [[&str; 8]; 2] = [
    ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"],
    ["ah", "cx", "dx", "bx", "sp", "bp", "si", "di"],
];

const ADDR_CALC: [&str; 8] = ["bx+si", "bx+di", "bp+si", "bp+di", "si", "di", "bp", "bx"];

#[derive(Debug)]
enum DecodeError {
    UnexpectedEoI,
}

fn process_instructions(
    instructions_stream: &mut crate::instructions::stream::InstructionStream,
) -> Result<(), DecodeError> {
    while let Some(current_byte) = instructions_stream.read_byte() {
        //MOVs
        //
        //Register/memory to/from register
        if (current_byte & 0b11111100) >> 2 == 0b100010 {
            let instruction_source = (current_byte & 0b0000010) >> 1;
            let data_width = current_byte & 0b0000001;

            let reg_byte = instructions_stream
                .read_byte()
                .ok_or(DecodeError::UnexpectedEoI)?;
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
                        let displacement = instructions_stream
                            .read_bytes::<2>()
                            .ok_or(DecodeError::UnexpectedEoI)?;
                        let direct_addres: u16 =
                            ((displacement[1] as u16) << 8) | (displacement[0] as u16);
                        if instruction_source == 1 {
                            instructions_stream.push_asm(
                                String::from("mov ") + register + ", " + &direct_addres.to_string(),
                            );
                        } else {
                            instructions_stream.push_asm(
                                String::from("mov ")
                                    + &direct_addres.to_string()
                                    + ", "
                                    + &register.to_string(),
                            );
                        }
                    } else {
                        let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];
                        if instruction_source == 1 {
                            instructions_stream.push_asm(
                                String::from("mov ")
                                    + &register.to_string()
                                    + ", "
                                    + "["
                                    + effective_addr_calculation
                                    + "]",
                            );
                        } else {
                            instructions_stream.push_asm(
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
                    let register = &REG[data_width as usize][reg as usize];
                    let disp_lo = instructions_stream
                        .read_byte()
                        .ok_or(DecodeError::UnexpectedEoI)?;
                    let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];

                    let displacement_string = match disp_lo {
                        0 => String::new(),
                        _ => "+".to_owned() + &disp_lo.to_string(),
                    };

                    let effective_address =
                        effective_addr_calculation.to_owned() + &displacement_string;

                    if instruction_source == 1 {
                        instructions_stream.push_asm(
                            String::from("mov ")
                                + &register.to_string()
                                + ", "
                                + "["
                                + &effective_address
                                + "]",
                        );
                    } else {
                        instructions_stream.push_asm(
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
                    let register = &REG[data_width as usize][reg as usize];
                    let displacement = instructions_stream
                        .read_bytes::<2>()
                        .ok_or(DecodeError::UnexpectedEoI)?;
                    let displacement_16bit = (displacement[1] as u16) << 8 | displacement[0] as u16;
                    let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];
                    let effective_address = effective_addr_calculation.to_owned()
                        + "+"
                        + &displacement_16bit.to_string();
                    if instruction_source == 1 {
                        instructions_stream.push_asm(
                            String::from("mov ")
                                + &register.to_string()
                                + ", "
                                + "["
                                + &effective_address
                                + "]",
                        );
                    } else {
                        instructions_stream.push_asm(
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
                    instructions_stream
                        .push_asm(String::from("mov ") + &format!("{}, {}", dest_reg, src_reg));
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
                let data = instructions_stream
                    .read_bytes::<2>()
                    .ok_or(DecodeError::UnexpectedEoI)?;
                println!("{:02X} {:02X}", data[1], data[0]);
                let data: u16 = (data[1] as u16) << 8 | data[0] as u16;
                instructions_stream.push_asm(
                    String::from("mov ") + &register.to_string() + ", " + &data.to_string(),
                );
            } else {
                let data: u8 = instructions_stream
                    .read_byte()
                    .ok_or(DecodeError::UnexpectedEoI)?;

                instructions_stream.push_asm(
                    String::from("mov ") + &register.to_string() + ", " + &data.to_string(),
                );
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
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("Number of arguments: {}", args.len());
    println!("Arguments: {:?}", args);

    let data: Vec<u8> = fs::read(&args[1]).expect("Filed not found");
    let mut instructions = crate::instructions::stream::InstructionStream::new(data);
    match process_instructions(&mut instructions) {
        Ok(()) => instructions.print_assembly(),
        Err(DecodeError::UnexpectedEoI) => {
            eprintln!("Error: Unexpected end of file, binary corruped?")
        }
    }
}
