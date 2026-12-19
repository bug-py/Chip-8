use std::io;
use std::fs;
use crate::chip8_data::*;

pub struct Bus{
    ram : [u8;RAM_LENGTH as usize],
    pub display : [[bool;DISPLAY_WITH];DISPLAY_HEIGHT],
}

impl Bus{
    pub fn new() -> Self{
        Self{
            ram : [0;_],
            display : [[false;_];_]
        }
    }

    pub fn load_rom_file(&mut self,path_file : &str) -> Result<(),&'static str>{
        let rom= match fs::read(path_file){
            Ok(rom) => rom,
            Err(io_err) => {
                let str_error=match io_err.kind() {
                    io::ErrorKind::NotFound => "File not Found",
                    io::ErrorKind::PermissionDenied => "Permission denied",
                    _ => "I/O error",
                };
                return Err(str_error);
            }
       };
       self.load_rom(&rom)?;
       Ok(())
    }

    pub fn load_rom(&mut self,rom : &[u8]) -> Result<(),&'static str> {
        if rom.len() > MAX_LENGTH_ROM as usize{
            return Err("Program too large");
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
    pub fn check_adress(adress:u16) -> Result<(),&'static str>{
        if adress>=RAM_LENGTH{
            return Err("Memory access out of bounds");
        }
        Ok(())
    } 
    pub fn write(&mut self,adress:u16,data:u8) -> Result<(),&'static str>{
        Self::check_adress(adress)?;
        self.ram[adress as usize]=data;
        Ok(())
       
    }

    pub fn read(&self,adress:u16) -> Result<u8,&'static str>{
        return match Self::check_adress(adress){
            Err(err) => Err(err),
            Ok(_)=> Ok(self.ram[adress as usize]),
        };
       
    }
    pub fn place_sprite(&mut self,sprite_adress : u16,sprite_x : usize,sprite_y : usize,row : usize) -> Result<(),&'static str>{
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