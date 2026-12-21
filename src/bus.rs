use crate::chip8_data::*;
pub struct BusError{
    pub addr : u16,
}
pub struct RomTooLarge{
    pub len : usize,
}

pub struct Bus{
    ram : [u8;RAM_LENGTH as usize],
    pub display : [[bool;DISPLAY_WITH];DISPLAY_HEIGHT],
}

impl Bus{
    pub fn new(rom: &[u8]) -> Result<Self,RomTooLarge>{
        let mut bus=Self{
            ram : [0;_],
            display : [[false;_];_]
        };
        bus.load_rom(rom)?;
        Ok(bus)
    }

    pub fn load_rom(&mut self,rom : &[u8]) -> Result<(),RomTooLarge> {
        if rom.len() > MAX_LENGTH_ROM as usize{
            return Err(RomTooLarge{len :rom.len()});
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
    pub fn place_sprite(&mut self,sprite_addr : u16,sprite_x : u8,sprite_y : u8,row : u8) -> Result<bool,BusError>{
        let start_x = (sprite_x as usize) % DISPLAY_WITH;
        let start_y = (sprite_y as usize) % DISPLAY_HEIGHT;
        let mut collision =false;
        for row_i in 0..(row as usize){
            let y=start_y+row_i;
            if y >= DISPLAY_HEIGHT{
                break;
            }
            let row_pixel =self.read(sprite_addr +(row_i as u16))?;
            for column_i in 0..8{
                let x = start_x+column_i;
                if x >= DISPLAY_WITH {
                    break;
                }
                let pixel : bool = (row_pixel &  1 << (7-column_i)) > 0;
                if pixel {
                    if self.display[y][x] {
                        collision=true;
                    }
                    self.display[y][x]= !self.display[y][x];
                }
                
            }
        }
        Ok(collision)
    }
    pub fn clear_screen(&mut self){
        for y in 0..DISPLAY_HEIGHT{
            for x in 0..DISPLAY_WITH{
                self.display[y][x]=false;
            }
        }
    }
    
}