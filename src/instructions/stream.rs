pub struct InstructionStream {
    instructions: Vec<u8>,
    index_instruction: usize,
    asm_instructions: Vec<String>,
}

impl InstructionStream {
    pub fn new(instructions: Vec<u8>) -> Self {
        Self {
            instructions,
            index_instruction: 0,
            asm_instructions: Vec::new(),
        }
    }
}

impl InstructionStream {
    pub fn read_byte(&mut self) -> Option<u8> {
        if self.index_instruction >= self.instructions.len() {
            return None;
        }
        let instruction = self.instructions[self.index_instruction];
        self.index_instruction += 1;
        Some(instruction)
    }

    pub fn read_bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let mut bytes = [0u8; N];
        let mut out_index = 0;
        if (N + self.index_instruction) >= self.instructions.len() {
            return None;
        }
        while out_index < N {
            bytes[out_index] = self.instructions[self.index_instruction];
            self.index_instruction += 1;
            out_index += 1;
        }
        Some(bytes)
    }

    pub fn push_asm(&mut self, asm_line: String) {
        self.asm_instructions.push(asm_line);
    }

    pub fn print_assembly(&self) {
        for instruction in &self.asm_instructions {
            println!("{}", instruction);
        }
    }
}
