use crate::bus::Bus;

pub struct GameBoy {
    bus: Bus,
}

impl GameBoy {
    pub fn new() -> Self {
        Self { bus: Bus::new() }
    }

    pub fn readByte(&self, addr: u16) -> u8 {
        self.bus.readByte(addr)
    }

    pub fn writeByte(&mut self, addr: u16, value: u8) {
        self.bus.writeByte(addr, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_default_wram_as_zero() {
        let gameboy = GameBoy::new();
        assert_eq!(gameboy.readByte(0xC000), 0);
    }

    #[test]
    fn can_write_and_read_wram() {
        let mut gameboy = GameBoy::new();
        gameboy.writeByte(0xC000, 0x42);
        assert_eq!(gameboy.readByte(0xC000), 0x42);
    }
}