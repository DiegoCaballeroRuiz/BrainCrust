use std::{collections::HashMap, io::{self, Write}};
use thiserror::Error;

type BrainCrustResult = Result<(), BrainCrustError>;

pub struct BrainCrust {
    // Where I am reading
    program: String,
    program_ptr: usize,

    // What I am running
    data: [u8; 1024],
    data_ptr: usize,

    // Control flow structure
    brackets: HashMap<usize, usize>,
}

impl BrainCrust {
    pub fn new(input: &str) -> io::Result<Self> {
        Ok(Self {
            program: input.to_string(),
            program_ptr: 0,

            data: [0; 1024],
            data_ptr: 0,

            brackets: HashMap::new(),
        })
    }

    pub fn run(&mut self) -> BrainCrustResult {
        self.preprocess_brackets()?;

        while self.program_ptr < self.program.len() {
            let instruction = self.program[self.program_ptr..]
                .chars()
                .next()
                .ok_or(BrainCrustError::UnexpectedEOF)?;

            match instruction {
                // Easy
                '>' => self.data_ptr = self.data_ptr.wrapping_add(1),
                '<' => self.data_ptr = self.data_ptr.wrapping_sub(1),
                '+' => self.data[self.data_ptr] = self.data[self.data_ptr].wrapping_add(1),
                '-' => self.data[self.data_ptr] = self.data[self.data_ptr].wrapping_sub(1),
                '.' => print!("{}", self.data[self.data_ptr] as char),

                // Harder
                ',' => self.parse_comma()?,
                '[' => self.parse_open_bracket()?,
                ']' => self.parse_closing_bracket()?,

                // Brainfuck just ignores anything else really
                _ => (),
            }

            self.program_ptr += 1;
        }

        println!();
        io::stdout().flush().unwrap();
        Ok(())
    }

    fn parse_comma(&mut self) -> BrainCrustResult {
        let mut input = String::default();
        io::stdin()
            .read_line(&mut input)
            .map_err(|_| BrainCrustError::InputError)?;

        let input: Vec<u8> = input.into();
        self.data[self.data_ptr] = *input.get(0).ok_or(BrainCrustError::InputError)?;

        Ok(())
    }

    fn parse_open_bracket(&mut self) -> BrainCrustResult {
        if self.data[self.data_ptr] == 0 {
            self.program_ptr = *self
                .brackets
                .get(&self.program_ptr)
                .ok_or(BrainCrustError::BadPreprocess)?;
        }

        Ok(())
    }

    fn parse_closing_bracket(&mut self) -> BrainCrustResult {
        if self.data[self.data_ptr] != 0 {
            self.program_ptr = *self
                .brackets
                .get(&self.program_ptr)
                .ok_or(BrainCrustError::BadPreprocess)?;
        }

        Ok(())
    }

    fn preprocess_brackets(&mut self) -> BrainCrustResult {
        let mut stack = Vec::new();
        let mut aux_program_ptr = 0;

        loop {
            let closest_open = &self.program[aux_program_ptr..]
                .find('[')
                .unwrap_or(self.program.len());
            let closest_closing = &self.program[aux_program_ptr..]
                .find(']')
                .unwrap_or(self.program.len());
            aux_program_ptr += std::cmp::min(*closest_open, *closest_closing);

            if aux_program_ptr >= self.program.len() {
                break;
            }

            let instruction = &self.program[aux_program_ptr..]
                .chars()
                .next()
                .ok_or(BrainCrustError::UnexpectedEOF)?;

            if *instruction == '[' {
                stack.push(aux_program_ptr);
            } else {
                let open_pos = stack
                    .pop()
                    .ok_or(BrainCrustError::MissingOpenBracket(aux_program_ptr))?;

                self.brackets.insert(aux_program_ptr, open_pos);
                self.brackets.insert(open_pos, aux_program_ptr);
            }

            aux_program_ptr += 1;
        }
        
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum BrainCrustError {
    #[error("Unexpected EOF found")]
    UnexpectedEOF,

    #[error("Could not read input after `,` instruction")]
    InputError,

    #[error("Mising `]` instruction after the `[` instruction located at program index {0}")]
    MissingClosingBracket(usize),

    #[error("Mising `[` instruction before the `]` instruction located at program index {0}")]
    MissingOpenBracket(usize),

    #[error("Something went wrong during the preprocessing of brackets")]
    BadPreprocess,
}
