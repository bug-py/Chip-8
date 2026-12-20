use crate::chip8_data::{START_ROM,RAM_LENGTH};
use crate::bus::{Bus,BusError};

struct Instruction{
    current : u16,
    opcode : u16,
    addr : u16,
    value : u8,
    x : usize,
    y : usize,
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
            x       : ((instruction & 0x0F00) >> 8 ) as usize ,
            y       : ((instruction & 0x00F0) >> 4 )as usize,     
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
}
impl CpuError{
    pub fn get_str(&self) -> String{
        match self{
            Self::InvalidOpcode(addr,instruction) =>   format!("At address {addr:#06X}, unknown instruction {instruction:#06X}."),
            Self::FetchOutOfBounds(bus_error) =>       format!("The CPU attempted to execute an instruction from the {}.",bus_error.get_str()),
            Self::SpriteOutOfBounds(addr,bus_error) => format!("At instruction address {addr:#06X}, {} was encountered while attempting to display a sprite.",bus_error.get_str()),
            Self::StackFull(addr) =>                   format!("At address {addr:#06X}, the CPU attempted to call a function even though the stack was completely full."),
            Self::StackEmpty(addr) =>                  format!("At address {addr:#06X}, the CPU attempted to return from a function while the stack was empty."),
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
    pub fn update_flag(&mut self,state:bool){
        self.V[15]= if state { 1 } else { 0 };
    }
    pub fn alu(operation_code :u8 ,operand_x : u8,operand_y : u8 )  -> Result<(u8,Option<bool>),()> {
         match operation_code {
                    0x0000 =>  Ok((operand_y,None)),
                    0x0001 => Ok((operand_x|operand_y,None)),
                    0x0002 => Ok((operand_x&operand_y,None)),
                    0x0003 => Ok((operand_x^operand_y,None)),
                    0x0004 => {
                        let (sum,overflow)=operand_x.overflowing_add(operand_y);
                        Ok((sum,Some(overflow)))
                    },
                    0x0005 => {
                        let (diff,overflow)=operand_x.overflowing_sub(operand_y);
                        Ok((diff,Some(!overflow)))
                    },
                    0x0006 => {
                        let overflow= (operand_x & 0b0000_0001 ) >0;
                        Ok((operand_x>>1,Some(overflow)))
                        
                    },
                    0x0007 => {
                        let (diff,overflow)=operand_y.overflowing_sub(operand_x);
                        Ok((diff,Some(!overflow)))
                    }
                    0x000E => {
                        let overflow = (operand_x & 0b1000_0000) >0;
                        Ok((operand_x<<1,Some(overflow)))
                    }
                    _ =>  Err(()),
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
        println!("{:#06X} => {:#06X}",self.PC,instruction.current);
        let vx=self.V[instruction.x];
        let vy=self.V[instruction.y];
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
                self.stack[self.SP as usize]=self.PC+2;
                self.PC=instruction.addr;
                self.SP+=1;

                return Ok(());
            }
            0x3000 =>{
                // SE
                if  vx==instruction.value{
                    self.PC+=2;
                }
            } 
            0x4000 =>{
                // SNE
                if  vx!=instruction.value{
                    self.PC+=2;
                }
            }
            0x5000 =>{
                // SE
                if instruction.n!=0{
                    return  Err(CpuError::InvalidOpcode(self.PC,instruction.current));
                }
                if vx==vy{
                    self.PC+=2
                }
            }
            0x6000 => self.V[instruction.x]=instruction.value, // LD
            0x7000 => self.V[instruction.x]= vx.wrapping_add(instruction.value), // ADD
            0x8000 => {
                match Self::alu(instruction.n,vx,vy) {
                    Err(_) =>  return  Err(CpuError::InvalidOpcode(self.PC,instruction.current)),
                    Ok((result,flag)) => {
                        self.V[instruction.x]=result;
                        if let Some(f) =  flag {
                            self.update_flag(f);
                        }
                    }
                }
            
            },
            0x9000 => {
                if instruction.n!=0{
                    return  Err(CpuError::InvalidOpcode(self.PC,instruction.current));
                }
                if vx!=vy{
                    self.PC+=2
                }
            }
            0xA000 => self.I=instruction.addr,
            0xD000 =>{
               match bus.place_sprite(self.I,vx,vy,instruction.n){
                Ok(_) => {}
                Err(bus_err) => return Err(CpuError::SpriteOutOfBounds(self.PC,bus_err))
               };
            }
            _ => return Err(CpuError::InvalidOpcode(self.PC,instruction.current)),

        };
        self.PC+=2;
        Ok(())
    }

    
}