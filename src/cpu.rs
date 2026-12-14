use crate::chip8_data::{START_ROM};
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
            PC : START_ROM as u16,
            SP : 0,
            stack : [0;_],
            DT : 0,
            ST : 0,

        }
    }
}