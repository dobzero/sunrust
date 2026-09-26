use crate::board::Board;
use crate::cpu::mips;

pub mod board;
pub mod cpu;

fn main() {
    let mut hw_board: Board = Board::new();

    let mut cpu = mips::Mips32::new(&mut hw_board);
    
    cpu.reset();
    cpu.step_once();

}
