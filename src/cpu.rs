use crate::chip8_data::{START_ROM};

use crate::bus::{Bus,BusError};

pub enum CpuError{
    InvalidOpcode(u16,u16),
    FetchOutOfBounds(BusError),
    InvalidAddr(u16,BusError),
    StackFull(u16),
    StackEmpty(u16),
}
impl CpuError{
    pub fn get_str(&self) -> String{
        match self{
            Self::InvalidOpcode(addr,instruction) => format!("At address {addr:#06X}, unknown instruction {instruction:#06X}."),
            Self::FetchOutOfBounds(bus_err) =>       format!("The CPU attempted to execute an instruction from the {:#06X}.",bus_err.addr),
            Self::InvalidAddr(addr,bus_err) =>       format!("At instruction address {addr:#06X}, During an operation based on register I, an out-of-bounds memory address was encountered {:#06X}.",bus_err.addr),
            Self::StackFull(addr) =>                 format!("At address {addr:#06X}, the CPU attempted to call a function even though the stack was completely full."),
            Self::StackEmpty(addr) =>                format!("At address {addr:#06X}, the CPU attempted to return from a function while the stack was empty."),
        }
    }
} 
pub enum CpuState{
    Running,
    WaitKey,
    SpriteRender,

} 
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
#[allow(non_snake_case)]
pub struct Cpu{
    V : [u8;16],
    I : u16,
    PC : u16,
    SP : u8,
    stack : [u16;16],
    DT : u8,
    ST : u8,
    wait_key : bool,
    sound_is_playing:bool,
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
            wait_key : false,
            sound_is_playing : false,
        }
    }
    pub fn write_to_i(&mut self,bus :&mut Bus,x:usize) -> Result<(),BusError>{
        for i in 0..=x{
            bus.write(self.I,self.V[i])?;
            self.I+=1;
        }
       
        Ok(())
    }
    pub fn read_from_i(&mut self,bus :&mut Bus,x:usize) -> Result<(),BusError>{
        for i in 0..=x{
            self.V[i]=bus.read(self.I)?;
            self.I+=1;
        }
       
        Ok(())
    }

    pub fn binary_coded_decimal(&mut self,bus :&mut Bus,number:u8) -> Result<(),BusError>{
        bus.write(self.I,number/100)?;
        bus.write(self.I+1,(number/10)%10)?;
        bus.write(self.I+2,number%10)?;
        Ok(())
    }
    pub fn update_flag(&mut self,state:bool){
        self.V[15]= if state { 1 } else { 0 };
    }
    pub fn alu(operation_code :u8 ,operand_x : u8,operand_y : u8 )  -> Result<(u8,Option<bool>),()> {
         match operation_code {
                    0x0000 =>  Ok((operand_y,Some(false))),
                    0x0001 => Ok((operand_x|operand_y,Some(false))),
                    0x0002 => Ok((operand_x&operand_y,Some(false))),
                    0x0003 => Ok((operand_x^operand_y,Some(false))),
                    0x0004 => {
                        let (sum,overflow)=operand_x.overflowing_add(operand_y);
                        Ok((sum,Some(overflow)))
                    },
                    0x0005 => {
                        let (diff,overflow)=operand_x.overflowing_sub(operand_y);
                        Ok((diff,Some(!overflow)))
                    },
                    0x0006 => {
                        let overflow= (operand_y & 0b0000_0001 ) >0;
                        Ok((operand_y>>1,Some(overflow)))
                        
                    },
                    0x0007 => {
                        let (diff,overflow)=operand_y.overflowing_sub(operand_x);
                        Ok((diff,Some(!overflow)))
                    }
                    0x000E => {
                        let overflow = (operand_y & 0b1000_0000) >0;
                        Ok((operand_y<<1,Some(overflow)))
                    }
                    _ =>  Err(()),
        }

    }
    pub fn cycle(&mut self,bus :&mut Bus) -> Result<CpuState,CpuError> {
        
        let high_byte = match bus.read(self.PC){
            Ok(byte) => byte,
            Err(bus_err) => return Err(CpuError::FetchOutOfBounds(bus_err)),
            
        };
        let low_byte = match bus.read(self.PC+1){
            Ok(byte) => byte,
            Err(bus_err) => return Err(CpuError::FetchOutOfBounds(bus_err)),
        };
      
        let instruction = Instruction::new(high_byte,low_byte);
        let vx=self.V[instruction.x];
        let vy=self.V[instruction.y];
        if self.wait_key{
            match  bus.get_key_released(){
                None => return Ok(CpuState::WaitKey),
                Some(key) => { 
                    self.V[instruction.x]=key;
                    self.wait_key=false;
                },
            };
        };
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
                        return Ok(CpuState::Running);
                    },
                    _ => return  Err(CpuError::InvalidOpcode(self.PC,instruction.current)),
            },
            0x1000 => {
                // JP
                self.PC=instruction.addr;
                return Ok(CpuState::Running);
            }
            0x2000 => {
                // CALL
                if self.SP>=16{
                    return Err(CpuError::StackFull(self.PC));
                }
                self.stack[self.SP as usize]=self.PC+2;
                self.PC=instruction.addr;
                self.SP+=1;

                return Ok(CpuState::Running);
            }
            0x3000 => if  vx==instruction.value{ self.PC+=2; },
            
            0x4000 => if  vx!=instruction.value{ self.PC+=2; },
            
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
            0xB000 => {
                self.PC=instruction.addr+(self.V[0] as u16);
                return Ok(CpuState::Running);
            } 
            0xE000 => {
                match instruction.value{
                    0x9E =>{
                       
                        if bus.is_down(vx) {
                            self.PC += 2;
                        }
                    },
                    0xA1 =>{
                        if !bus.is_down(vx) {
                            self.PC += 2;
                        }
                    },
                    _ =>return  Err(CpuError::InvalidOpcode(self.PC,instruction.current)) ,
                }
            }
            0xC000 => self.V[instruction.x]= bus.rng() & instruction.value,
            0xD000 =>{
               match bus.place_sprite(self.I,vx,vy,instruction.n){
                Ok(flag) => {
                    self.update_flag(flag);
                    self.PC+=2;
                    return Ok(CpuState::SpriteRender);
                },
                Err(bus_err) =>return Err(CpuError::InvalidAddr(self.PC,bus_err)),
                }
            },
            
            0xF000 =>{
                match instruction.value {
                    0x07 => self.V[instruction.x]=self.DT,
                    0x0A => {
                        bus.reset_key_released();
                        self.wait_key=true;
                    
                    },
                    0x15 => self.DT=vx,
                    0x18 => self.ST=vx,
                    0x1E => self.I+=vx as u16,
                    0x29 => self.I = (5*vx) as u16,
                    0x33 => {
                    if let  Err(bus_err) = self.binary_coded_decimal(bus,vx){
                        return Err(CpuError::InvalidAddr(self.PC,bus_err));
                    }
                },  
                    0x55 => {
                        if let  Err(bus_err) = self.write_to_i(bus,instruction.x){
                            return Err(CpuError::InvalidAddr(self.PC,bus_err));
                        }
                    },
                    0x65 => {
                        if let  Err(bus_err) = self.read_from_i(bus,instruction.x){
                        return Err(CpuError::InvalidAddr(self.PC,bus_err));
                        }
                    },
                    _ => return Err(CpuError::InvalidOpcode(self.PC,instruction.current)),
                } 

            }
            _ => return Err(CpuError::InvalidOpcode(self.PC,instruction.current)),

        };
        self.PC+=2;
        Ok(CpuState::Running)
    }
    pub fn tick(&mut self,bus: &mut Bus) -> bool {
        if self.DT>0{
            self.DT-=1;
        }
        if self.ST==0  {
            return false;
        }else{
            self.ST-=1;
            return true;
        }
        
    }

    
}