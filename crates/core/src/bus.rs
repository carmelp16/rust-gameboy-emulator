pub struct Bus {
    workRam: [u8; 0x2000],
}

impl Bus {
    pub fn new() -> Self {
        Self { workRam: [0; 0x2000] }
    }

    pub fn readByte(&self, addr: u16) -> u8 {
        match addr {
            0xC000..=0xDFFF => self.workRam[(addr - 0xC000) as usize],
            _ => 0xFF,
        }
    }

    pub fn writeByte(&mut self, addr: u16, value: u8) {
        match addr {
            0xC000..=0xDFFF => self.workRam[(addr - 0xC000) as usize] = value,
            _ => {}
        }
    }
}