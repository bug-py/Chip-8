
use crate::bus::{Bus,START_ROM,BusError};
use crate::display::{Display,DISPLAY_HEIGHT,DISPLAY_WITH};
use crate::keypad::Keypad;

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
    opcode : u8,
    x : u8,
    y : u8,
    n : u8,
    addr : u16,
    value : u8,
    
}
impl Instruction{
    pub fn new(high_byte :u8,low_byte : u8) -> Self{
        let instruction =u16::from_be_bytes([high_byte,low_byte]);
        Self{
            current : instruction,
            opcode  : ((instruction & 0xF000) >> 12) as u8,
            x       : ((instruction & 0x0F00) >> 8 ) as u8,
            y       : ((instruction & 0x00F0) >> 4 ) as u8,     
            n       : (instruction & 0x000F) as u8,   
            addr    : instruction & 0x0FFF,
            value   : (instruction & 0x00FF) as u8,
            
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
    rng : fn() -> u8,
    wait_key : bool,
}
impl Cpu{
    pub fn new(rng : fn() -> u8) -> Self{
        Self{
            V : [0;_],
            I : 0,
            PC : START_ROM ,
            SP : 0,
            stack : [0;_],
            DT : 0,
            ST : 0,
            rng : rng,
            wait_key : false,
        }
    }
    fn write_to_i(&mut self,bus :&mut Bus,x:u8) -> Result<(),BusError>{
        for i in 0..=(x as usize){
            bus.write(self.I,self.V[i])?;
            self.I+=1;
        }
       
        Ok(())
    }
    fn read_from_i(&mut self,bus :&mut Bus,x:u8) -> Result<(),BusError>{
        for i in 0..=(x as usize){
            self.V[i]=bus.read(self.I)?;
            self.I+=1;
        }
       
        Ok(())
    }

    fn binary_coded_decimal(&mut self,bus :&mut Bus,number:u8) -> Result<(),BusError>{
        bus.write(self.I,number/100)?;
        bus.write(self.I+1,(number/10)%10)?;
        bus.write(self.I+2,number%10)?;
        Ok(())
    }
    fn place_sprite(&mut self,bus : &mut Bus,display:&mut Display,sprite_x : u8,sprite_y : u8,row : u8) -> Result<bool,BusError>{
        let start_x = (sprite_x as usize)%DISPLAY_WITH;
        let start_y = (sprite_y as usize)%DISPLAY_HEIGHT;
        let mut collision = false;
        for row_i in 0..(row as usize){
            let y=start_y+row_i;
            if y >=DISPLAY_HEIGHT {
                break;
            }
            let row_pixel =bus.read(self.I +(row_i as u16))?;
            for column_i in 0..8{
                let x = start_x+column_i;
                if x >= DISPLAY_WITH{
                    continue;
                }
                let pixel : bool = (row_pixel &  0b10000000 >> column_i) > 0;
                collision|=display.xor_pixel(x,y,pixel);
                
            }
        }
        Ok(collision)
    }
    pub fn update_flag(&mut self,state:bool){
        self.V[15]= if state { 1 } else { 0 };
    }
    pub fn alu(operation_code :u8 ,operand_x : u8,operand_y : u8 )  -> Result<(u8,Option<bool>),()> {
         match operation_code {
                    0x0 =>  Ok((operand_y,Some(false))),
                    0x1 => Ok((operand_x|operand_y,Some(false))),
                    0x2 => Ok((operand_x&operand_y,Some(false))),
                    0x3 => Ok((operand_x^operand_y,Some(false))),
                    0x4 => {
                        let (sum,overflow)=operand_x.overflowing_add(operand_y);
                        Ok((sum,Some(overflow)))
                    },
                    0x5 => {
                        let (diff,overflow)=operand_x.overflowing_sub(operand_y);
                        Ok((diff,Some(!overflow)))
                    },
                    0x6 => {
                        let overflow= (operand_y & 0b0000_0001 ) >0;
                        Ok((operand_y>>1,Some(overflow)))
                        
                    },
                    0x7 => {
                        let (diff,overflow)=operand_y.overflowing_sub(operand_x);
                        Ok((diff,Some(!overflow)))
                    }
                    0xE => {
                        let overflow = (operand_y & 0b1000_0000) >0;
                        Ok((operand_y<<1,Some(overflow)))
                    }
                    _ =>  Err(()),
        }

    }
    pub fn cycle(&mut self,bus :&mut Bus,display : &mut Display,keypad : &mut Keypad) -> Result<CpuState,CpuError> {
        
        let high_byte = match bus.read(self.PC){
            Ok(byte) => byte,
            Err(bus_err) => return Err(CpuError::FetchOutOfBounds(bus_err)),
            
        };
        let low_byte = match bus.read(self.PC+1){
            Ok(byte) => byte,
            Err(bus_err) => return Err(CpuError::FetchOutOfBounds(bus_err)),
        };
      
        let instruction = Instruction::new(high_byte,low_byte);
        let vx=self.V[instruction.x as usize];
        let vy=self.V[instruction.y as usize];
        if self.wait_key{
            match  keypad.get_key_released(){
                None => return Ok(CpuState::WaitKey),
                Some(key) => { 
                    self.V[instruction.x as usize]=key;
                    self.wait_key=false;
                },
            };
        };
        match (instruction.opcode,instruction.x,instruction.y,instruction.n) {
            (0x0,0x0,0xE,0x0) => display.clear_screen(),
            (0x0,0x0,0xE,0xE) => {
                // RET
                if self.SP==0 {
                    return Err(CpuError::StackEmpty(self.PC));
                }
                self.SP-=1;
                self.PC=self.stack[self.SP as usize];
                return Ok(CpuState::Running);
            }
            (0x1,_,_,_) => {
                // JP
                self.PC=instruction.addr;
                return Ok(CpuState::Running);
            }
            (0x2,_,_,_) => {
                // CALL
                if self.SP>=16{
                    return Err(CpuError::StackFull(self.PC));
                }
                self.stack[self.SP as usize]=self.PC+2;
                self.PC=instruction.addr;
                self.SP+=1;

                return Ok(CpuState::Running);
            }
            (0x3,_,_,_) => if  vx==instruction.value{ self.PC+=2; },
            (0x4,_,_,_) => if  vx!=instruction.value{ self.PC+=2; },
            (0x5,_,_,0x0) =>if vx==vy   {  self.PC+=2 }

            (0x6,_,_,_)=> self.V[instruction.x  as usize]=instruction.value, // LD
            (0x7,_,_,_) => self.V[instruction.x as usize]= vx.wrapping_add(instruction.value), // ADD

            (0x8,_,_,_) => {
                match Self::alu(instruction.n,vx,vy) {
                    Err(_) =>  return  Err(CpuError::InvalidOpcode(self.PC,instruction.current)),
                    Ok((result,flag)) => {
                        self.V[instruction.x as usize]=result;
                        if let Some(f) =  flag {
                            self.update_flag(f);
                        }
                    }
                }
            
            },
            (0x9,_,_,0x0) => if vx!=vy{ self.PC+=2 }
        
            (0xA,_,_,_) => self.I=instruction.addr,

            (0xB,_,_,_) => {
                self.PC=instruction.addr+(self.V[0] as u16);
                return Ok(CpuState::Running);
            } 

            (0xC,_,_,_) => self.V[instruction.x as usize]= (self.rng)() & instruction.value,

            (0xD,_,_,_)=>{
               match self.place_sprite(bus,display,vx,vy,instruction.n){
                Ok(flag) => {
                    self.update_flag(flag);
                    self.PC+=2;
                    return Ok(CpuState::SpriteRender);
                },
                Err(bus_err) =>return Err(CpuError::InvalidAddr(self.PC,bus_err)),
                }
            },


            (0xE,_,0x9,0xE) => if keypad.is_down(vx) { self.PC += 2; }
            (0xE,_,0xA,0x1) => if !keypad.is_down(vx) { self.PC += 2;}
           
          

            (0xF,_,0x0,0x7) => self.V[instruction.x as usize]=self.DT,
            (0xF,_,0x0,0xA) => {
                        keypad.reset_key_released();
                        self.wait_key=true;    
            },
            (0xF,_,0x1,0x5) => self.DT=vx,
            (0xF,_,0x1,0x8) => self.ST=vx,
            (0xF,_,0x1,0xE) => self.I+=vx as u16,
            (0xF,_,0x2,0x9) =>  self.I = (5*vx) as u16,
            (0xF,_,0x3,0x3) => {
                if let Err(bus_err) = self.binary_coded_decimal(bus,vx){
                        return Err(CpuError::InvalidAddr(self.PC,bus_err));
                }
            }
            (0xF,_,0x5,0x5) => {
                  if let  Err(bus_err) = self.write_to_i(bus,instruction.x){
                            return Err(CpuError::InvalidAddr(self.PC,bus_err));
                    }
            },
            (0xF,_,0x6,0x5) => {
                 if let  Err(bus_err) = self.read_from_i(bus,instruction.x){
                        return Err(CpuError::InvalidAddr(self.PC,bus_err));
                }
            }

            _ => return Err(CpuError::InvalidOpcode(self.PC,instruction.current)),

        };
        self.PC+=2;
        Ok(CpuState::Running)
    }
    pub fn tick(&mut self) -> bool {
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