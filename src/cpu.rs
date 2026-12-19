use crate::chip8_data::{START_ROM,RAM_LENGTH};
use crate::bus::Bus;
#[allow(non_snake_case)]
pub struct Cpu{
    V : [u8;16],
    I : u16,
    PC : u16,
    SP : u8,
    stack : [u16;16],

    DT : u16,
    ST : u16,
}
impl Cpu{
    pub fn new() -> Self{
        Self{
            V : [0;_],
            I : 0,
            PC : START_ROM ,
            SP : 0,
            stack : [0;_],
            DT : 0,
            ST : 0,

        }
    }
    pub fn cycle(&mut self,bus :&mut Bus) -> Result<(),&'static str> {
        let instruction = u16::from_be_bytes([bus.read(self.PC)?,bus.read(self.PC+1)?]);
        match instruction & 0xF000{
            0x0000 => match instruction {

                    0x00E0 => bus.clear_screen(),

                    0x00EE => {
                        // RET 
                        if self.SP==0 {
                            return Err("Empty stack");
                        }
                        self.SP-=1;
                        self.PC=self.stack[self.SP as usize];
                        return Ok(());
                    },

                    _ => return Err("Opcode invalid"),
            },
            0x1000 => {
                // JP
                self.jmp(instruction)?;
                return Ok(());
            }
            0x2000 => {
                // CALL
                if self.SP>=16{
                    return Err("Stack full")
                }
                self.stack[self.SP as usize]=self.PC;
                self.jmp(instruction)?;
                self.SP+=1;

                return Ok(());
            }
            0x3000 =>{
                // SE
                let (register,value)=self.extract_register_value(instruction)?;
                if *register==value{
                    self.PC+=2;
                }
            } 
            0x4000 =>{
                // SNE
                let (register,value)=self.extract_register_value(instruction)?;
                if *register!=value{
                    self.PC+=2;
                }
            }
            0x6000 =>{
                // LD
                let (register,value)=self.extract_register_value(instruction)?;
                *register=value;
            }
            0xA000 =>{
                let value = instruction & 0x0FFF;
                self.I=value;
            }
            0xD000 =>{
                bus.place_sprite(self.I,(self.V[((instruction & 0x0F00) >> 8) as usize]) as usize,(self.V[((instruction & 0x00F0) >> 4) as usize]) as usize,(instruction & 0x000F) as usize)?;
            }
            _ => return Err("Opcode invalid"),

        };
        self.PC+=2;
        Ok(())
    }
    fn extract_register_value(&mut self,instruction:u16) -> Result<(&mut u8,u8),&'static str>{
        let i_register : usize = ((instruction & 0x0F00) >> 8).into();
        let value  = instruction as u8;
        if i_register == 15{
            return Err("Invalid register");
        }
        Ok((&mut self.V[i_register],value))
    }
    fn jmp(&mut self,instruction:u16) -> Result<(),&'static str>{
        let adress : u16 = instruction & 0x0FFF;
        self.PC=adress;
        Ok(())
    }


    
}