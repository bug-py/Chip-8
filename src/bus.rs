use std::io;
use std::fs;
use crate::sprite;

const RAM_LENGTH : usize = 0x1000;
const START_ROM : usize = 0x200;
const MAX_LENGTH_ROM : usize = RAM_LENGTH-START_ROM+1;


pub struct Bus{
    ram : [u8;RAM_LENGTH],
}

impl Bus{
    pub fn new() -> Self{
        Self{
            ram : [0;_]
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
        if rom.len() > MAX_LENGTH_ROM{
            return Err("Program too large");
        }
        for i in 0..rom.len(){
            self.ram[START_ROM+i]=rom[i];
        }
        for i_sprite in 0..16{
            let start_sprite=i_sprite*5;
            for i in 0..5{
                self.ram[start_sprite+i]=sprite::SPRITES[i_sprite][i];
            }
        }
        Ok(())
    }

    pub fn write(&mut self,adress:u16,data:u8) -> Result<(),&'static str>{
        let adress = usize::from(adress);
        if adress>=RAM_LENGTH {
            return Err("Acces memory out of bound");
        }
        self.ram[adress]=data;
        Ok(())
    }
    
    pub fn read(&self,adress:u16) -> Result<u8,&'static str>{
        let adress = usize::from(adress);
        if adress>=RAM_LENGTH {
            return Err("Acces memory out of bound");
        }
        Ok(self.ram[adress])
    }
    
}