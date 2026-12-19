use crate::chip8_data::*;
pub enum BusError{
    InvalidAddr(u16),
    RomTooLarge(usize),
}
impl BusError{
    pub fn get_str(&self) -> String {
        match self{
            Self::InvalidAddr(addr) => format!("invalid address {addr:#06X}"),
            Self::RomTooLarge(rom_length) => format!("ROM too large {rom_length} , exceeds {MAX_LENGTH_ROM}"),
        }
    } 
}
pub struct Bus{
    ram : [u8;RAM_LENGTH as usize],
    pub display : [[bool;DISPLAY_WITH];DISPLAY_HEIGHT],
}

impl Bus{
    pub fn new(rom: &[u8]) -> Result<Self,BusError>{
        let mut bus=Self{
            ram : [0;_],
            display : [[false;_];_]
        };
        bus.load_rom(rom)?;
        Ok(bus)
    }

    pub fn load_rom(&mut self,rom : &[u8]) -> Result<(),BusError> {
        if rom.len() > MAX_LENGTH_ROM as usize{
            return Err(BusError::RomTooLarge(rom.len()));
        }
        self.clear_screen();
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
            return Err(BusError::InvalidAddr(addr));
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
    pub fn place_sprite(&mut self,sprite_adress : u16,sprite_x : u8,sprite_y : u8,row : u8) -> Result<(),BusError>{
        let sprite_x : usize =sprite_x.into();
        let sprite_y : usize= sprite_y.into();
        let row : usize = row.into();
        for row_i in 0..row{
            let row_adress : u16 = sprite_adress +(row_i as u16);
            let pixels =self.read(row_adress)?;
            for pixel_i in 0..8{
                let x:usize=(sprite_x+pixel_i)%DISPLAY_WITH;
                let y:usize=(sprite_y+row_i)%DISPLAY_HEIGHT;
                let mask_bit  = pixels & (1 << (7-pixel_i));
                let pixel : bool = (pixels & mask_bit)>0 ;
                if pixel {
                    self.display[y][x]= !self.display[y][x]  ;
                }
                
            }
        }
        Ok(())
    }
    pub fn clear_screen(&mut self){
        for y in 0..DISPLAY_HEIGHT{
            for x in 0..DISPLAY_WITH{
                self.display[y][x]=false;
            }
        }
    }
    
}