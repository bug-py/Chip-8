use std::io;
use std::fs;
use crate::sprite;

pub struct Memory{
    pub ram : [u8;4096],
    pub stack : [u16;16]
}
impl Memory{
  
    pub fn load_rom_file(path_file : &str) -> Result<Self,&'static str>{
        let program= match fs::read(path_file){
            Ok(program) => program,
            Err(io_err) => {
                let str_error=match io_err.kind() {
                    io::ErrorKind::NotFound => "File not Found",
                    io::ErrorKind::PermissionDenied => "Permission denied",
                    _ => "I/O error",
                };
                return Err(str_error);
            }
       };
       Ok(Self::load_program(program)?)
    }
    pub fn load_program(program : Vec<u8>) -> Result<Self,&'static str> {
        if program.len() > 3583{
            return Err("Program too large (exceeding 3583 bytes)");
        }
        let mut memory = Self{
            ram : [0;_],
            stack : [0;_]
        };
        for i_sprite in 0..16{
            let start_sprite=i_sprite*5;
            for i in 0..5{
                memory.ram[start_sprite+i]=sprite::SPRITES[i_sprite][i];
            }
        }
        for i in 0..program.len(){
            memory.ram[0x200+i]=program[i];
        }
        Ok(memory)
    }
    
}