mod bus;
mod cpu;
mod chip8_data;
use bus::Bus;
use cpu::Cpu;
fn main() {
   let mut cpu= Cpu::new();
   let mut bus = Bus::new();
   bus.load_rom(&vec![0x22,0x04,0,0,0x12,0x00,5]).unwrap();
   loop{
      cpu.cycle(&mut bus).unwrap();
   }
}
