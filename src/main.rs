mod bus;
mod cpu;
mod chip8_data;
use bus::Bus;
use cpu::Cpu;
fn main() {
   let mut cpu= Cpu::new();
   let mut bus = Bus::new();
   bus.load_rom_file("1-chip8-logo.ch8").unwrap();
   loop{
      cpu.cycle(&mut bus).unwrap();
   }
}
