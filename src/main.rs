use std::env;
use std::fs;

mod instructions;

const REG: [[&str; 8]; 2] = [
    ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"],
    ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"],
];

const ADDR_CALC: [&str; 8] = ["bx+si", "bx+di", "bp+si", "bp+di", "si", "di", "bp", "bx"];

#[derive(Debug)]
enum DecodeError {
    UnexpectedEoI,
    UnexpectedModRValue,
}

fn decode_modrm(
    mnemonic: String,
    instruction_source: u8,
    data_width: u8,
    instructions_stream: &mut crate::instructions::stream::InstructionStream,
) -> Result<(), DecodeError> {
    let reg_byte = instructions_stream
        .read_byte()
        .ok_or(DecodeError::UnexpectedEoI)?;
    let reg = (reg_byte & 0b00111000) >> 3;
    let rm_r = reg_byte & 0b00000111;
    let mod_r = (reg_byte & 0b11000000) >> 6;

    match mod_r {
        0b0000 => {
            let register = &REG[data_width as usize][reg as usize];

            // RM=110 -> Direct address literal edge case...
            if rm_r == 0b110 {
                //16 bit displacement in this case
                //ignore effective_addr_calculation since we take directly the address
                let displacement = instructions_stream
                    .read_bytes::<2>()
                    .ok_or(DecodeError::UnexpectedEoI)?;

                let direct_addres: i16 =
                    (((displacement[1] as u16) << 8) | (displacement[0] as u16)) as i8 as i16;
                if instruction_source == 1 {
                    instructions_stream
                        .push_asm(mnemonic + " " + register + ", " + &direct_addres.to_string());
                } else {
                    instructions_stream.push_asm(
                        mnemonic + " " + &direct_addres.to_string() + ", " + &register.to_string(),
                    );
                }
                Ok(())
            } else {
                let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];
                if instruction_source == 1 {
                    instructions_stream.push_asm(
                        mnemonic
                            + " "
                            + &register.to_string()
                            + ", "
                            + "["
                            + effective_addr_calculation
                            + "]",
                    );
                } else {
                    instructions_stream.push_asm(
                        mnemonic
                            + " "
                            + "["
                            + effective_addr_calculation
                            + "]"
                            + ", "
                            + &register.to_string(),
                    );
                }
                Ok(())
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

            // instructions_stream.push_asm(format!("{:b}", disp_lo));
            let displacement_string = match disp_lo {
                0 => String::new(),
                _ => "+".to_owned() + &disp_lo.to_string(),
            };
            //
            // let effective_address = effective_addr_calculation.to_owned() + &displacement_string;

            if instruction_source == 1 {
                instructions_stream.push_asm(format!(
                    "{} {}, [{}{}]",
                    mnemonic, register, effective_addr_calculation, displacement_string
                ));
                // instructions_stream.push_asm(
                //     mnemonic + " " + &register.to_string() + ", " + "[" + &effective_address + "]",
                // );
            } else {
                instructions_stream.push_asm(format!(
                    "{} [{}{}], {}",
                    mnemonic, effective_addr_calculation, displacement_string, register
                ));
                // instructions_stream.push_asm(
                //     mnemonic + " " + "[" + &effective_address + "]" + ", " + &register.to_string(),
                // );
            }
            Ok(())
        }
        0b0010 => {
            let register = &REG[data_width as usize][reg as usize];
            let displacement = instructions_stream
                .read_bytes::<2>()
                .ok_or(DecodeError::UnexpectedEoI)?;
            // instructions_stream.push_asm(format!("{:b} {:b}", displacement[1], displacement[0]));

            let displacement_16bit = ((displacement[1] as u16) << 8 | displacement[0] as u16);
            let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];
            let effective_address =
                effective_addr_calculation.to_owned() + "+" + &displacement_16bit.to_string();
            if instruction_source == 1 {
                instructions_stream.push_asm(
                    mnemonic + " " + &register.to_string() + ", " + "[" + &effective_address + "]",
                );
            } else {
                instructions_stream.push_asm(
                    mnemonic + " " + "[" + &effective_address + "]" + ", " + &register.to_string(),
                );
            }
            Ok(())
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
            instructions_stream.push_asm(mnemonic + " " + &format!("{}, {}", dest_reg, src_reg));
            Ok(())
        }
        _ => {
            return Err(DecodeError::UnexpectedModRValue);
        }
    }
}

fn decode_immediate_to_rm(
    current_byte: u8,
    instructions_stream: &mut crate::instructions::stream::InstructionStream,
) -> Result<(), DecodeError> {
    let reg_byte = instructions_stream
        .read_byte()
        .ok_or(DecodeError::UnexpectedEoI)?;
    let mod_r = (reg_byte & 0b11000000) >> 6;
    let reg = (reg_byte & 0b00111000) >> 3;
    let rm_r = reg_byte & 0b00000111;

    let sign = (current_byte & 0b00000010) >> 1;
    let data_width = current_byte & 0b00000001;
    // instructions_stream.push_asm(format!("{:b}", reg_byte));

    let mnemonic = match reg {
        0b101 => "sub",
        0b000 => "add",
        0b111 => "cmp",
        _ => panic!("Unknown arithmetic op: {}", reg),
    };

    let size_prefix = if mod_r != 0b11 {
        if data_width == 1 { "word" } else { "byte" }
    } else {
        ""
    };

    let left_operand: String = match mod_r {
        //no displacement
        0b00 => {
            if rm_r == 0b110 {
                let displacement = instructions_stream
                    .read_bytes::<2>()
                    .ok_or(DecodeError::UnexpectedEoI)?;
                let direct_address: u16 =
                    ((displacement[1] as u16) << 8) | (displacement[0] as u16);
                Ok(format!("[{}]", direct_address))
            } else {
                Ok(format!("[{}]", &ADDR_CALC[rm_r as usize]))
            }
        }
        //8 bit displacement
        0b01 => {
            let disp_lo = instructions_stream
                .read_byte()
                .ok_or(DecodeError::UnexpectedEoI)? as i8 as i16;
            let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];

            Ok(format!("[{}{}]", effective_addr_calculation, disp_lo))
        }
        // 16 bit displacement
        0b10 => {
            let displacement = instructions_stream
                .read_bytes::<2>()
                .ok_or(DecodeError::UnexpectedEoI)?;

            let displacement_16bit =
                ((displacement[1] as u16) << 8 | displacement[0] as u16) as i16;
            let effective_addr_calculation: &str = &ADDR_CALC[rm_r as usize];

            Ok(format!(
                "[{}{}]",
                effective_addr_calculation, displacement_16bit
            ))
        }
        // register
        0b11 => {
            let register = &REG[data_width as usize][rm_r as usize];
            Ok(format!("{}", register))
        }
        _ => Err(DecodeError::UnexpectedEoI),
    }?;

    let immediate: i16 = match (sign, data_width) {
        (0, 0) => {
            let byte = instructions_stream
                .read_byte()
                .ok_or(DecodeError::UnexpectedEoI)? as i16;
            byte
        }
        (0, 1) => {
            let bytes = instructions_stream
                .read_bytes::<2>()
                .ok_or(DecodeError::UnexpectedEoI)?;

            let word = (bytes[1] as i16) << 8 | bytes[0] as i16;
            word
        }
        (1, _) => {
            let byte = instructions_stream
                .read_byte()
                .ok_or(DecodeError::UnexpectedEoI)? as i8 as i16;
            byte
        }
        _ => panic!("unreachable"),
    };

    let instruction: String = match size_prefix {
        "" => {
            format!("{} {}, {}", mnemonic, left_operand, immediate)
        }
        _ => {
            format!(
                "{} {} {}, {}",
                mnemonic, size_prefix, left_operand, immediate
            )
        }
    };
    instructions_stream.push_asm(instruction);

    Ok(())
}

fn imm_from_accum(
    mnemonic: String,
    data_width: u8,
    instructions_stream: &mut crate::instructions::stream::InstructionStream,
) -> Result<(), DecodeError> {
    match data_width {
        0 => {
            let immediate = instructions_stream
                .read_byte()
                .ok_or(DecodeError::UnexpectedEoI)? as i8 as i16;
            instructions_stream.push_asm(format!("{} {}, {}", mnemonic, "al", immediate));
        }
        1 => {
            let data = instructions_stream
                .read_bytes::<2>()
                .ok_or(DecodeError::UnexpectedEoI)?;
            let immediate: i16 = (((data[1] as u16) << 8) | (data[0] as u16)) as i16;
            instructions_stream.push_asm(format!("{} {}, {}", mnemonic, "ax", immediate));
        }
        _ => {
            return Err(DecodeError::UnexpectedModRValue);
        }
    }
    Ok(())
}

fn conditional_jump(
    mnemonic: String,
    instructions_stream: &mut crate::instructions::stream::InstructionStream,
) -> Result<(), DecodeError> {
    let jump = instructions_stream
        .read_byte()
        .ok_or(DecodeError::UnexpectedEoI)? as i8 as i16;
    instructions_stream.push_asm(format!("{} {}", mnemonic, jump));
    Ok(())
}

fn process_instructions(
    instructions_stream: &mut crate::instructions::stream::InstructionStream,
) -> Result<(), DecodeError> {
    while let Some(current_byte) = instructions_stream.read_byte() {
        let opcode_8 = current_byte;
        let opcode_7 = (current_byte & 0b11111110) >> 1;
        let opcode_6 = (current_byte & 0b11111100) >> 2;
        let opcode_4 = (current_byte & 0b11110000) >> 4;

        let instruction_source = (current_byte & 0b0000010) >> 1;
        let data_width = current_byte & 0b00000001;

        // instructions_stream.push_asm(format!("current byte: {:b}", current_byte));

        match opcode_8 {
            0b01110100 => {
                conditional_jump(String::from("je"), instructions_stream)?;
            }
            0b01111100 => {
                conditional_jump(String::from("jl"), instructions_stream)?;
            }
            0b01111110 => {
                conditional_jump(String::from("jle"), instructions_stream)?;
            }
            0b01110010 => {
                conditional_jump(String::from("jb"), instructions_stream)?;
            }
            0b01110110 => {
                conditional_jump(String::from("jbe"), instructions_stream)?;
            }
            0b01111010 => {
                conditional_jump(String::from("jp"), instructions_stream)?;
            }
            0b01110000 => {
                conditional_jump(String::from("jo"), instructions_stream)?;
            }
            0b01111000 => {
                conditional_jump(String::from("js"), instructions_stream)?;
            }
            0b01110101 => {
                conditional_jump(String::from("jne"), instructions_stream)?;
            }
            0b01111101 => {
                conditional_jump(String::from("jnl"), instructions_stream)?;
            }
            0b01111111 => {
                conditional_jump(String::from("jnle"), instructions_stream)?;
            }
            0b01110011 => {
                conditional_jump(String::from("jnb"), instructions_stream)?;
            }
            0b01110111 => {
                conditional_jump(String::from("jnbe"), instructions_stream)?;
            }
            0b01111011 => {
                conditional_jump(String::from("jnp"), instructions_stream)?;
            }
            0b01110001 => {
                conditional_jump(String::from("jno"), instructions_stream)?;
            }
            0b01111001 => {
                conditional_jump(String::from("jns"), instructions_stream)?;
            }
            0b11100010 => {
                conditional_jump(String::from("loop"), instructions_stream)?;
            }
            0b11100001 => {
                conditional_jump(String::from("loopz"), instructions_stream)?;
            }
            0b11100000 => {
                conditional_jump(String::from("loopnz"), instructions_stream)?;
            }
            0b11100011 => {
                conditional_jump(String::from("jcxz"), instructions_stream)?;
            }
            _ => match opcode_7 {
                0b10 => imm_from_accum(String::from("add"), data_width, instructions_stream)?,
                0b10110 => imm_from_accum(String::from("sub"), data_width, instructions_stream)?,
                0b11110 => imm_from_accum(String::from("cmp"), data_width, instructions_stream)?,
                _ => match opcode_6 {
                    0b100010 => decode_modrm(
                        String::from("mov"),
                        instruction_source,
                        data_width,
                        instructions_stream,
                    )?,
                    0b000000 => decode_modrm(
                        String::from("add"),
                        instruction_source,
                        data_width,
                        instructions_stream,
                    )?,
                    0b001010 => decode_modrm(
                        String::from("sub"),
                        instruction_source,
                        data_width,
                        instructions_stream,
                    )?,
                    0b001110 => decode_modrm(
                        String::from("cmp"),
                        instruction_source,
                        data_width,
                        instructions_stream,
                    )?,
                    0b100000 => {
                        decode_immediate_to_rm(current_byte, instructions_stream)?;
                    }
                    _ => match opcode_4 {
                        0b1011 => {
                            let data_width = (current_byte & 0b00001000) >> 3;
                            let reg = current_byte & 0b00000111;
                            let register = &REG[data_width as usize][reg as usize];
                            if data_width == 1 {
                                let data = instructions_stream
                                    .read_bytes::<2>()
                                    .ok_or(DecodeError::UnexpectedEoI)?;
                                let data = (data[1] as u16) << 8 | data[0] as u16;
                                instructions_stream.push_asm(
                                    String::from("mov ")
                                        + &register.to_string()
                                        + ", "
                                        + &data.to_string(),
                                );
                            } else {
                                let data = instructions_stream
                                    .read_byte()
                                    .ok_or(DecodeError::UnexpectedEoI)?
                                    as i8 as i16;

                                instructions_stream.push_asm(
                                    String::from("mov ")
                                        + &register.to_string()
                                        + ", "
                                        + &data.to_string(),
                                );
                            }
                        }
                        _ => (),
                    },
                },
            },
        }
        //MOVs
        //
        //Register/memory to/from register
        // if (current_byte & 0b11111100) >> 2 == 0b100010 {
        // }
        // //Immediate to register/memory
        // else if (current_byte & 0b11111110) >> 1 == 0b1100011 {
        // }
        // //Immediate to register
        // else if (current_byte & 0b11110000) >> 4 == 0b1011 {
        // }
        // //Memory to accumulator
        // else if (current_byte & 0b11111110) >> 1 == 0b1010000 {
        // }
        // //accumulator to memory
        // else if (current_byte & 0b11111110) >> 1 == 0b1010001 {
        // }
        // //register/memory to segment register
        // else if (current_byte & 0xFF) == 0b10001110 {
        // }
        // //segment register to register/memory
        // else if (current_byte & 0xFF) == 0b10001100 {
        // }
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
        Err(DecodeError::UnexpectedEoI | DecodeError::UnexpectedModRValue) => {
            eprintln!("Error: Unexpected end of file, binary corruped?")
        }
    }
}
