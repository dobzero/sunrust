use crate::board::Board;

pub struct Mips32<'a> {
    board: &'a mut Board,
    pc_v_addr: u32
}

impl Mips32<'_> {
    pub fn new(board : &mut Board) -> Mips32<'_> {
        Mips32 {
            board,
            pc_v_addr: 0
        }
    }

    pub fn reset(&mut self) {
        self.pc_v_addr = 0x00;
    }

    fn read_u32(&self, address: u32) -> u32 {
            self.board.read_u8(address) |
            self.board.read_u8(address+1) << 8 |
            self.board.read_u8(address+2) << 16 |
            self.board.read_u8(address+3) << 24
    }
    fn fetch_next(&mut self) -> u32 {
        let next = self.read_u32(self.pc_v_addr);
        self.pc_v_addr = self.pc_v_addr.wrapping_add(4);
        next
    }

    pub fn step_once(&mut self) -> u32 {
        let _inst_pc = self.fetch_next();
        4
    }
}