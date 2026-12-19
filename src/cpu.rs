use crate::chip8_data::{START_ROM,RAM_LENGTH};
use crate::bus::{Bus,BusError};

struct Instruction{
    current : u16,
    opcode : u16,
    addr : u16,
    value : u8,
    x : u8,
    y : u8,
    n : u8,
}
impl Instruction{
    pub fn new(high_byte :u8,low_byte : u8) -> Self{
        let instruction =u16::from_be_bytes([high_byte,low_byte]);
        Self{
            current : instruction,
            opcode  : instruction & 0xF000,
            addr    : instruction & 0x0FFF,
            value   : (instruction & 0x00FF) as u8,
            x       : ((instruction & 0x0F00) >> 8 ) as u8 ,
            y       : ((instruction & 0x00F0) >> 4 )as u8,     
            n       : (instruction & 0x000F) as u8,   
        }
    }
}
pub enum CpuError{
    InvalidOpcode(u16,u16),
    FetchOutOfBounds(BusError),
    SpriteOutOfBounds(u16,BusError),
    StackFull(u16),
    StackEmpty(u16),
    RegisterInvalid(u16),
}
impl CpuError{
    pub fn get_str(&self) -> String{
        match self{
            Self::InvalidOpcode(addr,instruction) =>   format!("At address {addr:#06X}, unknown instruction {instruction:#06X}"),
            Self::FetchOutOfBounds(bus_error) =>       format!("The CPU attempted to execute an instruction from the {}.",bus_error.get_str()),
            Self::SpriteOutOfBounds(addr,bus_error) => format!("At instruction address {addr:#06X}, {} was encountered while attempting to display a sprite.",bus_error.get_str()),
            Self::StackFull(addr) =>                   format!("At address {addr:#06X}, the CPU attempted to call a function even though the stack was completely full."),
            Self::StackEmpty(addr) =>                  format!("At address {addr:#06X}, the CPU attempted to return from a function while the stack was empty."),
            Self::RegisterInvalid(addr) =>             format!("At address {addr:#06X}, the CPU attempted to access an invalid register."),
        }
    }
} 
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
    pub fn cycle(&mut self,bus :&mut Bus) -> Result<(),CpuError> {
        let high_byte = match bus.read(self.PC){
            Ok(byte) => byte,
            Err(bus_err) => return Err(CpuError::FetchOutOfBounds(bus_err)),
        };
        let low_byte = match bus.read(self.PC+1){
            Ok(byte) => byte,
            Err(bus_err) => return Err(CpuError::FetchOutOfBounds(bus_err)),
        };
        let instruction = Instruction::new(high_byte,low_byte);
        match instruction.opcode{
            0x0000 => match instruction.current {

                    0x00E0 => bus.clear_screen(),

                    0x00EE => {
                        // RET 
                        if self.SP==0 {
                            return Err(CpuError::StackEmpty(self.PC));
                        }
                        self.SP-=1;
                        self.PC=self.stack[self.SP as usize];
                        return Ok(());
                    },
                    _ => return  Err(CpuError::InvalidOpcode(self.PC,instruction.current)),
            },
            0x1000 => {
                // JP
                self.PC=instruction.addr;
                return Ok(());
            }
            0x2000 => {
                // CALL
                if self.SP>=16{
                    return Err(CpuError::StackFull(self.PC));
                }
                self.stack[self.SP as usize]=self.PC;
                self.PC=instruction.addr;
                self.SP+=1;

                return Ok(());
            }
            0x3000 =>{
                // SE
                if (*self.get_register(instruction.x)?)==instruction.value{
                    self.PC+=2;
                }
            } 
            0x4000 =>{
                // SNE
                if (*self.get_register(instruction.x)?)!=instruction.value{
                    self.PC+=2;
                }
            }
            0x6000 =>{
                // LD
                let register=self.get_register(instruction.x)?;
                *register=instruction.value;
            }
            0x7000 => {
                let register=self.get_register(instruction.x)?;
                *register=*register+instruction.value;
            }
            0xA000 =>{
               
                self.I=instruction.addr;
            }
            0xD000 =>{
               match bus.place_sprite(self.I,*(self.get_register(instruction.x)?),*(self.get_register(instruction.y)?),instruction.n){
                Ok(_) => {}
                Err(bus_err) => return Err(CpuError::SpriteOutOfBounds(self.PC,bus_err))
               };
            }
            _ => return Err(CpuError::InvalidOpcode(self.PC,instruction.current)),

        };
        self.PC+=2;
        Ok(())
    }
    fn get_register(&mut self,register_index:u8) -> Result<&mut u8,CpuError>{
        if register_index==15{
            return Err(CpuError::RegisterInvalid(self.PC));
        }
        Ok(&mut self.V[register_index as usize])
    } 
    
}