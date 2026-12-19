mod bus;
mod cpu;
mod chip8_data;
use bus::Bus;
use cpu::Cpu;
use minifb::{Window,WindowOptions,Scale,ScaleMode};

use chip8_data::{DISPLAY_WITH,DISPLAY_HEIGHT};


fn main() {
   let mut cpu= Cpu::new();
   let mut bus = Bus::new();
   bus.load_rom_file("roms/1-chip8-logo.ch8").unwrap();
   let mut option=WindowOptions::default();
   option.scale=Scale::X16;
   option.scale_mode=ScaleMode::Stretch;
   let mut window =Window::new("Chip-8 Emulator",DISPLAY_WITH,DISPLAY_HEIGHT,option).unwrap();
   let mut buffer :[u32;DISPLAY_WITH*DISPLAY_HEIGHT]= [0;_];
   window.set_target_fps(60);
  
   while window.is_open() {
      cpu.cycle(&mut bus).unwrap();
      for y in 0..DISPLAY_HEIGHT{
         for x in 0..DISPLAY_WITH{
            let color:u32=if bus.display[y][x]{
               0xFFFFFF
            }else{
               0x0
            };
            buffer[y*DISPLAY_WITH+x]=color;
         }
      }
      window
      .update_with_buffer(&buffer,DISPLAY_WITH,DISPLAY_HEIGHT)
      .unwrap();
   }
}
