pub const START_ROM : u16 = 0x200;
const RAM_LENGTH : u16 = 0x1000;
const MAX_LENGTH_ROM : u16 = RAM_LENGTH-START_ROM+1;

type Sprite=[u8;5];
pub const SPRITES : [Sprite;16]=[
    [0xF0,0x90,0x90,0x90,0xF0], // 0
    [0x20,0x60,0x20,0x20,0x70], // 1
    [0xF0,0x10,0xF0,0x80,0xF0], // 2
    [0xF0,0x10,0xF0,0x10,0xF0], // 3
    [0x90,0x90,0xF0,0x10,0x10], // 4
    [0xF0,0x80,0xF0,0x10,0xF0], // 5
    [0xF0,0x80,0xF0,0x90,0xF0], // 6
    [0xF0,0x10,0x20,0x40,0x40], // 7
    [0xF0,0x90,0xF0,0x90,0xF0], // 8
    [0xF0,0x90,0xF0,0x10,0xF0], // 9
    [0xF0,0x90,0xF0,0x90,0x90], // A
    [0xE0,0x90,0xE0,0x90,0xE0], // B
    [0xF0,0x80,0x80,0x80,0xF0], // C
    [0xE0,0x90,0x90,0x90,0xE0], // D
    [0xF0,0x80,0xF0,0x80,0xF0], // E
    [0xF0,0x80,0xF0,0x80,0x80]  // F
    
];
pub struct BusError{
    pub addr : u16,
}
pub struct RomTooLarge{
    pub len : usize,
}


pub struct Bus{
    ram : [u8;RAM_LENGTH as usize],
}

impl Bus{
    pub fn new(rom: &[u8]) -> Result<Self,RomTooLarge>{
        let mut bus=Self{
            ram : [0;_],
            
        };
        bus.load_rom(rom)?;
        Ok(bus)
    }

    pub fn load_rom(&mut self,rom : &[u8]) -> Result<(),RomTooLarge> {
        if rom.len() > MAX_LENGTH_ROM as usize{
            return Err(RomTooLarge{len :rom.len()});
        }
        for i in 0..rom.len(){
            self.ram[(START_ROM as usize)+i]=rom[i];
        }
        for i_sprite in 0..16{
            let start_sprite=i_sprite*5;
            for i in 0..5{
                self.ram[start_sprite+i]=SPRITES[i_sprite][i];
            }
        }
        Ok(())
    }
    pub fn check_addr(addr:u16) -> Result<(),BusError>{
        if addr>=RAM_LENGTH{
            return Err(BusError { addr: addr});
        }
        Ok(())
    } 
    pub fn write(&mut self,addr:u16,data:u8) -> Result<(),BusError>{
        Self::check_addr(addr)?;
        self.ram[addr as usize]=data;
        Ok(())
       
    }

    pub fn read(&self,addr:u16) -> Result<u8,BusError>{
        return match Self::check_addr(addr){
            Err(err) => Err(err),
            Ok(_)=> Ok(self.ram[addr as usize]),
        };
       
    }
}