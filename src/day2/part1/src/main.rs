use std::str::FromStr;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Instruction {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

type Waypoint = Instruction;

#[derive(Debug)]
struct IllegalInstruction(usize, char);

#[derive(Debug, Clone)]
struct Program(Vec<Instruction>);

impl FromStr for Program {
    type Err = IllegalInstruction;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut instr = vec![];
        for (n, i) in s.chars().enumerate() {
            instr.push(match i {
                'r' => Instruction::Red,
                'o' => Instruction::Orange,
                'y' => Instruction::Yellow,
                'g' => Instruction::Green,
                'b' => Instruction::Blue,
                'v' => Instruction::Violet,
                '\n' => continue,
                _ => return Err(IllegalInstruction(n, i)),
            });
        }

        Ok(Program(instr))
    }
}

impl FromIterator<Instruction> for Program {
    fn from_iter<T: IntoIterator<Item = Instruction>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[derive(Debug)]
struct Robot {
    cursor: usize,
    program: Program,
}

impl Robot {
    fn new(program: Program) -> Self {
        Self { cursor: 0, program }
    }

    fn run<'a, T: Iterator<Item = &'a Waypoint>>(&mut self, track: &mut T) -> usize {
        let prev_cursor = self.cursor;
        for instr in self.program.clone().0.into_iter() {
            // Move forward until you come upon the
            // waypoint indicated by the instruction
            while track.next() != Some(&instr) {
                self.cursor += 1;
            }
        }
        self.cursor - prev_cursor - 1
    }
}

fn main() {
    let program_file = std::fs::read_to_string("input").unwrap();
    let program = Program::from_str(&program_file).unwrap();
    let mut robot = Robot::new(program);
    let mut track = [
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ]
    .iter()
    .cycle();
    println!("{}", robot.run(&mut track));
}
