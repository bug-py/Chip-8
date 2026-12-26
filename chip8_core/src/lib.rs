pub mod display;
pub mod keypad;
pub mod bus;
pub mod cpu;

use cpu::{Cpu,CpuState,CpuError};
use bus::{Bus,RomTooLarge};
use display::Display;
use keypad::Keypad;

pub struct Chip8{
    pub cpu : Cpu,
    pub bus : Bus,
    pub display: Display,
    pub  keypad : Keypad,
}
impl Chip8{
    pub fn new(rom : &[u8],rng : fn() -> u8) -> Result<Self,RomTooLarge>{
        let bus=Bus::new(rom)?;
        Ok(Self{
            cpu : Cpu::new(rng),
            bus : bus,
            display : Display::new(),
            keypad : Keypad::new()
        })
    }
    pub fn execute(&mut self) ->  Result<bool,CpuError>{
        match self.cpu.cycle(&mut self.bus,&mut self.display,&mut self.keypad)?{
            CpuState::WaitKey | CpuState::SpriteRender => Ok(false),
            CpuState::Running => Ok(true),
        }
    }
    pub fn tick_timers(&mut self) -> bool {
        self.cpu.tick()
    }
}