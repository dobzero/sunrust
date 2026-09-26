pub struct Board {
    _total_memory : Vec<u8>, // Main RAM (first 64K reserved for BIOS)
    _spu_memory : Vec<u8>, // Sound RAM (Capture Buffers, ADPCM Data, Reverb Workspace)

    _v_ram_memory : Vec<u8>, // (Framebuffers, Textures, Palettes) (plus 2.5KB GPU Cache)

    bios_rom : Vec<u8>,
}

impl Board {
    pub(crate) fn new() -> Board {
        let total_memory : Vec<u8> = vec![0; 2048*1024];
        let spu_memory : Vec<u8> = vec![0; 512*1024];
        let v_ram_memory : Vec<u8> = vec![0; 1024*1024];
        let bios_rom : Vec<u8> = vec![0; 4096*1024];

        Self {
            _total_memory : total_memory,
            _spu_memory : spu_memory,
            _v_ram_memory : v_ram_memory,
            bios_rom
        }
    }
}

impl Board {
    pub fn read_u8(&self, addr : u32) -> u32 {
        self.bios_rom[(addr as usize)&0x3FFFFF] as u32
    }
}